// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::semesters::{self, Entity as Semester};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    Set,
};

#[derive(Clone)]
pub struct SemesterRepository {
    db: Database,
}

impl SemesterRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Helper method untuk akses connection
    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    /// Create new semester
    pub async fn create(
        &self,
        active_model: semesters::ActiveModel,
    ) -> Result<semesters::Model, AppError> {
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find by ID
    pub async fn find_by_id(&self, id: i64) -> Result<Option<semesters::Model>, AppError> {
        Semester::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find all with pagination and filters
    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<semesters::Model>, u64), AppError> {
        let mut query = Semester::find();

        // Filter by foundation_id if provided
        if let Some(fid) = foundation_id {
            query = query.filter(semesters::Column::FoundationId.eq(fid));
        }

        // Pencarian global (GlobalSearch)
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<Semester>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<Semester>(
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
                        query.order_by_desc(semesters::Column::Name)
                    } else {
                        query.order_by_asc(semesters::Column::Name)
                    }
                }
                "active" => {
                    if is_desc {
                        query.order_by_desc(semesters::Column::IsActive)
                    } else {
                        query.order_by_asc(semesters::Column::IsActive)
                    }
                }
                "start_date" => {
                    if is_desc {
                        query.order_by_desc(semesters::Column::StartDate)
                    } else {
                        query.order_by_asc(semesters::Column::StartDate)
                    }
                }
                "end_date" => {
                    if is_desc {
                        query.order_by_desc(semesters::Column::EndDate)
                    } else {
                        query.order_by_asc(semesters::Column::EndDate)
                    }
                }
                "academic_calendar_id" => {
                    if is_desc {
                        query.order_by_desc(semesters::Column::AcademicCalendarId)
                    } else {
                        query.order_by_asc(semesters::Column::AcademicCalendarId)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(semesters::Column::CreatedAt)
                    } else {
                        query.order_by_asc(semesters::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(semesters::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(semesters::Column::CreatedAt);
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
    ) -> Result<Option<semesters::Model>, AppError> {
        Semester::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(semesters::Column::FoundationId.eq(foundation_id)))
            .filter(semesters::Column::Name.eq(name))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
    /// Update semester
    pub async fn update(
        &self,
        id: i64,
        active_model: semesters::ActiveModel,
    ) -> Result<semesters::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Delete semester
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        Semester::delete_by_id(id)
            .exec(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
