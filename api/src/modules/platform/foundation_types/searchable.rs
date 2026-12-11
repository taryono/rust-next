use crate::filters::global_search::{SearchColumn, Searchable};
use entity::foundation_types;

impl Searchable for foundation_types::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("foundation_types", "name"),
        ]
    }
}
