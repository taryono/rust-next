use crate::filters::global_search::{SearchColumn, Searchable};
use entity::rooms;

impl Searchable for rooms::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("rooms", "name"),
        ]
    }
}
