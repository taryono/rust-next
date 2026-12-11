use crate::filters::global_search::{SearchColumn, Searchable};
use entity::employees;

impl Searchable for employees::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("employees", "name"),
            SearchColumn::new("employees", "employee_number"),
        ]
    }
}
