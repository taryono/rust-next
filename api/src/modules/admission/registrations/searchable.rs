use crate::filters::global_search::{SearchColumn, Searchable};
use entity::registrations;

impl Searchable for registrations::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("registrations", "name"),
        ]
    }
}
