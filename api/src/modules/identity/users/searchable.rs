use crate::filters::global_search::{SearchColumn, Searchable};
use entity::users;

impl Searchable for users::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("users", "name"),
            SearchColumn::new("users", "email"),
        ]
    }
}
