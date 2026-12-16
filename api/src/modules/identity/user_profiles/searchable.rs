use crate::filters::global_search::{SearchColumn, SearchRelation, Searchable};
use entity::user_profiles;

impl Searchable for user_profiles::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("user_profiles", "phone"),
            SearchColumn::new("user_profiles", "city"),
            SearchColumn::new("user_profiles", "province"),
        ]
    }

    fn searchable_relations() -> Vec<SearchRelation> {
        vec![
            SearchRelation::new("users", "user_profiles.user_id = users.id")
                .columns(&["name", "email"]),
        ]
    }
}
