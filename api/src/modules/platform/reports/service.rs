// Reporting grafik: widget + pembatasan role/permission di database
// (seperti menu), agregasi data per key di kode.
use super::dto::{ChartDataQuery, ChartDataResponse, ChartDataset, WidgetRequest, WidgetResponse};
use crate::config::database::Database;
use crate::context::service_context::ServiceContext;
use crate::errors::AppError;
use entity::{report_widgets, widget_permissions, widget_roles};
use sea_orm::sea_query::ExprTrait as _;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, QueryOrder, Set,
    FromQueryResult, Statement, TransactionTrait,
};
use std::collections::HashMap;

#[derive(Debug, FromQueryResult)]
struct LabelValue {
    label: String,
    value: f64,
}

#[derive(Debug, FromQueryResult)]
struct IdRow {
    role_id: i64,
}

#[derive(Debug, FromQueryResult)]
struct CodeRow {
    code: String,
}

#[derive(Clone)]
pub struct ReportService {
    db: Database,
}

impl ReportService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    fn is_owner(ctx: &ServiceContext) -> bool {
        // Hanya system_owner yang melihat semua widget; user yayasan 1
        // biasa tetap kena pembatasan role/permission widget.
        ctx.as_role_id.is_none() && ctx.roles.iter().any(|r| r == "system_owner")
    }

    async fn pivots(&self, widget_id: i64) -> Result<(Vec<i64>, Vec<i64>), AppError> {
        let roles = widget_roles::Entity::find()
            .filter(widget_roles::Column::WidgetId.eq(widget_id))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.role_id)
            .collect();
        let perms = widget_permissions::Entity::find()
            .filter(widget_permissions::Column::WidgetId.eq(widget_id))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.permission_id)
            .collect();
        Ok((roles, perms))
    }

    async fn to_response(&self, m: report_widgets::Model) -> Result<WidgetResponse, AppError> {
        let (role_ids, permission_ids) = self.pivots(m.id).await?;
        Ok(WidgetResponse {
            id: m.id,
            foundation_id: m.foundation_id,
            key: m.key,
            title: m.title,
            chart_type: m.chart_type,
            sort_order: m.sort_order,
            is_active: m.is_active != 0,
            role_ids,
            permission_ids,
        })
    }

    /// Widget yang boleh dilihat user: aktif, milik yayasan efektif
    /// (atau template yayasan 1), dan lolos pembatasan role/permission.
    pub async fn my_widgets(&self, ctx: &ServiceContext) -> Result<Vec<WidgetResponse>, AppError> {
        let foundation_id = if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id };
        let widgets = report_widgets::Entity::find()
            .filter(report_widgets::Column::IsActive.eq(1))
            .filter(report_widgets::Column::DeletedAt.is_null())
            .filter(
                report_widgets::Column::FoundationId
                    .eq(foundation_id)
                    .or(report_widgets::Column::FoundationId.eq(1)),
            )
            .order_by_asc(report_widgets::Column::SortOrder)
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        // Dedupe key: widget yayasan sendiri menang atas yayasan 1.
        let mut by_key: HashMap<String, report_widgets::Model> = HashMap::new();
        for w in widgets {
            let replace = by_key
                .get(&w.key)
                .map(|existing| existing.foundation_id == 1 && w.foundation_id != 1)
                .unwrap_or(true);
            if replace {
                by_key.insert(w.key.clone(), w);
            }
        }
        let mut out = Vec::new();
        for w in by_key.into_values() {
            if Self::is_owner(ctx) || self.can_see(ctx, &w).await? {
                out.push(self.to_response(w).await?);
            }
        }
        out.sort_by_key(|w| w.sort_order);
        Ok(out)
    }

    async fn can_see(
        &self,
        ctx: &ServiceContext,
        widget: &report_widgets::Model,
    ) -> Result<bool, AppError> {
        let (role_ids, permission_ids) = self.pivots(widget.id).await?;
        if role_ids.is_empty() && permission_ids.is_empty() {
            return Ok(true);
        }
        // Role user saat ini (termasuk login-as).
        let user_role_ids: Vec<i64> = if let Some(as_role_id) = ctx.as_role_id {
            vec![as_role_id]
        } else {
            IdRow::find_by_statement(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::MySql,
                "SELECT role_id FROM role_users WHERE user_id = ? AND deleted_at IS NULL",
                [ctx.user_id.into()],
            ))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.role_id)
            .collect()
        };
        if role_ids.iter().any(|id| user_role_ids.contains(id)) {
            return Ok(true);
        }
        if !permission_ids.is_empty() {
            let codes: Vec<String> = CodeRow::find_by_statement(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::MySql,
                &format!(
                    "SELECT code FROM permissions WHERE id IN ({})",
                    permission_ids
                        .iter()
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                ),
                Vec::<sea_orm::Value>::new(),
            ))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.code)
            .collect();
            if codes.iter().any(|c| ctx.permissions.contains(c)) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub async fn list_widgets(&self, ctx: &ServiceContext) -> Result<Vec<WidgetResponse>, AppError> {
        let foundation_id = if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id };
        let widgets = report_widgets::Entity::find()
            .filter(report_widgets::Column::FoundationId.eq(foundation_id))
            .filter(report_widgets::Column::DeletedAt.is_null())
            .order_by_asc(report_widgets::Column::SortOrder)
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        let mut out = Vec::new();
        for w in widgets {
            out.push(self.to_response(w).await?);
        }
        Ok(out)
    }

    async fn replace_pivots(
        &self,
        widget_id: i64,
        role_ids: Option<Vec<i64>>,
        permission_ids: Option<Vec<i64>>,
    ) -> Result<(), AppError> {
        let txn = self
            .conn()
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        if let Some(ids) = role_ids {
            widget_roles::Entity::delete_many()
                .filter(widget_roles::Column::WidgetId.eq(widget_id))
                .exec(&txn)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            for role_id in ids {
                widget_roles::ActiveModel {
                    widget_id: Set(widget_id),
                    role_id: Set(role_id),
                }
                .insert(&txn)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            }
        }
        if let Some(ids) = permission_ids {
            widget_permissions::Entity::delete_many()
                .filter(widget_permissions::Column::WidgetId.eq(widget_id))
                .exec(&txn)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            for permission_id in ids {
                widget_permissions::ActiveModel {
                    widget_id: Set(widget_id),
                    permission_id: Set(permission_id),
                }
                .insert(&txn)
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            }
        }
        txn.commit()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    pub async fn create_widget(
        &self,
        ctx: &ServiceContext,
        req: WidgetRequest,
    ) -> Result<WidgetResponse, AppError> {
        let now = chrono::Utc::now();
        let inserted = report_widgets::ActiveModel {
            foundation_id: Set(if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id }),
            key: Set(req.key),
            title: Set(req.title),
            chart_type: Set(req.chart_type),
            sort_order: Set(req.sort_order.unwrap_or(0)),
            is_active: Set(if req.is_active.unwrap_or(true) { 1 } else { 0 }),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(self.conn())
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        self.replace_pivots(inserted.id, req.role_ids, req.permission_ids)
            .await?;
        self.to_response(inserted).await
    }

    async fn find_owned(
        &self,
        ctx: &ServiceContext,
        id: i64,
    ) -> Result<report_widgets::Model, AppError> {
        let model = report_widgets::Entity::find_by_id(id)
            .filter(report_widgets::Column::DeletedAt.is_null())
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .ok_or_else(|| AppError::not_found("Widget tidak ditemukan"))?;
        if ctx.foundation_id != 0 && model.foundation_id != ctx.foundation_id {
            return Err(AppError::not_found("Widget tidak ditemukan"));
        }
        Ok(model)
    }

    pub async fn update_widget(
        &self,
        ctx: &ServiceContext,
        id: i64,
        req: WidgetRequest,
    ) -> Result<WidgetResponse, AppError> {
        let existing = self.find_owned(ctx, id).await?;
        let mut model: report_widgets::ActiveModel = existing.into();
        model.key = Set(req.key);
        model.title = Set(req.title);
        model.chart_type = Set(req.chart_type);
        if let Some(sort) = req.sort_order {
            model.sort_order = Set(sort);
        }
        if let Some(active) = req.is_active {
            model.is_active = Set(if active { 1 } else { 0 });
        }
        model.updated_at = Set(chrono::Utc::now());
        let updated = model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        self.replace_pivots(updated.id, req.role_ids, req.permission_ids)
            .await?;
        self.to_response(updated).await
    }

    pub async fn delete_widget(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        let existing = self.find_owned(ctx, id).await?;
        let mut model: report_widgets::ActiveModel = existing.into();
        model.deleted_at = Set(Some(chrono::Utc::now()));
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    async fn query_labels_values(
        &self,
        sql: &str,
        values: Vec<sea_orm::Value>,
    ) -> Result<(Vec<String>, Vec<f64>), AppError> {
        let rows = LabelValue::find_by_statement(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::MySql,
            sql,
            values,
        ))
        .all(self.conn())
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok((
            rows.iter().map(|r| r.label.clone()).collect(),
            rows.iter().map(|r| r.value).collect(),
        ))
    }

    pub async fn chart_data(
        &self,
        ctx: &ServiceContext,
        key: &str,
        query: &ChartDataQuery,
    ) -> Result<ChartDataResponse, AppError> {
        // Filter tanggal opsional: from/to format YYYY-MM-DD (inklusif).
        // Kolom tanggal per grafik: siswa = enrollment_date, karyawan = hire_date,
        // pendaftar = date_in, notifikasi = created_at. Baris tanpa tanggal
        // hanya ikut bila tidak ada filter.
        let valid_date = |v: &Option<String>| -> Result<Option<String>, AppError> {
            match v {
                None => Ok(None),
                Some(d) if chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok() => {
                    Ok(Some(d.clone()))
                }
                Some(d) => Err(AppError::ValidationError(format!(
                    "Format tanggal '{d}' harus YYYY-MM-DD"
                ))),
            }
        };
        let from = valid_date(&query.from)?;
        let to = valid_date(&query.to)?;
        // Klausa rentang untuk kolom tanggal `col`; nilai di-bind sebagai parameter.
        let range = |col: &str| -> (String, Vec<sea_orm::Value>) {
            let mut sql = String::new();
            let mut vals: Vec<sea_orm::Value> = Vec::new();
            if let Some(f) = &from {
                sql.push_str(&format!(" AND {col} >= ?"));
                vals.push(f.clone().into());
            }
            if let Some(t) = &to {
                sql.push_str(&format!(" AND {col} < DATE_ADD(?, INTERVAL 1 DAY)"));
                vals.push(t.clone().into());
            }
            (sql, vals)
        };
        // Data hanya untuk widget yang boleh dilihat user ini.
        let visible = self.my_widgets(ctx).await?;
        if !visible.iter().any(|w| w.key == key) {
            return Err(AppError::Forbidden(
                "Role Anda tidak memiliki akses ke grafik ini".to_string(),
            ));
        }
        let fid = ctx.foundation_id; // 0 = semua yayasan
        let (s_range, s_range_vals) = range("s.enrollment_date");
        let (labels, data, label) = match key {
            "siswa_per_unit" => {
                let (l, d) = self
                    .query_labels_values(
                        &format!("SELECT COALESCE(u.name, 'Tanpa Unit') AS label, CAST(COUNT(*) AS DOUBLE) AS value \
                         FROM students s LEFT JOIN units u ON u.id = s.unit_id \
                         WHERE s.deleted_at IS NULL AND (? = 0 OR s.foundation_id = ?){s_range} \
                         GROUP BY label ORDER BY value DESC"),
                        {
                            let mut v: Vec<sea_orm::Value> = vec![fid.into(), fid.into()];
                            v.extend(s_range_vals.clone());
                            v
                        },
                    )
                    .await?;
                (l, d, "Siswa")
            }
            "siswa_per_kelas" => {
                let (l, d) = self
                    .query_labels_values(
                        &format!("SELECT COALESCE(c.name, 'Tanpa Kelas') AS label, CAST(COUNT(*) AS DOUBLE) AS value \
                         FROM students s LEFT JOIN classes c ON c.id = s.class_id \
                         WHERE s.deleted_at IS NULL AND (? = 0 OR s.foundation_id = ?){s_range} \
                         GROUP BY label ORDER BY value DESC"),
                        {
                            let mut v: Vec<sea_orm::Value> = vec![fid.into(), fid.into()];
                            v.extend(s_range_vals.clone());
                            v
                        },
                    )
                    .await?;
                (l, d, "Siswa")
            }
            "karyawan_per_unit" => {
                let (e_range, e_range_vals) = range("e.hire_date");
                let (l, d) = self
                    .query_labels_values(
                        &format!("SELECT COALESCE(u.name, 'Tanpa Unit') AS label, CAST(COUNT(*) AS DOUBLE) AS value \
                         FROM employees e LEFT JOIN units u ON u.id = e.unit_id \
                         WHERE e.deleted_at IS NULL AND (? = 0 OR e.foundation_id = ?){e_range} \
                         GROUP BY label ORDER BY value DESC"),
                        {
                            let mut v: Vec<sea_orm::Value> = vec![fid.into(), fid.into()];
                            v.extend(e_range_vals);
                            v
                        },
                    )
                    .await?;
                (l, d, "Karyawan")
            }
            "pendaftar_per_bulan" => {
                // Tanpa filter tanggal: 12 bulan terakhir seperti sebelumnya.
                let (a_range, a_range_vals) = if from.is_none() && to.is_none() {
                    (
                        " AND date_in >= DATE_SUB(CURDATE(), INTERVAL 12 MONTH)".to_string(),
                        Vec::new(),
                    )
                } else {
                    range("date_in")
                };
                let (l, d) = self
                    .query_labels_values(
                        &format!("SELECT DATE_FORMAT(date_in, '%Y-%m') AS label, CAST(COUNT(*) AS DOUBLE) AS value \
                         FROM applicants \
                         WHERE deleted_at IS NULL AND (? = 0 OR foundation_id = ?){a_range} \
                         GROUP BY label ORDER BY label"),
                        {
                            let mut v: Vec<sea_orm::Value> = vec![fid.into(), fid.into()];
                            v.extend(a_range_vals);
                            v
                        },
                    )
                    .await?;
                (l, d, "Pendaftar")
            }
            "notifikasi_per_status" => {
                let (n_range, n_range_vals) = range("created_at");
                let (l, d) = self
                    .query_labels_values(
                        &format!("SELECT status AS label, CAST(COUNT(*) AS DOUBLE) AS value \
                         FROM notification_logs \
                         WHERE (? = 0 OR foundation_id = ?){n_range} \
                         GROUP BY label ORDER BY value DESC"),
                        {
                            let mut v: Vec<sea_orm::Value> = vec![fid.into(), fid.into()];
                            v.extend(n_range_vals);
                            v
                        },
                    )
                    .await?;
                (l, d, "Notifikasi")
            }
            other => {
                return Err(AppError::not_found(format!(
                    "Grafik '{other}' belum ada agregasinya di kode"
                )))
            }
        };
        Ok(ChartDataResponse {
            key: key.to_string(),
            labels,
            datasets: vec![ChartDataset {
                label: label.to_string(),
                data,
            }],
        })
    }
}
