use crate::filters::global_search::{SearchColumn, Searchable};
use entity::class_levels;

impl Searchable for class_levels::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("class_levels", "name"),
        ]
    }
}
