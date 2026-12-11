use super::dto::{ChartDataResponse, ChartDataset, WidgetRequest, WidgetResponse};
use super::handler;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(handler::my_widgets, handler::list_widgets, handler::create_widget,
          handler::update_widget, handler::delete_widget, handler::chart_data),
    components(schemas(WidgetRequest, WidgetResponse, ChartDataResponse, ChartDataset)),
    tags((name = "Reports", description = "Reporting grafik per role"))
)]
pub struct ReportsApiDoc;
