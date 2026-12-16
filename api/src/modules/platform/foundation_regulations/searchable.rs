use crate::filters::global_search::{SearchColumn, SearchRelation, Searchable};
use entity::foundation_regulations;

impl Searchable for foundation_regulations::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        // Tabel ini tidak punya kolom teks; kolom pertama menentukan
        // tabel utama untuk filter per kolom f_<kolom>.
        vec![SearchColumn::new("foundation_regulations", "is_active")]
    }

    fn searchable_relations() -> Vec<SearchRelation> {
        vec![
            SearchRelation::new(
                "regulations",
                "foundation_regulations.regulation_id = regulations.id",
            )
            .columns(&["name", "code"]),
        ]
    }
}
