// Endpoint pengiriman email (Mandrill) & WhatsApp (Meta/MessageBird)
use super::dto::{
    SendEmailRequest, SendTemplateRequest, SendWhatsAppRequest, TemplateRequest,
    TypeSettingRequest,
};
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

#[utoipa::path(get, path = "/api/notifications/templates", params(PaginationParams),
    responses((status = 200, description = "Daftar template yayasan")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn list_templates(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse, AppError> {
    let result = app_state.notification_service.list_templates(&ctx, &query.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(post, path = "/api/notifications/templates", request_body = TemplateRequest,
    responses((status = 201, description = "Template dibuat")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn create_template(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<TemplateRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let result = app_state.notification_service.create_template(&ctx, req).await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(result)))
}

#[utoipa::path(put, path = "/api/notifications/templates/{id}", request_body = TemplateRequest,
    responses((status = 200, description = "Template diperbarui")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn update_template(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    path: web::Path<i64>,
    body: web::Json<TemplateRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let result = app_state.notification_service.update_template(&ctx, path.into_inner(), req).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(delete, path = "/api/notifications/templates/{id}",
    responses((status = 200, description = "Template dihapus")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn delete_template(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    path: web::Path<i64>,
) -> Result<HttpResponse, AppError> {
    app_state.notification_service.delete_template(&ctx, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success("Template dihapus")))
}

#[utoipa::path(post, path = "/api/notifications/send-template", request_body = SendTemplateRequest,
    responses((status = 200, description = "Kirim memakai template yayasan")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn send_template(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<SendTemplateRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    let result = app_state.notification_service.send_template(&ctx, req).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(get, path = "/api/notifications/type-settings",
    responses((status = 200, description = "Pengaturan aktif/nonaktif jenis pengiriman yayasan")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn list_type_settings(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
) -> Result<HttpResponse, AppError> {
    let result = app_state.notification_service.list_type_settings(&ctx).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(post, path = "/api/notifications/type-settings", request_body = TypeSettingRequest,
    responses((status = 200, description = "Pengaturan jenis pengiriman disimpan")),
    security(("bearer_auth" = [])), tag = "Notifications")]
pub async fn upsert_type_setting(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<TypeSettingRequest>,
) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    if !req.is_active && req.reason.as_deref().unwrap_or_default().trim().is_empty() {
        return Err(AppError::BadRequest(
            "Alasan wajib diisi bila jenis pengiriman dinonaktifkan".to_string(),
        ));
    }
    let result = app_state.notification_service.upsert_type_setting(&ctx, req).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}
