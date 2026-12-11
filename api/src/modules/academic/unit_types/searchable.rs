use crate::filters::global_search::{SearchColumn, Searchable};
use entity::unit_types;

impl Searchable for unit_types::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("unit_types", "name"),
        ]
    }
}
