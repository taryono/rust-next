use crate::filters::global_search::{SearchColumn, Searchable};
use entity::boarding_schools;

impl Searchable for boarding_schools::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("boarding_schools", "name"),
        ]
    }
}
