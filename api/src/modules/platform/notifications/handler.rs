// Endpoint pengiriman email (Mandrill) & WhatsApp (Meta/MessageBird)
use super::dto::{SendEmailRequest, SendWhatsAppRequest};
use crate::app_state::AppState;
use crate::context::ServiceContext;
use crate::errors::AppError;
use crate::utils::pagination::PaginationParams;
use crate::utils::response::ApiResponse;
use actix_web::{web, HttpResponse, Result};
use validator::Validate;

#[utoipa::path(
    get,
    path = "/api/notifications/status",
    responses((status = 200, description = "Status konfigurasi email & WhatsApp")),
    security(("bearer_auth" = [])),
    tag = "Notifications"
)]
pub async fn status(app_state: web::Data<AppState>, _ctx: ServiceContext) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.notification_service.status())))
}

#[utoipa::path(
    post,
    path = "/api/notifications/email",
    request_body = SendEmailRequest,
    responses(
        (status = 200, description = "Email dikirim via Mandrill"),
        (status = 400, description = "Request tidak valid / belum dikonfigurasi")
    ),
    security(("bearer_auth" = [])),
    tag = "Notifications"
)]
pub async fn send_email(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<SendEmailRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    if req.html.as_deref().unwrap_or_default().is_empty()
        && req.text.as_deref().unwrap_or_default().is_empty()
    {
        return Err(AppError::BadRequest("Isi email (html atau text) wajib diisi".to_string()));
    }
    let result = app_state.notification_service.send_email(&ctx, req).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(
    post,
    path = "/api/notifications/whatsapp",
    request_body = SendWhatsAppRequest,
    responses(
        (status = 200, description = "WhatsApp dikirim via Meta/MessageBird"),
        (status = 400, description = "Request tidak valid / belum dikonfigurasi")
    ),
    security(("bearer_auth" = [])),
    tag = "Notifications"
)]
pub async fn send_whatsapp(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<SendWhatsAppRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate()
        .map_err(|e| AppError::ValidationError(e.to_string()))?;
    if req.message.as_deref().unwrap_or_default().is_empty() && req.template_name.is_none() {
        return Err(AppError::BadRequest(
            "Pesan WhatsApp atau template_name wajib diisi".to_string(),
        ));
    }
    let result = app_state.notification_service.send_whatsapp(&ctx, req).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(
    get,
    path = "/api/notifications/logs",
    params(PaginationParams),
    responses((status = 200, description = "Log pengiriman email & WhatsApp")),
    security(("bearer_auth" = [])),
    tag = "Notifications"
)]
pub async fn logs(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .notification_service
        .list_logs(&ctx, &query.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}
