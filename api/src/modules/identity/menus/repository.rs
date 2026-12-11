// ============================================================================
// repository.rs - Database Operations Only
// ============================================================================
use crate::config::database::Database;
use sea_orm::sea_query::ExprTrait as _;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::PaginationParams;
use entity::menu_permissions::{self, Entity as MenuPermission};
use entity::menu_roles::{self, Entity as MenuRole};
use entity::menus::{self, Entity as Menu};
use entity::permissions::{self, Entity as Permission};
use entity::roles::{self, Entity as Role};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set, TransactionTrait,
};

#[derive(Clone)]
pub struct MenuRepository {
    db: Database,
}

impl MenuRepository {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Helper method untuk akses connection
    pub fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    /// Create new menu.
    /// Kolom menus.id tidak AUTO_INCREMENT, jadi id dibuat max+1 di sini.
    pub async fn create(&self, active_model: menus::ActiveModel) -> Result<menus::Model, AppError> {
        let mut active_model = active_model;
        if matches!(active_model.id, sea_orm::ActiveValue::NotSet) {
            let max_id: Option<i64> = Menu::find()
                .select_only()
                .column_as(menus::Column::Id.max(), "max_id")
                .into_tuple()
                .one(self.conn())
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?
                .flatten();
            active_model.id = Set(max_id.unwrap_or(0) + 1);
        }
        active_model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find by ID
    pub async fn find_by_id(&self, id: i64) -> Result<Option<menus::Model>, AppError> {
        Menu::find_by_id(id)
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Find all with pagination and filters
    pub async fn find_all(
        &self,
        params: &PaginationParams,
        foundation_id: i64,
    ) -> Result<(Vec<menus::Model>, u64), AppError> {
        let mut query = Menu::find();

        // Filter by foundation_id if provided
        query = query.filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(menus::Column::FoundationId.eq(foundation_id)));

        // Pencarian global (GlobalSearch)
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<Menu>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<Menu>(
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
                "label" => {
                    if is_desc {
                        query.order_by_desc(menus::Column::Label)
                    } else {
                        query.order_by_asc(menus::Column::Label)
                    }
                }
                "created_at" => {
                    if is_desc {
                        query.order_by_desc(menus::Column::CreatedAt)
                    } else {
                        query.order_by_asc(menus::Column::CreatedAt)
                    }
                }
                _ => query.order_by_desc(menus::Column::CreatedAt),
            };
        } else {
            query = query.order_by_desc(menus::Column::CreatedAt);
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

    /// Find by label within a foundation
    pub async fn find_by_name(
        &self,
        label: &str,
        foundation_id: i64,
    ) -> Result<Option<menus::Model>, AppError> {
        Menu::find()
            .filter(sea_orm::Condition::any().add(sea_orm::sea_query::Expr::value(foundation_id).eq(0)).add(menus::Column::FoundationId.eq(foundation_id)))
            .filter(menus::Column::Label.eq(label))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
    /// Update menu
    pub async fn update(
        &self,
        id: i64,
        active_model: menus::ActiveModel,
    ) -> Result<menus::Model, AppError> {
        let mut model = active_model;
        model.id = Set(id);
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Delete menu beserta pembatasan role/permission-nya.
    pub async fn delete(&self, id: i64) -> Result<(), AppError> {
        let txn = self
            .conn()
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        MenuRole::delete_many()
            .filter(menu_roles::Column::MenuId.eq(id))
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        MenuPermission::delete_many()
            .filter(menu_permissions::Column::MenuId.eq(id))
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Menu::delete_by_id(id)
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        txn.commit()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    /// Jumlah submenu langsung di bawah menu ini.
    pub async fn count_children(&self, id: i64) -> Result<u64, AppError> {
        Menu::find()
            .filter(menus::Column::ParentId.eq(id))
            .count(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    /// Pembatasan tampil menu: (role_ids, permission_ids).
    pub async fn find_access(&self, menu_id: i64) -> Result<(Vec<i64>, Vec<i64>), AppError> {
        let role_ids = MenuRole::find()
            .filter(menu_roles::Column::MenuId.eq(menu_id))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.role_id)
            .collect();
        let permission_ids = MenuPermission::find()
            .filter(menu_permissions::Column::MenuId.eq(menu_id))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|r| r.permission_id)
            .collect();
        Ok((role_ids, permission_ids))
    }

    /// Ganti seluruh pembatasan role/permission menu dalam satu transaksi.
    pub async fn replace_access(
        &self,
        menu_id: i64,
        role_ids: &[i64],
        permission_ids: &[i64],
    ) -> Result<(), AppError> {
        let txn = self
            .conn()
            .begin()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        MenuRole::delete_many()
            .filter(menu_roles::Column::MenuId.eq(menu_id))
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        MenuPermission::delete_many()
            .filter(menu_permissions::Column::MenuId.eq(menu_id))
            .exec(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        for role_id in role_ids {
            menu_roles::ActiveModel {
                menu_id: Set(menu_id),
                role_id: Set(*role_id),
            }
            .insert(&txn)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        }
        for permission_id in permission_ids {
            menu_permissions::ActiveModel {
                menu_id: Set(menu_id),
                permission_id: Set(*permission_id),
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

    pub async fn count_existing_roles(&self, ids: &[i64]) -> Result<u64, AppError> {
        if ids.is_empty() {
            return Ok(0);
        }
        Role::find()
            .filter(roles::Column::Id.is_in(ids.iter().copied()))
            .count(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }

    pub async fn count_existing_permissions(&self, ids: &[i64]) -> Result<u64, AppError> {
        if ids.is_empty() {
            return Ok(0);
        }
        Permission::find()
            .filter(permissions::Column::Id.is_in(ids.iter().copied()))
            .count(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))
    }
}
