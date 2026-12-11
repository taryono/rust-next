use super::dto::{
    NotificationLogResponse, NotificationStatusResponse, SendEmailRequest,
    SendNotificationResponse, SendWhatsAppRequest,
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
    ),
    components(schemas(
        SendEmailRequest,
        SendWhatsAppRequest,
        NotificationStatusResponse,
        SendNotificationResponse,
        NotificationLogResponse,
    )),
    tags((name = "Notifications", description = "Email Mandrill & WhatsApp Meta/MessageBird"))
)]
pub struct NotificationsApiDoc;
