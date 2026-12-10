// ============================================================================
// routes.rs - Route Configuration
// ============================================================================
use crate::config::AppConfig;
use crate::middleware::auth::JwtMiddleware;
use crate::modules::platform::uploads::handler;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Batas body per request = satu chunk (+ margin), bukan seluruh file.
    let payload_limit = AppConfig::from_env().chunk_size + 1024 * 1024;

    cfg.service(
        web::scope("/api/uploads")
            .wrap(crate::middleware::permission::PermissionMiddleware)
            .wrap(JwtMiddleware)
            .app_data(web::PayloadConfig::new(payload_limit))
            .route("/init", web::post().to(handler::init))
            .route("/status", web::get().to(handler::status))
            .route("/sync-local", web::post().to(handler::sync_local))
            .route("/{upload_id}/chunk/{index}", web::put().to(handler::upload_chunk))
            .route("/{upload_id}/complete", web::post().to(handler::complete))
            .route("/{upload_id}", web::delete().to(handler::cancel)),
    )
    .service(
        web::scope("/api/files")
            .wrap(crate::middleware::permission::PermissionMiddleware)
            .wrap(JwtMiddleware)
            .route("/{path:.*}", web::get().to(handler::download)),
    );
}
