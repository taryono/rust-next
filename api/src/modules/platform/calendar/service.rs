// Kalender event sekolah, respons format FullCalendar.
use super::dto::{CalendarEventResponse, EventExtendedProps, EventRequest};
use crate::config::database::Database;
use crate::context::service_context::ServiceContext;
use crate::errors::AppError;
use chrono::{DateTime, NaiveDate, Utc};
use entity::calendar_events;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set};

#[derive(Clone)]
pub struct CalendarService {
    db: Database,
}

pub fn category_color(category: &str) -> &'static str {
    match category {
        "libur" => "#d63939",
        "ujian" => "#f59f00",
        "kegiatan" => "#206bc4",
        "rapat" => "#7048e8",
        _ => "#2fb344",
    }
}

fn parse_datetime(raw: &str) -> Result<DateTime<Utc>, AppError> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.with_timezone(&Utc));
    }
    if let Ok(date) = NaiveDate::parse_from_str(raw, "%Y-%m-%d") {
        return Ok(date.and_hms_opt(0, 0, 0).unwrap().and_utc());
    }
    Err(AppError::BadRequest(format!("Format tanggal tidak valid: {raw}")))
}

impl CalendarService {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    fn to_response(m: calendar_events::Model) -> CalendarEventResponse {
        let fmt = |dt: DateTime<Utc>, all_day: bool| {
            if all_day {
                dt.format("%Y-%m-%d").to_string()
            } else {
                dt.to_rfc3339()
            }
        };
        let all_day = m.all_day != 0;
        CalendarEventResponse {
            id: m.id,
            title: m.title,
            start: fmt(m.start_at, all_day),
            end: m.end_at.map(|dt| fmt(dt, all_day)),
            all_day,
            color: Some(m.color.clone().unwrap_or_else(|| category_color(&m.category).to_string())),
            extended_props: EventExtendedProps {
                description: m.description,
                category: m.category,
                unit_id: m.unit_id,
            },
        }
    }

    pub async fn list_events(
        &self,
        ctx: &ServiceContext,
        start: Option<String>,
        end: Option<String>,
    ) -> Result<Vec<CalendarEventResponse>, AppError> {
        let mut query = calendar_events::Entity::find()
            .filter(calendar_events::Column::DeletedAt.is_null());
        if ctx.foundation_id != 0 {
            query = query.filter(calendar_events::Column::FoundationId.eq(ctx.foundation_id));
        }
        if let Some(start) = start {
            query = query.filter(calendar_events::Column::StartAt.gte(parse_datetime(&start)?));
        }
        if let Some(end) = end {
            query = query.filter(calendar_events::Column::StartAt.lt(parse_datetime(&end)?));
        }
        let events = query
            .order_by_asc(calendar_events::Column::StartAt)
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(events.into_iter().map(Self::to_response).collect())
    }

    pub async fn create_event(
        &self,
        ctx: &ServiceContext,
        req: EventRequest,
    ) -> Result<CalendarEventResponse, AppError> {
        let now = chrono::Utc::now();
        let inserted = calendar_events::ActiveModel {
            foundation_id: Set(if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id }),
            unit_id: Set(req.unit_id),
            title: Set(req.title),
            description: Set(req.description),
            start_at: Set(parse_datetime(&req.start_at)?),
            end_at: Set(match &req.end_at {
                Some(raw) if !raw.is_empty() => Some(parse_datetime(raw)?),
                _ => None,
            }),
            all_day: Set(if req.all_day.unwrap_or(false) { 1 } else { 0 }),
            category: Set(req.category.unwrap_or_else(|| "kegiatan".to_string())),
            color: Set(req.color),
            created_by: Set(Some(ctx.user_id)),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        }
        .insert(self.conn())
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(Self::to_response(inserted))
    }

    async fn find_owned(
        &self,
        ctx: &ServiceContext,
        id: i64,
    ) -> Result<calendar_events::Model, AppError> {
        let model = calendar_events::Entity::find_by_id(id)
            .filter(calendar_events::Column::DeletedAt.is_null())
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .ok_or_else(|| AppError::not_found("Event tidak ditemukan"))?;
        if ctx.foundation_id != 0 && model.foundation_id != ctx.foundation_id {
            return Err(AppError::not_found("Event tidak ditemukan"));
        }
        Ok(model)
    }

    pub async fn update_event(
        &self,
        ctx: &ServiceContext,
        id: i64,
        req: EventRequest,
    ) -> Result<CalendarEventResponse, AppError> {
        let existing = self.find_owned(ctx, id).await?;
        let mut model: calendar_events::ActiveModel = existing.into();
        model.title = Set(req.title);
        model.description = Set(req.description);
        model.unit_id = Set(req.unit_id);
        model.start_at = Set(parse_datetime(&req.start_at)?);
        model.end_at = Set(match &req.end_at {
            Some(raw) if !raw.is_empty() => Some(parse_datetime(raw)?),
            _ => None,
        });
        if let Some(all_day) = req.all_day {
            model.all_day = Set(if all_day { 1 } else { 0 });
        }
        if let Some(category) = req.category {
            model.category = Set(category);
        }
        model.color = Set(req.color);
        model.updated_at = Set(chrono::Utc::now());
        let updated = model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(Self::to_response(updated))
    }

    pub async fn delete_event(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        let existing = self.find_owned(ctx, id).await?;
        let mut model: calendar_events::ActiveModel = existing.into();
        model.deleted_at = Set(Some(chrono::Utc::now()));
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }
}
