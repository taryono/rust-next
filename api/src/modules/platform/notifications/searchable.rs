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

use entity::notification_templates;

impl Searchable for notification_templates::Entity {
    fn searchable_columns() -> Vec<SearchColumn> {
        vec![
            SearchColumn::new("notification_templates", "name"),
            SearchColumn::new("notification_templates", "type"),
            SearchColumn::new("notification_templates", "channel"),
        ]
    }
}
