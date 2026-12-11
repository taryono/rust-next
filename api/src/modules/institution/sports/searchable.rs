use crate::filters::global_search::{SearchColumn, Searchable};
use entity::sports;

impl Searchable for sports::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("sports", "name"),
        ]
    }
}
