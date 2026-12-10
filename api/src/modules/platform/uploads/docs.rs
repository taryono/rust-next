// ============================================================================
// docs.rs - OpenAPI Documentation
// ============================================================================
use super::dto::{
    ChunkResponse, CompleteUploadResponse, InitUploadRequest, InitUploadResponse,
    SyncLocalResponse, UploadStatusResponse,
};
use super::handler;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::init,
        handler::upload_chunk,
        handler::complete,
        handler::cancel,
        handler::status,
        handler::sync_local,
        handler::download,
    ),
    components(
        schemas(
            InitUploadRequest,
            InitUploadResponse,
            ChunkResponse,
            CompleteUploadResponse,
            UploadStatusResponse,
            SyncLocalResponse,
        )
    ),
    tags(
        (name = "Uploads", description = "Upload chunked ke server file SFTP dengan fallback lokal")
    ),
    modifiers(&SecurityAddon)
)]
pub struct UploadsApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                utoipa::openapi::security::SecurityScheme::Http(
                    utoipa::openapi::security::Http::new(
                        utoipa::openapi::security::HttpAuthScheme::Bearer,
                    ),
                ),
            )
        }
    }
}
