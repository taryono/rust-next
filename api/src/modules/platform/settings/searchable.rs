use crate::filters::global_search::{SearchColumn, Searchable};
use entity::settings;

impl Searchable for settings::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("settings", "name"),
        ]
    }
}
