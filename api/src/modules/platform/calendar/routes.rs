use crate::middleware::auth::JwtMiddleware;
use crate::modules::platform::calendar::handler;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/calendar")
            .wrap(crate::middleware::permission::PermissionMiddleware)
            .wrap(JwtMiddleware)
            .route("/events", web::get().to(handler::list_events))
            .route("/events", web::post().to(handler::create_event))
            .route("/events/{id}", web::put().to(handler::update_event))
            .route("/events/{id}", web::delete().to(handler::delete_event)),
    );
}
