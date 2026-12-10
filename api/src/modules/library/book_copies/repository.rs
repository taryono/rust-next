// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::book_copies::{self, Entity as BookCopy};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set,
};

#[derive(Clone)]
pub struct BookCopyRepository {
    db: Database,
}

impl BookCopyRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    pub async fn create(
        &self,
        active_model: book_copies::ActiveModel,
    ) -> Result<book_copies::Model, AppError> {
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Option<book_copies::Model>, AppError> {
        BookCopy::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    pub async fn find_all_old(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<book_copies::Model>, u64), AppError> {
        let mut query = BookCopy::find();

        if let Some(fid) = foundation_id {
            query = query.filter(book_copies::Column::FoundationId.eq(fid));
        }

        if let Some(ref search) = params.search {
            query = query.filter(
                Condition::any()
                    .add(book_copies::Column::InventoryNumber.contains(search))
                    .add(book_copies::Column::Barcode.contains(search)),
            );
        }

        if let Some(ref sort_by) = params.sort_by {
            let is_desc = params.sort_order.as_deref() == Some("desc");

            query = match sort_by.as_str() {
                "inventory_number" | "name" => {
                    if is_desc {
                        query.order_by_desc(book_copies::Column::InventoryNumber)
                    } else {
                        query.order_by_asc(book_copies::Column::InventoryNumber)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(book_copies::Column::CreatedAt)
                    } else {
                        query.order_by_asc(book_copies::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(book_copies::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(book_copies::Column::CreatedAt);
        }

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

    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<(Vec<book_copies::Model>, u64), AppError> {
        let mut query = BookCopy::find();

        if let Some(fid) = foundation_id {
            query = query.filter(book_copies::Column::FoundationId.eq(fid));
        }

        let db_name = self.db.get_db_name()?;

        query = GlobalSearch::apply_from_entity::<BookCopy>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        if let Some(ref sort_by) = params.sort_by {
            let is_desc = params.sort_order.as_deref() == Some("desc");

            query = match sort_by.as_str() {
                "inventory_number" | "name" => {
                    if is_desc {
                        query.order_by_desc(book_copies::Column::InventoryNumber)
                    } else {
                        query.order_by_asc(book_copies::Column::InventoryNumber)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(book_copies::Column::CreatedAt)
                    } else {
                        query.order_by_asc(book_copies::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(book_copies::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(book_copies::Column::CreatedAt);
        }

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

    pub async fn find_by_inventory_number(
        &self,
        inventory_number: &str,
        foundation_id: i64,
    ) -> Result<Option<book_copies::Model>, AppError> {
        BookCopy::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(book_copies::Column::FoundationId.eq(foundation_id)))
            .filter(book_copies::Column::InventoryNumber.eq(inventory_number))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    pub async fn update(
        &self,
        id: i64,
        active_model: book_copies::ActiveModel,
    ) -> Result<book_copies::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        BookCopy::delete_by_id(id)
            .exec(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;

        Ok(())
    }
}
