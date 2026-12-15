// src/modules/auth/routes.rs
use crate::modules::identity::auth::handler;
use actix_web::web;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/auth")
            .route("/register", web::post().to(handler::register))
            .route("/login", web::post().to(handler::login))
            .route("/refresh", web::post().to(handler::refresh))
            .route("/login-as", web::post().to(handler::login_as))
            .route("/verify-email", web::post().to(handler::verify_email))
            .route(
                "/resend-verification",
                web::post().to(handler::resend_verification),
            )
            .route("/forgot-password", web::post().to(handler::forgot_password))
            .route("/reset-password", web::post().to(handler::reset_password))
            .route("/logout", web::post().to(handler::logout))
            .route("/logout-all", web::post().to(handler::logout_all))
            .route("/sessions", web::get().to(handler::sessions))
            .route(
                "/sessions/{session_id}",
                web::delete().to(handler::revoke_session),
            ),
    );
}
