use crate::filters::global_search::{SearchColumn, Searchable};
use entity::schools;

impl Searchable for schools::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("schools", "name"),
        ]
    }
}
