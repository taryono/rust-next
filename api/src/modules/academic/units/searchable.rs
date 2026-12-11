use crate::filters::global_search::{SearchColumn, Searchable};
use entity::units;

impl Searchable for units::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("units", "name"),
        ]
    }
}
