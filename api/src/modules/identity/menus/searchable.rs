use crate::filters::global_search::{SearchColumn, Searchable};
use entity::menus;

impl Searchable for menus::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("menus", "label"),
            SearchColumn::new("menus", "key"),
        ]
    }
}
