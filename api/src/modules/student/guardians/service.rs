// ============================================================================
// api/src/modules/guardians/service.rs
// service.rs - Business Logic Only
// ============================================================================
use super::dto::{CreateGuardianRequest, GuardianResponse, UpdateGuardianRequest};
use crate::context::service_context::ServiceContext;
use super::repository::GuardianRepository;
use crate::errors::AppError;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use entity::guardians;
use sea_orm::Set;
use validator::Validate;

#[derive(Clone)]
pub struct GuardianService {
    repository: GuardianRepository,
}

impl GuardianService {
    pub fn new(repository: GuardianRepository) -> Self {
        Self { repository }
    }

    /// Create new guardian with validation
    pub async fn create(
        &self,
        ctx: &ServiceContext,
        request: CreateGuardianRequest,
    ) -> Result<GuardianResponse, AppError> {
        // Validate request
        request
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        // Check duplicate name
        if let Some(_) = self
            .repository
            .find_by_name(&request.name, ctx.foundation_id)
            .await?
        {
            return Err(AppError::ConflictError(
                "Guardian with this name already exists".to_string(),
            ));
        }

        // Parse start_date and end_date to NaiveDate
        // Build entity with parsed dates
        let active_model = guardians::ActiveModel {
            foundation_id: Set(ctx.foundation_id),
            name: Set(request.name),
            created_at: Set(chrono::Utc::now()),
            updated_at: Set(chrono::Utc::now()),
            ..Default::default()
        };

        // Delegate to repository
        let created = self.repository.create(active_model).await?;

        // Convert to response (Date → String otomatis lewat From trait)
        Ok(GuardianResponse::from(created))
    }

    /// Get guardian by ID
    pub async fn get_by_id(&self, ctx: &ServiceContext, id: i64) -> Result<GuardianResponse, AppError> {
        let guardian = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Guardian not found".to_string()))?;
        ctx.ensure_foundation_access(guardian.foundation_id, "Guardian not found")?;

        Ok(GuardianResponse::from(guardian))
    }

    /// Get all guardians with pagination
    pub async fn get_all(
        &self,
        params: PaginationParams,
        foundation_id: Option<i64>,
    ) -> Result<PaginatedResponse<GuardianResponse>, AppError> {
        // Validate pagination params
        params
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let (items, total) = self.repository.find_all(&params, foundation_id).await?;

        let responses: Vec<GuardianResponse> =
            items.into_iter().map(GuardianResponse::from).collect();

        Ok(PaginatedResponse::new(
            responses,
            total,
            params.page(),
            params.per_page(),
        ))
    }

    /// Update guardian
    pub async fn update(
        &self,
        ctx: &ServiceContext,
        id: i64,
        request: UpdateGuardianRequest,
    ) -> Result<GuardianResponse, AppError> {
        // Validate request
        request
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        // Check if exists
        let existing = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Guardian not found".to_string()))?;
        ctx.ensure_foundation_access(existing.foundation_id, "Guardian not found")?;

        // Business rule: check duplicate name if changing
        if let Some(ref name) = request.name {
            if name != &existing.name {
                if let Some(_) = self
                    .repository
                    .find_by_name(name, existing.foundation_id)
                    .await?
                {
                    return Err(AppError::ConflictError(
                        "Guardian with this name already exists".to_string(),
                    ));
                }
            }
        }
        // Build update model
        let mut active_model = guardians::ActiveModel {
            id: Set(id),
            updated_at: Set(chrono::Utc::now()),
            ..Default::default()
        };

        if let Some(name) = request.name {
            active_model.name = Set(name);
        }

        // Delegate to repository
        let updated = self.repository.update(id, active_model).await?;

        Ok(GuardianResponse::from(updated))
    }

    /// Delete guardian
    pub async fn delete(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        // Check if exists
        let existing = self.repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Guardian not found".to_string()))?;
        ctx.ensure_foundation_access(existing.foundation_id, "Guardian not found")?;

        // Business rule: Add any deletion constraints here
        // e.g., cannot delete if has related guardians
        // You can add repository method to check relations

        self.repository.delete(id).await
    }
}
