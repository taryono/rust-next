// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::permissions::{self, Entity as Permission};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    Set,
};

#[derive(Clone)]
pub struct PermissionRepository {
    db: Database,
}

impl PermissionRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Helper method untuk akses connection
    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    /// Create new permission
    pub async fn create(
        &self,
        active_model: permissions::ActiveModel,
    ) -> Result<permissions::Model, AppError> {
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find by ID
    pub async fn find_by_id(&self, id: i64) -> Result<Option<permissions::Model>, AppError> {
        Permission::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find all with pagination and filters
    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<permissions::Model>, u64), AppError> {
        let mut query = Permission::find();

        // Filter by foundation_id if provided
        if let Some(fid) = foundation_id {
            query = query.filter(permissions::Column::FoundationId.eq(fid));
        }

        // Pencarian global (GlobalSearch)
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<Permission>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<Permission>(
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
                        query.order_by_desc(permissions::Column::Name)
                    } else {
                        query.order_by_asc(permissions::Column::Name)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(permissions::Column::CreatedAt)
                    } else {
                        query.order_by_asc(permissions::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(permissions::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(permissions::Column::CreatedAt);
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
    ) -> Result<Option<permissions::Model>, AppError> {
        Permission::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(permissions::Column::FoundationId.eq(foundation_id)))
            .filter(permissions::Column::Name.contains(name))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
    /// Update permission
    pub async fn update(
        &self,
        id: i64,
        active_model: permissions::ActiveModel,
    ) -> Result<permissions::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Delete permission
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        Permission::delete_by_id(id)
            .exec(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
