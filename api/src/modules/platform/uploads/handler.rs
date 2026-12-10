// ============================================================================
// handler.rs - Endpoint upload chunked + unduh file
// ============================================================================
use super::dto::{
    ChunkResponse, CompleteUploadResponse, InitUploadRequest, InitUploadResponse,
    SyncLocalResponse, UploadStatusResponse,
};
use crate::app_state::AppState;
use crate::context::ServiceContext;
use crate::errors::AppError;
use crate::utils::response::ApiResponse;
use actix_web::{web, HttpResponse, Result};

#[utoipa::path(
    post,
    path = "/api/uploads/init",
    request_body = InitUploadRequest,
    responses(
        (status = 201, description = "Sesi upload dibuat", body = InitUploadResponse),
        (status = 400, description = "Request tidak valid")
    ),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn init(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    body: web::Json<InitUploadRequest>,
) -> Result<HttpResponse, AppError> {
    let result = app_state
        .upload_service
        .init(ctx.user_id, body.into_inner())
        .await?;
    Ok(HttpResponse::Created().json(ApiResponse::success(result)))
}

#[utoipa::path(
    put,
    path = "/api/uploads/{upload_id}/chunk/{index}",
    params(
        ("upload_id" = String, Path, description = "ID sesi upload dari init"),
        ("index" = u64, Path, description = "Index chunk mulai dari 0")
    ),
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses(
        (status = 200, description = "Chunk diterima", body = ChunkResponse),
        (status = 400, description = "Index/ukuran chunk tidak valid")
    ),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn upload_chunk(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    path: web::Path<(String, u64)>,
    body: web::Bytes,
) -> Result<HttpResponse, AppError> {
    let (upload_id, index) = path.into_inner();
    let result = app_state
        .upload_service
        .save_chunk(ctx.user_id, &upload_id, index, &body)
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(result)))
}

#[utoipa::path(
    post,
    path = "/api/uploads/{upload_id}/complete",
    params(("upload_id" = String, Path, description = "ID sesi upload dari init")),
    responses(
        (status = 200, description = "File tersimpan (SFTP atau fallback lokal)", body = CompleteUploadResponse),
        (status = 400, description = "Chunk belum lengkap")
    ),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn complete(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let stored = app_state
        .upload_service
        .complete(ctx.user_id, &path.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(CompleteUploadResponse::from(stored))))
}

#[utoipa::path(
    delete,
    path = "/api/uploads/{upload_id}",
    params(("upload_id" = String, Path, description = "ID sesi upload dari init")),
    responses((status = 200, description = "Sesi upload dibatalkan")),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn cancel(
    app_state: web::Data<AppState>,
    ctx: ServiceContext,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    app_state
        .upload_service
        .cancel(ctx.user_id, &path.into_inner())
        .await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(serde_json::json!({
        "cancelled": true
    }))))
}

#[utoipa::path(
    get,
    path = "/api/uploads/status",
    responses((status = 200, description = "Status penyimpanan file", body = UploadStatusResponse)),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn status(app_state: web::Data<AppState>) -> Result<HttpResponse, AppError> {
    let storage = app_state.upload_service.storage();
    let health = storage.sftp_health().await;
    let config = storage.config();
    Ok(HttpResponse::Ok().json(ApiResponse::success(UploadStatusResponse {
        sftp_configured: health.configured,
        sftp_reachable: health.reachable,
        sftp_error: health.error,
        local_upload_path: config.upload_path.clone(),
        chunk_size: config.chunk_size,
        max_chunked_upload_size: config.max_chunked_upload_size,
    })))
}

#[utoipa::path(
    post,
    path = "/api/uploads/sync-local",
    responses((status = 200, description = "File fallback lokal dipindah ke SFTP", body = SyncLocalResponse)),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn sync_local(app_state: web::Data<AppState>) -> Result<HttpResponse, AppError> {
    let report = app_state
        .upload_service
        .storage()
        .sync_local_to_sftp()
        .await;
    Ok(HttpResponse::Ok().json(ApiResponse::success(SyncLocalResponse::from(report))))
}

/// Unduh file berdasarkan path tersimpan, mis.
/// GET /api/files/sftp:documents/<uuid>_ijazah.pdf
/// GET /api/files/uploads/users/<uuid>_foto.jpg
/// API mengambilkan dari server SFTP atau folder lokal sesuai prefix path.
#[utoipa::path(
    get,
    path = "/api/files/{path}",
    params(("path" = String, Path, description = "Path tersimpan dari respons upload")),
    responses(
        (status = 200, description = "Isi file"),
        (status = 404, description = "File tidak ditemukan")
    ),
    security(("bearer_auth" = [])),
    tag = "Uploads"
)]
pub async fn download(
    app_state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let stored_path = path.into_inner();
    let bytes = app_state
        .upload_service
        .storage()
        .read(&stored_path)
        .await?;
    let filename = stored_path
        .rsplit('/')
        .next()
        .unwrap_or("file")
        .to_string();
    Ok(HttpResponse::Ok()
        .content_type(content_type_for(&filename))
        .insert_header((
            actix_web::http::header::CONTENT_DISPOSITION,
            format!("inline; filename=\"{filename}\""),
        ))
        .body(bytes))
}

fn content_type_for(filename: &str) -> &'static str {
    let ext = filename
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "txt" | "md" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "json" => "application/json",
        "xml" => "application/xml",
        "html" => "text/html; charset=utf-8",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "zip" => "application/zip",
        "rar" => "application/vnd.rar",
        "7z" => "application/x-7z-compressed",
        _ => "application/octet-stream",
    }
}
