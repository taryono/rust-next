use super::dto::{ChartDataQuery, WidgetRequest};
use crate::app_state::AppState;
use crate::context::ServiceContext;
use crate::errors::AppError;
use crate::utils::response::ApiResponse;
use actix_web::{web, HttpResponse, Result};
use validator::Validate;

#[utoipa::path(get, path = "/api/reports/widgets",
    responses((status = 200, description = "Widget grafik yang boleh dilihat user")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn my_widgets(app_state: web::Data<AppState>, ctx: ServiceContext) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.report_service.my_widgets(&ctx).await?)))
}

#[utoipa::path(get, path = "/api/reports/widgets/manage",
    responses((status = 200, description = "Semua widget yayasan untuk dikelola")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn list_widgets(app_state: web::Data<AppState>, ctx: ServiceContext) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.report_service.list_widgets(&ctx).await?)))
}

#[utoipa::path(post, path = "/api/reports/widgets", request_body = WidgetRequest,
    responses((status = 201, description = "Widget dibuat")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn create_widget(app_state: web::Data<AppState>, ctx: ServiceContext, body: web::Json<WidgetRequest>) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    Ok(HttpResponse::Created().json(ApiResponse::success(app_state.report_service.create_widget(&ctx, req).await?)))
}

#[utoipa::path(put, path = "/api/reports/widgets/{id}", request_body = WidgetRequest,
    responses((status = 200, description = "Widget diperbarui")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn update_widget(app_state: web::Data<AppState>, ctx: ServiceContext, path: web::Path<i64>, body: web::Json<WidgetRequest>) -> Result<HttpResponse, AppError> {
    let req = body.into_inner();
    req.validate().map_err(|e| AppError::ValidationError(e.to_string()))?;
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.report_service.update_widget(&ctx, path.into_inner(), req).await?)))
}

#[utoipa::path(delete, path = "/api/reports/widgets/{id}",
    responses((status = 200, description = "Widget dihapus")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn delete_widget(app_state: web::Data<AppState>, ctx: ServiceContext, path: web::Path<i64>) -> Result<HttpResponse, AppError> {
    app_state.report_service.delete_widget(&ctx, path.into_inner()).await?;
    Ok(HttpResponse::Ok().json(ApiResponse::success("Widget dihapus")))
}

#[utoipa::path(get, path = "/api/reports/data/{key}", params(ChartDataQuery),
    responses((status = 200, description = "Data grafik labels + datasets, filter tanggal opsional ?from=YYYY-MM-DD&to=YYYY-MM-DD")),
    security(("bearer_auth" = [])), tag = "Reports")]
pub async fn chart_data(app_state: web::Data<AppState>, ctx: ServiceContext, path: web::Path<String>, query: web::Query<ChartDataQuery>) -> Result<HttpResponse, AppError> {
    Ok(HttpResponse::Ok().json(ApiResponse::success(app_state.report_service.chart_data(&ctx, &path.into_inner(), &query.into_inner()).await?)))
}
