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
            .route("/logs", web::get().to(handler::logs))
            .route("/templates", web::get().to(handler::list_templates))
            .route("/templates", web::post().to(handler::create_template))
            .route("/templates/{id}", web::put().to(handler::update_template))
            .route("/templates/{id}", web::delete().to(handler::delete_template))
            .route("/send-template", web::post().to(handler::send_template))
            .route("/type-settings", web::get().to(handler::list_type_settings))
            .route("/type-settings", web::post().to(handler::upsert_type_setting)),
    );
}
