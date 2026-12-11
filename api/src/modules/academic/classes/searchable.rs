use crate::filters::global_search::{SearchColumn, Searchable};
use entity::classes;

impl Searchable for classes::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("classes", "name"),
        ]
    }
}
