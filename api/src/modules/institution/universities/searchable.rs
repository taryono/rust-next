use crate::filters::global_search::{SearchColumn, Searchable};
use entity::universities;

impl Searchable for universities::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("universities", "name"),
        ]
    }
}
