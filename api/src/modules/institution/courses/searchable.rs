use crate::filters::global_search::{SearchColumn, Searchable};
use entity::courses;

impl Searchable for courses::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("courses", "name"),
        ]
    }
}
