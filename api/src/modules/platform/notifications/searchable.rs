use crate::filters::global_search::{SearchColumn, Searchable};
use entity::notification_logs;

impl Searchable for notification_logs::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("notification_logs", "recipient"),
            SearchColumn::new("notification_logs", "subject"),
            SearchColumn::new("notification_logs", "message"),
        ]
    }
}
