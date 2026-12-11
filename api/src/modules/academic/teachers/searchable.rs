use crate::filters::global_search::{SearchColumn, Searchable};
use entity::teachers;

impl Searchable for teachers::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("teachers", "name"),
            SearchColumn::new("teachers", "employee_number"),
        ]
    }
}
