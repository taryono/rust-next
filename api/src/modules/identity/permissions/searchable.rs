use crate::filters::global_search::{SearchColumn, Searchable};
use entity::permissions;

impl Searchable for permissions::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("permissions", "name"),
            SearchColumn::new("permissions", "code"),
        ]
    }
}
