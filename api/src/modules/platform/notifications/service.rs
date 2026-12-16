// Pengiriman email via Mandrill + WhatsApp via Meta Cloud API /
// MessageBird (Bird). Setiap percobaan dicatat ke notification_logs.
use super::dto::{
    NotificationLogResponse, NotificationStatusResponse, SendEmailRequest,
    SendNotificationResponse, SendTemplateRequest, SendWhatsAppRequest, TemplateRequest,
    TemplateResponse, TypeSettingRequest, TypeSettingResponse,
};
use crate::config::database::Database;
use crate::config::AppConfig;
use crate::context::service_context::ServiceContext;
use crate::errors::AppError;
use crate::filters::global_search::GlobalSearch;
use crate::utils::pagination::{PaginatedResponse, PaginationMeta, PaginationParams};
use entity::{notification_logs, notification_templates, notification_type_settings};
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


    fn template_response(m: notification_templates::Model) -> TemplateResponse {
        let mut variables = extract_variables(&m.body);
        if let Some(subject) = &m.subject {
            for v in extract_variables(subject) {
                if !variables.contains(&v) {
                    variables.push(v);
                }
            }
        }
        TemplateResponse {
            id: m.id,
            foundation_id: m.foundation_id,
            channel: m.channel,
            r#type: m.r#type,
            name: m.name,
            subject: m.subject,
            body: m.body,
            provider_template_name: m.provider_template_name,
            provider_template_language: m.provider_template_language,
            is_active: m.is_active != 0,
            variables,
        }
    }

    pub async fn list_templates(
        &self,
        ctx: &ServiceContext,
        params: &PaginationParams,
    ) -> Result<PaginatedResponse<TemplateResponse>, AppError> {
        let mut query = notification_templates::Entity::find()
            .filter(notification_templates::Column::DeletedAt.is_null());
        if ctx.foundation_id != 0 {
            query = query.filter(
                notification_templates::Column::FoundationId.eq(ctx.foundation_id),
            );
        }
        let db_name = self.db.get_db_name()?;
        query = GlobalSearch::apply_column_filters_from_entity::<notification_templates::Entity>(
            self.conn(),
            query,
            &db_name,
            &params.column_filters(),
        )
        .await
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        query = query
            .order_by_asc(notification_templates::Column::Channel)
            .order_by_asc(notification_templates::Column::Type);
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
            data: items.into_iter().map(Self::template_response).collect(),
            pagination: PaginationMeta::new(total, params.page(), params.per_page()),
        })
    }

    pub async fn create_template(
        &self,
        ctx: &ServiceContext,
        req: TemplateRequest,
    ) -> Result<TemplateResponse, AppError> {
        let now = chrono::Utc::now();
        let model = notification_templates::ActiveModel {
            foundation_id: Set(if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id }),
            channel: Set(req.channel),
            r#type: Set(req.r#type),
            name: Set(req.name),
            subject: Set(req.subject),
            body: Set(req.body),
            provider_template_name: Set(req.provider_template_name),
            provider_template_language: Set(req.provider_template_language),
            is_active: Set(if req.is_active.unwrap_or(true) { 1 } else { 0 }),
            created_at: Set(now),
            updated_at: Set(now),
            ..Default::default()
        };
        let inserted = model
            .insert(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(Self::template_response(inserted))
    }

    async fn find_template_owned(
        &self,
        ctx: &ServiceContext,
        id: i64,
    ) -> Result<notification_templates::Model, AppError> {
        let model = notification_templates::Entity::find_by_id(id)
            .filter(notification_templates::Column::DeletedAt.is_null())
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .ok_or_else(|| AppError::not_found("Template tidak ditemukan".to_string()))?;
        if ctx.foundation_id != 0 && model.foundation_id != ctx.foundation_id {
            return Err(AppError::not_found("Template tidak ditemukan".to_string()));
        }
        Ok(model)
    }

    pub async fn update_template(
        &self,
        ctx: &ServiceContext,
        id: i64,
        req: TemplateRequest,
    ) -> Result<TemplateResponse, AppError> {
        let existing = self.find_template_owned(ctx, id).await?;
        let mut model: notification_templates::ActiveModel = existing.into();
        model.channel = Set(req.channel);
        model.r#type = Set(req.r#type);
        model.name = Set(req.name);
        model.subject = Set(req.subject);
        model.body = Set(req.body);
        model.provider_template_name = Set(req.provider_template_name);
        model.provider_template_language = Set(req.provider_template_language);
        if let Some(active) = req.is_active {
            model.is_active = Set(if active { 1 } else { 0 });
        }
        model.updated_at = Set(chrono::Utc::now());
        let updated = model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(Self::template_response(updated))
    }

    pub async fn delete_template(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        let existing = self.find_template_owned(ctx, id).await?;
        let mut model: notification_templates::ActiveModel = existing.into();
        model.deleted_at = Set(Some(chrono::Utc::now()));
        model
            .update(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(())
    }

    /// Ambil template aktif milik yayasan; bila tidak ada, pakai
    /// template yayasan 1 sebagai bawaan.
    async fn resolve_template(
        &self,
        foundation_id: i64,
        channel: &str,
        r#type: &str,
    ) -> Result<notification_templates::Model, AppError> {
        for fid in [foundation_id, 1] {
            let found = notification_templates::Entity::find()
                .filter(notification_templates::Column::FoundationId.eq(fid))
                .filter(notification_templates::Column::Channel.eq(channel))
                .filter(notification_templates::Column::Type.eq(r#type))
                .filter(notification_templates::Column::IsActive.eq(1))
                .filter(notification_templates::Column::DeletedAt.is_null())
                .one(self.conn())
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            if let Some(model) = found {
                return Ok(model);
            }
            if fid == 1 {
                break;
            }
        }
        Err(AppError::not_found(format!(
            "Template {channel} jenis '{type}' belum dibuat untuk yayasan ini maupun yayasan 1",
            type = r#type
        )))
    }

    pub async fn send_template(
        &self,
        ctx: &ServiceContext,
        req: SendTemplateRequest,
    ) -> Result<SendNotificationResponse, AppError> {
        let foundation_id = if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id };
        if let Some(reason) = self
            .type_disabled_reason(foundation_id, &req.channel, &req.r#type)
            .await?
        {
            // Tidak dikirim, tapi tercatat di log sebagai skipped.
            let outcome = SendOutcome {
                status: "skipped".to_string(),
                provider_message_id: None,
                provider_response: reason.clone(),
            };
            let provider = if req.channel == "email" { "mandrill" } else { "meta" };
            let log_id = self
                .write_log(
                    ctx,
                    &req.channel,
                    provider,
                    &req.to,
                    Some(format!("[{}] dilewati", req.r#type)),
                    &reason,
                    &outcome,
                )
                .await?;
            return Ok(SendNotificationResponse {
                log_id,
                channel: req.channel.clone(),
                provider: provider.to_string(),
                recipient: req.to.clone(),
                status: "skipped".to_string(),
                provider_message_id: None,
            });
        }
        let template = self
            .resolve_template(foundation_id, &req.channel, &req.r#type)
            .await?;
        let variables = req.variables.clone().unwrap_or_default();
        let body = render_template(&template.body, &variables);
        match req.channel.as_str() {
            "email" => {
                let subject = render_template(
                    template.subject.as_deref().unwrap_or(&template.name),
                    &variables,
                );
                self.send_email(
                    ctx,
                    SendEmailRequest {
                        to: req.to,
                        to_name: req.to_name,
                        subject,
                        html: Some(body.replace('\n', "<br>")),
                        text: Some(body),
                    },
                )
                .await
            }
            "whatsapp" => {
                // Bila template terdaftar di provider, parameter diisi
                // mengikuti urutan variabel pada body.
                let (template_name, template_params) =
                    match &template.provider_template_name {
                        Some(name) => {
                            let params = extract_variables(&template.body)
                                .into_iter()
                                .map(|v| variables.get(&v).cloned().unwrap_or_default())
                                .collect();
                            (Some(name.clone()), Some(params))
                        }
                        None => (None, None),
                    };
                self.send_whatsapp(
                    ctx,
                    SendWhatsAppRequest {
                        to: req.to,
                        message: Some(body),
                        template_name,
                        template_language: template.provider_template_language.clone(),
                        template_params,
                        provider: req.provider,
                    },
                )
                .await
            }
            other => Err(AppError::BadRequest(format!(
                "Channel tidak dikenal: {other} (pilih email atau whatsapp)"
            ))),
        }
    }


    /// Jenis pesan bawaan; jenis tambahan dari template yayasan
    /// ikut ditampilkan di halaman kelola.
    pub const KNOWN_TYPES: [&'static str; 7] = [
        "verifikasi_registrasi",
        "reset_password",
        "va_registrasi",
        "va_uang_pangkal",
        "va_spp",
        "pembayaran_sukses",
        "reminder_pembayaran",
    ];

    pub async fn list_type_settings(
        &self,
        ctx: &ServiceContext,
    ) -> Result<Vec<TypeSettingResponse>, AppError> {
        let foundation_id = if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id };
        let rows = notification_type_settings::Entity::find()
            .filter(notification_type_settings::Column::FoundationId.eq(foundation_id))
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        // Jenis dari template yayasan ini + bawaan.
        let template_types: Vec<String> = notification_templates::Entity::find()
            .filter(notification_templates::Column::FoundationId.eq(foundation_id))
            .filter(notification_templates::Column::DeletedAt.is_null())
            .all(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|t| t.r#type)
            .collect();
        let mut types: Vec<String> = Self::KNOWN_TYPES.iter().map(|t| t.to_string()).collect();
        for t in template_types {
            if !types.contains(&t) {
                types.push(t);
            }
        }
        let mut out = Vec::new();
        for channel in ["email", "whatsapp"] {
            // Pengaturan umum "*" lebih dulu.
            for r#type in std::iter::once("*".to_string()).chain(types.iter().cloned()) {
                let row = rows
                    .iter()
                    .find(|r| r.channel == channel && r.r#type == r#type);
                out.push(TypeSettingResponse {
                    id: row.map(|r| r.id),
                    foundation_id,
                    channel: channel.to_string(),
                    is_global: r#type == "*",
                    r#type,
                    is_active: row.map(|r| r.is_active != 0).unwrap_or(true),
                    reason: row.and_then(|r| r.reason.clone()),
                });
            }
        }
        Ok(out)
    }

    pub async fn upsert_type_setting(
        &self,
        ctx: &ServiceContext,
        req: TypeSettingRequest,
    ) -> Result<TypeSettingResponse, AppError> {
        let foundation_id = if ctx.foundation_id == 0 { 1 } else { ctx.foundation_id };
        let existing = notification_type_settings::Entity::find()
            .filter(notification_type_settings::Column::FoundationId.eq(foundation_id))
            .filter(notification_type_settings::Column::Channel.eq(&req.channel))
            .filter(notification_type_settings::Column::Type.eq(&req.r#type))
            .one(self.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        let now = chrono::Utc::now();
        let saved = match existing {
            Some(model) => {
                let mut active: notification_type_settings::ActiveModel = model.into();
                active.is_active = Set(if req.is_active { 1 } else { 0 });
                active.reason = Set(if req.is_active { None } else { req.reason.clone() });
                active.updated_at = Set(now);
                active.update(self.conn()).await
            }
            None => {
                notification_type_settings::ActiveModel {
                    foundation_id: Set(foundation_id),
                    channel: Set(req.channel.clone()),
                    r#type: Set(req.r#type.clone()),
                    is_active: Set(if req.is_active { 1 } else { 0 }),
                    reason: Set(if req.is_active { None } else { req.reason.clone() }),
                    created_at: Set(now),
                    updated_at: Set(now),
                    ..Default::default()
                }
                .insert(self.conn())
                .await
            }
        }
        .map_err(|e| AppError::DatabaseError(e.to_string()))?;
        Ok(TypeSettingResponse {
            id: Some(saved.id),
            foundation_id: saved.foundation_id,
            channel: saved.channel,
            is_global: saved.r#type == "*",
            r#type: saved.r#type,
            is_active: saved.is_active != 0,
            reason: saved.reason,
        })
    }

    /// None = boleh kirim. Some(alasan) = jenis/channel dimatikan
    /// yayasan ini. Pengaturan jenis spesifik menang atas "*".
    async fn type_disabled_reason(
        &self,
        foundation_id: i64,
        channel: &str,
        r#type: &str,
    ) -> Result<Option<String>, AppError> {
        for t in [r#type, "*"] {
            let row = notification_type_settings::Entity::find()
                .filter(notification_type_settings::Column::FoundationId.eq(foundation_id))
                .filter(notification_type_settings::Column::Channel.eq(channel))
                .filter(notification_type_settings::Column::Type.eq(t))
                .one(self.conn())
                .await
                .map_err(|e| AppError::DatabaseError(e.to_string()))?;
            if let Some(row) = row {
                if row.is_active == 0 {
                    return Ok(Some(row.reason.unwrap_or_else(|| {
                        if t == "*" {
                            format!("Semua pengiriman {channel} dinonaktifkan yayasan ini")
                        } else {
                            format!("Jenis {type} via {channel} dinonaktifkan yayasan ini", type = r#type)
                        }
                    })));
                }
                // Baris spesifik aktif = boleh, walau "*" mati.
                if t == r#type {
                    return Ok(None);
                }
            }
        }
        Ok(None)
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

/// Variabel {{nama}} dalam teks, berurutan sesuai kemunculan pertama.
pub fn extract_variables(text: &str) -> Vec<String> {
    let mut vars: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) => {
                let name = after[..end].trim().to_string();
                if !name.is_empty() && !vars.contains(&name) {
                    vars.push(name);
                }
                rest = &after[end + 2..];
            }
            None => break,
        }
    }
    vars
}

/// Ganti {{variabel}} dengan nilai; variabel tanpa nilai dibiarkan
/// apa adanya agar terlihat saat pengujian template.
pub fn render_template(
    text: &str,
    variables: &std::collections::HashMap<String, String>,
) -> String {
    let mut out = text.to_string();
    for (key, value) in variables {
        out = out.replace(&format!("{{{{{key}}}}}"), value);
        out = out.replace(&format!("{{{{ {key} }}}}"), value);
    }
    out
}
