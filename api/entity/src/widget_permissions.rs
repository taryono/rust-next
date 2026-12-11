use sea_orm::entity::prelude::*;
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "widget_permissions")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub widget_id: i64,
    #[sea_orm(primary_key)]
    pub permission_id: i64,
}
#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
impl ActiveModelBehavior for ActiveModel {}
