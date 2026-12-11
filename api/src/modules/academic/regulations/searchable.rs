use crate::filters::global_search::{SearchColumn, Searchable};
use entity::regulations;

impl Searchable for regulations::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("regulations", "name"),
            SearchColumn::new("regulations", "code"),
        ]
    }
}
