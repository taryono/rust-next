use crate::filters::global_search::{SearchColumn, Searchable};
use entity::applicants;

impl Searchable for applicants::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("applicants", "name"),
        ]
    }
}
