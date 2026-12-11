use crate::filters::global_search::{SearchColumn, Searchable};
use entity::positions;

impl Searchable for positions::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("positions", "name"),
        ]
    }
}
