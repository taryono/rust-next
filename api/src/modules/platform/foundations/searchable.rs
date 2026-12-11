use crate::filters::global_search::{SearchColumn, Searchable};
use entity::foundations;

impl Searchable for foundations::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("foundations", "name"),
        ]
    }
}
