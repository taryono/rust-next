use crate::middleware::auth::JwtMiddleware;
use crate::modules::platform::reports::handler;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/reports")
            .wrap(crate::middleware::permission::PermissionMiddleware)
            .wrap(JwtMiddleware)
            .route("/widgets", web::get().to(handler::my_widgets))
            .route("/widgets/manage", web::get().to(handler::list_widgets))
            .route("/widgets", web::post().to(handler::create_widget))
            .route("/widgets/{id}", web::put().to(handler::update_widget))
            .route("/widgets/{id}", web::delete().to(handler::delete_widget))
            .route("/data/{key}", web::get().to(handler::chart_data)),
    );
}
