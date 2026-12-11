// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::units::{self, Entity as Unit};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

#[derive(Clone)]
pub struct UnitRepository {
    db: Database,
}

impl UnitRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Helper method untuk akses connection
    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    /// Create new unit
    pub async fn create(&self, active_model: units::ActiveModel) -> Result<units::Model, AppError> {
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find by ID
    pub async fn find_by_id(&self, id: i64) -> Result<Option<units::Model>, AppError> {
        Unit::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find all with pagination and filters
    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<units::Model>, u64), AppError> {
        let mut query = Unit::find();

        // Filter by foundation_id if provided
        if let Some(fid) = foundation_id {
            query = query.filter(units::Column::FoundationId.eq(fid));
        }

        // Pencarian global (GlobalSearch)
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<Unit>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<Unit>(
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
                        query.order_by_desc(units::Column::Name)
                    } else {
                        query.order_by_asc(units::Column::Name)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(units::Column::CreatedAt)
                    } else {
                        query.order_by_asc(units::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(units::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(units::Column::CreatedAt);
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
    ) -> Result<Option<units::Model>, AppError> {
        Unit::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(units::Column::FoundationId.eq(foundation_id)))
            .filter(units::Column::Name.eq(name))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
    /// Update unit
    pub async fn update(
        &self,
        id: i64,
        active_model: units::ActiveModel,
    ) -> Result<units::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Delete unit
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        Unit::delete_by_id(id)
            .exec(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }

    pub async fn get_options(&self, foundation_id: i64) -> Result<Vec<units::Model>, AppError> {
        let units = Unit::find()
            .select_only()
            .column(units::Column::Id)
            .column(units::Column::Name)
            .filter(units::Column::DeletedAt.is_null())
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(units::Column::FoundationId.eq(foundation_id)))
            .order_by_asc(units::Column::Name)
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?; // ← tambah ? di sini

        Ok(units)
    }
}
