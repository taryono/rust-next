use super::dto::{CalendarEventResponse, EventExtendedProps, EventRequest};
use super::handler;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(handler::list_events, handler::create_event, handler::update_event, handler::delete_event),
    components(schemas(EventRequest, CalendarEventResponse, EventExtendedProps)),
    tags((name = "Calendar", description = "Kalender event sekolah"))
)]
pub struct CalendarApiDoc;
