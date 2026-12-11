// Pengiriman email via Mandrill + WhatsApp via Meta Cloud API /
// MessageBird (Bird). Setiap percobaan dicatat ke notification_logs.
use super::dto::{
    NotificationLogResponse, NotificationStatusResponse, SendEmailRequest,
    SendNotificationResponse, SendWhatsAppRequest,
};
use crate::config::database::Database;
use crate::config::AppConfig;
use crate::context::service_context::ServiceContext;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use entity::notification_logs;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder, Set};
use serde_json::{json, Value};

#[derive(Clone)]
pub struct NotificationService {
    db: Database,
    config: AppConfig,
    http: reqwest::Client,
}

struct SendOutcome {
    status: String,
    provider_message_id: Option<String>,
    provider_response: String,
}

impl NotificationService {
    pub fn new(db: Database, config: AppConfig) -> Self {
        Self {
            db,
            config,
            http: reqwest::Client::new(),
        }
    }

    fn conn(&self) -> &sea_orm::DatabaseConnection {
        self.db.get_connection()
    }

    pub fn status(&self) -> NotificationStatusResponse {
        let wa = self.config.whatsapp.as_ref();
        NotificationStatusResponse {
            email_configured: self.config.mandrill.is_some(),
            email_from: self.config.mandrill.as_ref().map(|m| m.from_email.clone()),
            whatsapp_configured: wa.is_some(),
            whatsapp_provider: wa.map(|w| w.provider.clone()),
            whatsapp_meta_ready: wa.map(|w| w.meta_ready()).unwrap_or(false),
            whatsapp_messagebird_ready: wa.map(|w| w.messagebird_ready()).unwrap_or(false),
        }
    }

    async fn write_log(
        &self,
        ctx: &ServiceContext,
        channel: &str,
        provider: &str,
        recipient: &str,
        subject: Option<String>,
        message: &str,
        outcome: &SendOutcome,
    ) -> Result<i64, AppError> {
        let now = chrono::Utc::now();
        let log = notification_logs::ActiveModel {
            foundation_id: Set(if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id }),
            channel: Set(channel.to_string()),
            provider: Set(provider.to_string()),
            recipient: Set(recipient.to_string()),
            subject: Set(subject),
            message: Set(message.to_string()),
            status: Set(outcome.status.clone()),
            provider_message_id: Set(outcome.provider_message_id.clone()),
            provider_response: Set(Some(outcome.provider_response.clone())),
            sent_by: Set(Some(ctx.user_id)),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        let inserted = log
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(inserted.id)
    }

    pub async fn send_email(
        &self,
        ctx: &ServiceContext,
        req: SendEmailRequest,
    ) -> Result<SendNotificationResponse, AppError> {
        let mandrill = self.config.mandrill.as_ref().ok_or_else(|| {
            AppError::BadRequest(
                "Email belum dikonfigurasi: isi MANDRILL_API_KEY dan MAIL_FROM_EMAIL di .env API"
                    .to_string(),
            )
        })?;
        let html = req.html.clone().unwrap_or_else(|| {
            req.text
                .clone()
                .unwrap_or_default()
                .replace('\n', "<br>")
        });
        let payload = json!({
            "key": mandrill.api_key,
            "message": {
                "html": html,
                "text": req.text.clone().unwrap_or_default(),
                "subject": req.subject,
                "from_email": mandrill.from_email,
                "from_name": mandrill.from_name,
                "to": [{ "email": req.to, "name": req.to_name.clone().unwrap_or_default(), "type": "to" }],
            }
        });
        let outcome = match self
            .http
            .post(format!("{}/messages/send.json", mandrill.api_base))
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => {
                let body = resp.text().await.unwrap_or_default();
                // Mandrill membalas array per penerima: [{email,status,_id,...}]
                let parsed: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                let first = parsed.get(0).cloned().unwrap_or(Value::Null);
                let status = first
                    .get("status")
                    .and_then(|v| v.as_str())
                    .unwrap_or("error")
                    .to_string();
                SendOutcome {
                    status: if ["sent", "queued", "scheduled"].contains(&status.as_str()) {
                        "sent".to_string()
                    } else {
                        "failed".to_string()
                    },
                    provider_message_id: first
                        .get("_id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    provider_response: body,
                }
            }
            Err(e) => SendOutcome {
                status: "failed".to_string(),
                provider_message_id: None,
                provider_response: e.to_string(),
            },
        };
        let log_id = self
            .write_log(
                ctx,
                "email",
                "mandrill",
                &req.to,
                Some(req.subject.clone()),
                req.text.as_deref().unwrap_or(&html),
                &outcome,
            )
            .await?;
        Ok(SendNotificationResponse {
            log_id,
            channel: "email".to_string(),
            provider: "mandrill".to_string(),
            recipient: req.to,
            status: outcome.status,
            provider_message_id: outcome.provider_message_id,
        })
    }

    pub async fn send_whatsapp(
        &self,
        ctx: &ServiceContext,
        req: SendWhatsAppRequest,
    ) -> Result<SendNotificationResponse, AppError> {
        let wa = self.config.whatsapp.as_ref().ok_or_else(|| {
            AppError::BadRequest(
                "WhatsApp belum dikonfigurasi: isi kredensial Meta (WHATSAPP_META_*) atau MessageBird (MESSAGEBIRD_*) di .env API"
                    .to_string(),
            )
        })?;
        let provider = req
            .provider
            .clone()
            .unwrap_or_else(|| wa.provider.clone())
            .to_lowercase();
        let to = normalize_phone(&req.to);
        let outcome = match provider.as_str() {
            "meta" => self.send_whatsapp_meta(wa, &to, &req).await,
            "messagebird" | "bird" => self.send_whatsapp_messagebird(wa, &to, &req).await,
            other => {
                return Err(AppError::BadRequest(format!(
                    "Provider WhatsApp tidak dikenal: {other} (pilih meta atau messagebird)"
                )))
            }
        };
        let message_text = req
            .message
            .clone()
            .unwrap_or_else(|| format!("[template: {}]", req.template_name.clone().unwrap_or_default()));
        let log_id = self
            .write_log(ctx, "whatsapp", &provider, &to, None, &message_text, &outcome)
            .await?;
        Ok(SendNotificationResponse {
            log_id,
            channel: "whatsapp".to_string(),
            provider,
            recipient: to,
            status: outcome.status,
            provider_message_id: outcome.provider_message_id,
        })
    }

    async fn send_whatsapp_meta(
        &self,
        wa: &crate::config::WhatsAppConfig,
        to: &str,
        req: &SendWhatsAppRequest,
    ) -> SendOutcome {
        if !wa.meta_ready() {
            return failed("Meta Cloud API belum dikonfigurasi (WHATSAPP_META_ACCESS_TOKEN / WHATSAPP_META_PHONE_NUMBER_ID)");
        }
        let payload = if let Some(template) = &req.template_name {
            let params: Vec<Value> = req
                .template_params
                .clone()
                .unwrap_or_default()
                .into_iter()
                .map(|p| json!({ "type": "text", "text": p }))
                .collect();
            json!({
                "messaging_product": "whatsapp",
                "to": to,
                "type": "template",
                "template": {
                    "name": template,
                    "language": { "code": req.template_language.clone().unwrap_or_else(|| "id".to_string()) },
                    "components": if params.is_empty() { json!([]) } else { json!([{ "type": "body", "parameters": params }]) },
                }
            })
        } else {
            json!({
                "messaging_product": "whatsapp",
                "to": to,
                "type": "text",
                "text": { "body": req.message.clone().unwrap_or_default() }
            })
        };
        let url = format!(
            "{}/{}/messages",
            wa.meta_api_base,
            wa.meta_phone_number_id.as_deref().unwrap_or_default()
        );
        match self
            .http
            .post(url)
            .bearer_auth(wa.meta_access_token.as_deref().unwrap_or_default())
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => {
                let ok = resp.status().is_success();
                let body = resp.text().await.unwrap_or_default();
                let parsed: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                SendOutcome {
                    status: if ok { "sent".into() } else { "failed".into() },
                    provider_message_id: parsed
                        .pointer("/messages/0/id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    provider_response: body,
                }
            }
            Err(e) => failed(&e.to_string()),
        }
    }

    async fn send_whatsapp_messagebird(
        &self,
        wa: &crate::config::WhatsAppConfig,
        to: &str,
        req: &SendWhatsAppRequest,
    ) -> SendOutcome {
        if !wa.messagebird_ready() {
            return failed("MessageBird belum dikonfigurasi (MESSAGEBIRD_ACCESS_KEY / WORKSPACE_ID / CHANNEL_ID)");
        }
        // Bird Channels API: POST /workspaces/{ws}/channels/{ch}/messages
        let payload = if let Some(template_id) = &req.template_name {
            json!({
                "receiver": { "contacts": [{ "identifierValue": format!("+{to}") }] },
                "template": { "id": template_id }
            })
        } else {
            json!({
                "receiver": { "contacts": [{ "identifierValue": format!("+{to}") }] },
                "body": { "type": "text", "text": { "text": req.message.clone().unwrap_or_default() } }
            })
        };
        let url = format!(
            "{}/workspaces/{}/channels/{}/messages",
            wa.messagebird_api_base,
            wa.messagebird_workspace_id.as_deref().unwrap_or_default(),
            wa.messagebird_channel_id.as_deref().unwrap_or_default()
        );
        match self
            .http
            .post(url)
            .header(
                "Authorization",
                format!("AccessKey {}", wa.messagebird_access_key.as_deref().unwrap_or_default()),
            )
            .json(&payload)
            .send()
            .await
        {
            Ok(resp) => {
                let ok = resp.status().is_success();
                let body = resp.text().await.unwrap_or_default();
                let parsed: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
                SendOutcome {
                    status: if ok { "sent".into() } else { "failed".into() },
                    provider_message_id: parsed
                        .get("id")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    provider_response: body,
                }
            }
            Err(e) => failed(&e.to_string()),
        }
    }

    pub async fn list_logs(
        &self,
        ctx: &ServiceContext,
        params: &PaginationParams,
    ) -> Result<PaginatedResponse<NotificationLogResponse>, AppError> {
        let mut query = notification_logs::Entity::find();
        if ctx.foundation_id != 0 {
            query = query.filter(notification_logs::Column::FoundationId.eq(ctx.foundation_id));
        }
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_from_entity::<notification_logs::Entity>(
            self.conn(),
            query,
            &db_name,
            params.search.as_deref(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = GlobalSearch::apply_column_filters_from_entity::<notification_logs::Entity>(
            self.conn(),
            query,
            &db_name,
            &params.column_filters(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = query.order_by_desc(notification_logs::Column::CreatedAt);
        let paginator = query.paginate(self.conn(), params.per_page());
        let total = paginator
            .num_items()
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        let items = paginator
            .fetch_page(params.page() - 1)
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(PaginatedResponse {
            data: items
                .into_iter()
                .map(|m| NotificationLogResponse {
                    id: m.id,
                    foundation_id: m.foundation_id,
                    channel: m.channel,
                    provider: m.provider,
                    recipient: m.recipient,
                    subject: m.subject,
                    message: m.message,
                    status: m.status,
                    provider_message_id: m.provider_message_id,
                    sent_by: m.sent_by,
                    created_at: m.created_at.to_rfc3339(),
                })
                .collect(),
            pagination: PaginationMeta::new(total, params.page(), params.per_page()),
        })
    }
}

fn failed(reason: &str) -> SendOutcome {
    SendOutcome {
        status: "failed".to_string(),
        provider_message_id: None,
        provider_response: reason.to_string(),
    }
}

/// Normalisasi nomor ke format internasional tanpa '+'.
/// 08xx -> 628xx, +62xx -> 62xx.
pub fn normalize_phone(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix('0') {
        format!("62{rest}")
    } else {
        digits
    }
}
