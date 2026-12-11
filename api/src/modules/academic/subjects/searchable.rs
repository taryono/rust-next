use crate::filters::global_search::{SearchColumn, Searchable};
use entity::subjects;

impl Searchable for subjects::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("subjects", "name"),
        ]
    }
}
