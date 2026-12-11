use crate::filters::global_search::{SearchColumn, Searchable};
use entity::roles;

impl Searchable for roles::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("roles", "name"),
            SearchColumn::new("roles", "code"),
        ]
    }
}
