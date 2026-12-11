use crate::filters::global_search::{SearchColumn, Searchable};
use entity::departments;

impl Searchable for departments::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("departments", "name"),
        ]
    }
}
