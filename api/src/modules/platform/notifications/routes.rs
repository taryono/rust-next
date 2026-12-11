use crate::middleware::auth::JwtMiddleware;
use crate::modules::platform::notifications::handler;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/notifications")
            .wrap(crate::middleware::permission::PermissionMiddleware)
            .wrap(JwtMiddleware)
            .route("/status", web::get().to(handler::status))
            .route("/email", web::post().to(handler::send_email))
            .route("/whatsapp", web::post().to(handler::send_whatsapp))
            .route("/logs", web::get().to(handler::logs)),
    );
}
