use crate::filters::global_search::{SearchColumn, Searchable};
use entity::semesters;

impl Searchable for semesters::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("semesters", "name"),
        ]
    }
}
