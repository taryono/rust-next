use super::dto::{
    NotificationLogResponse, NotificationStatusResponse, SendEmailRequest,
    SendNotificationResponse, SendTemplateRequest, SendWhatsAppRequest, TemplateRequest,
    TemplateResponse, TypeSettingRequest, TypeSettingResponse,
};
use super::handler;
use utoipa::OpenApi;

#[derive(OpenApi)]
#[openapi(
    paths(
        handler::status,
        handler::send_email,
        handler::send_whatsapp,
        handler::logs,
        handler::list_templates,
        handler::create_template,
        handler::update_template,
        handler::delete_template,
        handler::send_template,
        handler::list_type_settings,
        handler::upsert_type_setting,
    ),
    components(schemas(
        SendEmailRequest,
        SendWhatsAppRequest,
        NotificationStatusResponse,
        SendNotificationResponse,
        NotificationLogResponse,
        TemplateRequest,
        TemplateResponse,
        SendTemplateRequest,
        TypeSettingRequest,
        TypeSettingResponse,
    )),
    tags((name = "Notifications", description = "Email Mandrill & WhatsApp Meta/MessageBird"))
)]
pub struct NotificationsApiDoc;
