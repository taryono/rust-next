use crate::filters::global_search::{SearchColumn, Searchable};
use entity::attendances;

impl Searchable for attendances::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("attendances", "status"),
            SearchColumn::new("attendances", "notes"),
        ]
    }
}
