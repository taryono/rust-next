use crate::filters::global_search::{SearchColumn, Searchable};
use entity::academic_years;

impl Searchable for academic_years::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("academic_years", "name"),
        ]
    }
}
