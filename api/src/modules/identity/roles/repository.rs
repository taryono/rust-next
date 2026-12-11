// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::permissions::{self, Entity as Permission};
use entity::role_permissions::{self, Entity as RolePermission};
use entity::roles::{self, Entity as Role};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    Set, TransactionTrait,
};

#[derive(Clone)]
pub struct RoleRepository {
    db: Database,
}

impl RoleRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Helper method untuk akses connection
    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    /// Create new role
    pub async fn create(&self, active_model: roles::ActiveModel) -> Result<roles::Model, AppError> {
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find by ID
    pub async fn find_by_id(&self, id: i64) -> Result<Option<roles::Model>, AppError> {
        Role::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find all with pagination and filters
    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<roles::Model>, u64), AppError> {
        let mut query = Role::find();

        // Filter by foundation_id if provided
        if let Some(fid) = foundation_id {
            query = query.filter(roles::Column::FoundationId.eq(fid));
        }

        // Pencarian global (GlobalSearch)
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<Role>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<Role>(
            self.conn(),
            query,
            &db_name,
            &params.column_filters(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        // Apply sorting
        if let Some(ref sort_by) = params.sort_by {
            let is_desc = params.sort_order.as_deref() == Some("desc");

            query = match sort_by.as_str() {
                "name" => {
                    if is_desc {
                        query.order_by_desc(roles::Column::Name)
                    } else {
                        query.order_by_asc(roles::Column::Name)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(roles::Column::CreatedAt)
                    } else {
                        query.order_by_asc(roles::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(roles::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(roles::Column::CreatedAt);
        }

        // Paginate dengan validasi
        let per_page = params.per_page();
        let paginator = query.paginate(self.conn(), per_page as u64);

        let total = paginator
            .num_items()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        let items = paginator
            .fetch_page(params.page() - 1)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok((items, total.try_into().unwrap_or(0)))
    }

    /// Find by name within a foundation
    pub async fn find_by_name(
        &self,
        name: &str,
        foundation_id: i64,
    ) -> Result<Option<roles::Model>, AppError> {
        Role::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(roles::Column::FoundationId.eq(foundation_id)))
            .filter(roles::Column::Name.eq(name))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
    /// Update role
    pub async fn update(
        &self,
        id: i64,
        active_model: roles::ActiveModel,
    ) -> Result<roles::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Delete role
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        Role::delete_by_id(id)
            .exec(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    /// ID permission aktif yang dimiliki role (semua scope foundation).
    pub async fn find_permission_ids(&self, role_id: i64) -> Result<Vec<i64>, AppError> {
        let rows = RolePermission::find()
            .filter(role_permissions::Column::RoleId.eq(role_id))
            .filter(role_permissions::Column::DeletedAt.is_null())
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        let mut ids: Vec<i64> = rows.into_iter().map(|r| r.permission_id).collect();
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    /// Berapa banyak dari id berikut yang benar-benar ada di tabel permissions.
    pub async fn count_existing_permissions(&self, ids: &[i64]) -> Result<u64, AppError> {
        if ids.is_empty() {
            return Ok(0);
        }
        Permission::find()
            .filter(permissions::Column::Id.is_in(ids.iter().copied()))
            .filter(permissions::Column::DeletedAt.is_null())
            .count(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Ganti seluruh penugasan permission role dalam satu transaksi.
    /// Baris baru memakai foundation_id milik role.
    pub async fn replace_permissions(
        &self,
        role: &roles::Model,
        permission_ids: &[i64],
    ) -> Result<(), AppError> {
        let txn = self
            .conn()
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        RolePermission::delete_many()
            .filter(role_permissions::Column::RoleId.eq(role.id))
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        for permission_id in permission_ids {
            role_permissions::ActiveModel {
                role_id: Set(role.id),
                permission_id: Set(*permission_id),
                foundation_id: Set(Some(role.foundation_id)),
                ..Default::default()
            }
            .insert(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }

        txn.commit()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }
}
