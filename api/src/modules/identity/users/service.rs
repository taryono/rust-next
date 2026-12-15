// ============================================================================
// api/src/modules/users/service.rs
// User Service - Business Logic Layer
// ============================================================================
use super::dto_multipart::CreateUserMultipart;
use super::{
    dto::{ChangePasswordRequest, CreateUserRequest, UpdateUserRequest, UserResponse},
    repository::UserRepository,
};
use crate::context::service_context::ServiceContext; // ✅ IMPORT INI
use crate::traits::AuditFields; // ✅ IMPORT INI
use crate::{
    errors::AppError,
    utils::{
        pagination::{PaginatedResponse, PaginationParams},
        password,
    },
};
use chrono::NaiveDate;
use entity::users;
use entity::{
    role_users::{self, Entity as RoleUsers},
    roles::Entity as Roles,
    sea_orm_active_enums::Gender,
    user_profiles::{self}, // ✅ IMPORT INI
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, IntoActiveModel, ModelTrait, QueryFilter, Set,
};
use validator::Validate;

#[derive(Clone)]
pub struct UserService {
    repository: UserRepository,
}

impl UserService {
    /// Create new service instance
    pub fn new(repository: UserRepository) -> Self {
        Self { repository }
    }

    /// User yayasan lain tidak boleh diakses lewat id-nya (404).
    /// Diri sendiri selalu boleh: saat login-as yayasan lain,
    /// /users/me tetap harus membaca record asal system_owner.
    fn ensure_user_access(
        ctx: &ServiceContext,
        user: &users::Model,
        allow_self: bool,
    ) -> Result<(), AppError> {
        if allow_self && user.id == ctx.user_id {
            return Ok(());
        }
        ctx.ensure_foundation_access(user.foundation_id, "User not found")
    }

    /// Create new user with validation
    pub async fn create(
        &self,
        ctx: &ServiceContext,
        request: CreateUserRequest,
    ) -> Result<UserResponse, AppError> {
        // Validasi permission
        if !ctx.is_admin() {
            return Err(AppError::Forbidden(
                "Only admin can create users".to_string(),
            ));
        }
        // Validate request
        request
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        // Check duplicate email
        if let Some(_) = self.repository.find_by_email(&request.email).await? {
            return Err(AppError::conflict("Email already exists".to_string()));
        }

        // Check duplicate name in foundation
        if let Some(user_by_name) = self
            .repository
            .find_by_name(&request.name, ctx.foundation_id)
            .await?
        {
            let same_email = user_by_name.email == request.email;

            if same_email {
                return Err(AppError::conflict(
                    "User with this name already exists in foundation".to_string(),
                ));
            }
        }

        // Hash password
        let hashed_password = password::hash(&request.password).map_err(AppError::InternalServerError)?;

        // Build entity
        let active_model = users::ActiveModel {
            name: Set(request.name),
            email: Set(request.email),
            password: Set(hashed_password),
            is_active: Set(Some(1)),
            is_verified: Set(Some(0)),
            ..Default::default()
        }
        .set_foundation(ctx) // ✅ Auto set foundation_id
        .set_created_by(ctx); // ✅ Auto set created_by + created_at
                              // Delegate to repository
        let created = self.repository.create(active_model).await?;

        Ok(UserResponse::from(created))
    }

    /// Get user by ID
    pub async fn get_by_id(&self, ctx: &ServiceContext, id: i64) -> Result<UserResponse, AppError> {
        let user = self
            .repository
            .find_not_deleted(id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, true)?;

        let mut response = UserResponse::from(user);
        let names = self
            .repository
            .foundation_names(&[response.foundation_id])
            .await?;
        response.yayasan = names.get(&response.foundation_id).cloned();
        Ok(response)
    }

    /// Get all users with pagination and filters
    pub async fn get_all(
        &self,
        ctx: &ServiceContext,
        params: PaginationParams,
    ) -> Result<PaginatedResponse<UserResponse>, AppError> {
        let foundation_id = ctx.foundation_id;
        // Validate pagination params
        params
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let (items, total) = self.repository.find_all(&params, foundation_id).await?;

        let mut responses: Vec<UserResponse> =
            items.into_iter().map(UserResponse::from).collect();
        // Nama yayasan per baris: satu query untuk semua
        // foundation_id di halaman ini, bukan query per user.
        let foundation_ids: Vec<i64> = responses
            .iter()
            .map(|r| r.foundation_id)
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        let names = self.repository.foundation_names(&foundation_ids).await?;
        for response in &mut responses {
            response.yayasan = names.get(&response.foundation_id).cloned();
        }

        Ok(PaginatedResponse::new(
            responses,
            total,
            params.page(),
            params.per_page(),
        ))
    }

    /// Update user information
    pub async fn update(
        &self,
        ctx: &ServiceContext,
        user_id: i64,
        update_data: UpdateUserRequest,
    ) -> Result<UserResponse, AppError> {
        // Validate request
        update_data
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, true)?;

        let mut active_user: users::ActiveModel = user.into_active_model();

        // Update name if provided
        if let Some(name) = update_data.name {
            active_user.name = Set(name);
        }

        // Update email if provided and check uniqueness
        if let Some(email) = update_data.email {
            if let Some(existing_user) = self.repository.find_by_email(&email).await? {
                if existing_user.id != user_id {
                    return Err(AppError::conflict("Email already in use".to_string()));
                }
            }
            active_user.email = Set(email);
        }

        // Update is_active if provided
        if let Some(is_active) = update_data.is_active {
            active_user.is_active = Set(Some(is_active));
        }

        active_user.updated_at = Set(chrono::Utc::now());

        let updated_user = self.repository.update(user_id, active_user).await?;

        Ok(UserResponse::from(updated_user))
    }

    /// Change user password
    pub async fn change_password(
        &self,
        user_id: i64,
        password_data: ChangePasswordRequest,
    ) -> Result<UserResponse, AppError> {
        // Validate request
        password_data
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;

        // Verify old password
        if !password::verify(&password_data.old_password, &user.password).map_err(AppError::InternalServerError)? {
            return Err(AppError::unauthorized("Incorrect old password".to_string()));
        }

        // Validate: new password must be different
        if password_data.old_password == password_data.new_password {
            return Err(AppError::bad_request(
                "New password must be different from old password".to_string(),
            ));
        }

        password::validate_policy(&password_data.new_password)
            .map_err(AppError::BadRequest)?;

        // Hash new password
        let hashed_password = password::hash(&password_data.new_password).map_err(AppError::InternalServerError)?;

        let tv = user.token_version.unwrap_or(0) + 1;
        let mut active_user: users::ActiveModel = user.into_active_model();
        active_user.password = Set(hashed_password);
        // Semua sesi lama dicabut: access token lama ditolak middleware.
        active_user.token_version = Set(Some(tv));
        active_user.updated_at = Set(chrono::Utc::now());
        crate::cache::invalidate_token_version(user_id);

        let updated_user = self.repository.update(user_id, active_user).await?;

        Ok(UserResponse::from(updated_user))
    }

    /// Get active user for a foundation
    pub async fn get_active(&self, foundation_id: i64) -> Result<Option<UserResponse>, AppError> {
        let user = self.repository.find_active(foundation_id).await?;
        Ok(user.map(UserResponse::from))
    }

    /// Soft delete user
    pub async fn soft_delete(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        // Check if exists
        let user = self
            .repository
            .find_not_deleted(id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;

        // Business rule: Add constraints here if needed
        // e.g., cannot delete if user has active sessions

        self.repository.soft_delete(id).await
    }

    /// Permanently delete user
    pub async fn delete(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        // Check if exists
        let user = self
            .repository
            .find_not_deleted(id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;

        // Business rule: Add constraints here if needed

        self.repository.delete(id).await
    }

    /// Restore soft-deleted user
    pub async fn restore(&self, ctx: &ServiceContext, id: i64) -> Result<UserResponse, AppError> {
        // Guard dulu sebelum restore benar-benar dijalankan.
        let user = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;
        let restored_user = self.repository.restore(id).await?;
        Ok(UserResponse::from(restored_user))
    }

    // ========================================================================
    // Role Management Methods
    // ========================================================================

    /// Assign a role to user
    pub async fn assign_role(&self, ctx: &ServiceContext, user_id: i64, role_id: i64) -> Result<(), AppError> {
        // Validate user exists
        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;

        // Validate role exists dan milik yayasan user yang sama,
        // supaya role yayasan lain tidak bisa ditempelkan.
        let role = Roles::find_by_id(role_id)
            .one(self.repository.conn())
            .await?
            .ok_or_else(|| AppError::not_found("Role not found".to_string()))?;
        if user.foundation_id != 0 && role.foundation_id != user.foundation_id {
            return Err(AppError::not_found("Role not found".to_string()));
        }

        // Check if already assigned
        let existing = RoleUsers::find()
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(role_users::Column::RoleId.eq(role_id))
            .one(self.repository.conn())
            .await?;

        if existing.is_some() {
            return Err(AppError::conflict("User already has this role".to_string()));
        }

        // Create assignment
        let role_user = role_users::ActiveModel {
            user_id: Set(user_id),
            role_id: Set(role_id),
            created_at: Set(chrono::Utc::now()),
            ..Default::default()
        };

        role_user.insert(self.repository.conn()).await?;

        Ok(())
    }

    /// Remove a role from user
    pub async fn remove_role(&self, ctx: &ServiceContext, user_id: i64, role_id: i64) -> Result<(), AppError> {
        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;

        let result = RoleUsers::delete_many()
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(role_users::Column::RoleId.eq(role_id))
            .exec(self.repository.conn())
            .await?;

        if result.rows_affected == 0 {
            return Err(AppError::not_found("Role assignment not found".to_string()));
        }

        Ok(())
    }

    /// Sync user roles (replace all roles)
    pub async fn sync_roles(&self, ctx: &ServiceContext, user_id: i64, role_ids: Vec<i64>) -> Result<(), AppError> {
        // Validate user exists
        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, false)?;

        // Validate all roles exist dan milik yayasan user yang sama
        for role_id in &role_ids {
            let role = Roles::find_by_id(*role_id)
                .one(self.repository.conn())
                .await?
                .ok_or_else(|| AppError::not_found(format!("Role {} not found", role_id)))?;
            if user.foundation_id != 0 && role.foundation_id != user.foundation_id {
                return Err(AppError::not_found(format!("Role {} not found", role_id)));
            }
        }

        // Delete all existing assignments
        RoleUsers::delete_many()
            .filter(role_users::Column::UserId.eq(user_id))
            .exec(self.repository.conn())
            .await?;

        // Insert new assignments
        if !role_ids.is_empty() {
            let assignments: Vec<role_users::ActiveModel> = role_ids
                .into_iter()
                .map(|role_id| role_users::ActiveModel {
                    user_id: Set(user_id),
                    role_id: Set(role_id),
                    created_at: Set(chrono::Utc::now()),
                    ..Default::default()
                })
                .collect();

            RoleUsers::insert_many(assignments)
                .exec(self.repository.conn())
                .await?;
        }

        Ok(())
    }

    /// Get user with all assigned roles
    pub async fn get_with_roles(&self, ctx: &ServiceContext, user_id: i64) -> Result<UserResponse, AppError> {
        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;
        Self::ensure_user_access(ctx, &user, true)?;

        // Load roles via many-to-many relation harus import ModelTrait agar find_related dapat berjalan
        let roles = user.find_related(Roles).all(self.repository.conn()).await?;

        Ok(UserResponse::from_user_with_roles(&user, &roles))
    }
    // src/modules/users/service.rs
    pub async fn create_from_multipart(
        &self,
        ctx: &ServiceContext,
        data: CreateUserMultipart,
    ) -> Result<UserResponse, AppError> {
        // Validate email uniqueness

        // ✅ FIX DISINI
        if let Some(_) = self.repository.find_by_email(&data.email).await? {
            return Err(AppError::ConflictError(format!(
                "Email {} already exists",
                data.email
            )));
        }

        // Hash password
        let hashed_password = password::hash(&data.password).map_err(AppError::InternalServerError)?;
        // Create user entity
        let user_model = users::ActiveModel {
            name: Set(data.name),
            username: Set(Some(data.email.clone())),
            email: Set(data.email),
            password: Set(hashed_password),
            foundation_id: Set(data.foundation_id),
            // Path hasil FileStorage (SFTP atau fallback lokal)
            avatar: Set(data.image_path.clone()),
            ..Default::default()
        };

        // Save to database
        let user = self.repository.create(user_model).await?;

        {
            // Handle roles if provided
            if let Some(roles) = data.roles {
                for role_name in roles {
                    let role_id: i64 = role_name.parse().map_err(|_| {
                        AppError::BadRequest(format!("Invalid role id: {}", role_name))
                    })?;

                    self.assign_role(ctx, user.id, role_id).await?;
                }
            }
        }

        let user_profile = user_profiles::ActiveModel {
            foundation_id: Set(user.foundation_id),
            user_id: Set(user.id),
            phone: Set(data.phone),
            dob: Set(data
                .dob
                .clone()
                .and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok())),
            pob: Set(data.pob),
            bio: Set(data.bio),
            gender: Set(Self::parse_gender(data.gender)),
            address: Set(data.address),
            city: Set(data.city),
            province: Set(data.province),
            country: Set(data.country),
            postal_code: Set(data.postal_code),
            latitude: Set(data.latitude),
            longitude: Set(data.longitude),
            timezone: Set(data.timezone),
            avatar: Set(data.image_path.clone()),
            ..Default::default()
        };
        user_profile.insert(self.repository.conn()).await?;

        Ok(UserResponse::from(user))
    }


    /// Update user dari form multipart (termasuk avatar).
    /// foundation_id user tidak berubah; user yayasan lain tidak
    /// bisa diubah kecuali mode semua yayasan / lintas yayasan.
    pub async fn update_from_multipart(
        &self,
        ctx: &ServiceContext,
        user_id: i64,
        data: CreateUserMultipart,
    ) -> Result<UserResponse, AppError> {
        let user = self
            .repository
            .find_not_deleted(user_id)
            .await?
            .ok_or_else(|| AppError::not_found("User not found".to_string()))?;

        if ctx.foundation_id != 0 && user.foundation_id != ctx.foundation_id {
            return Err(AppError::not_found("User not found".to_string()));
        }

        if !data.email.is_empty() && data.email != user.email {
            if let Some(existing) = self.repository.find_by_email(&data.email).await? {
                if existing.id != user_id {
                    return Err(AppError::ConflictError(format!(
                        "Email {} already exists",
                        data.email
                    )));
                }
            }
        }

        let mut active_user: users::ActiveModel = user.clone().into_active_model();
        if !data.name.is_empty() {
            active_user.name = Set(data.name.clone());
        }
        if !data.email.is_empty() {
            active_user.email = Set(data.email.clone());
            active_user.username = Set(Some(data.email.clone()));
        }
        if data.password.len() >= 6 {
            active_user.password = Set(password::hash(&data.password).map_err(AppError::InternalServerError)?);
        }
        if let Ok(status) = data.status.parse::<i8>() {
            active_user.is_active = Set(Some(status));
        }
        if let Some(image_path) = &data.image_path {
            active_user.avatar = Set(Some(image_path.clone()));
        }
        active_user.updated_at = Set(chrono::Utc::now());
        let updated_user = self.repository.update(user_id, active_user).await?;

        // Profil: update bila ada, buat bila belum ada.
        let existing_profile = user_profiles::Entity::find()
            .filter(user_profiles::Column::UserId.eq(user_id))
            .one(self.repository.conn())
            .await?;
        let mut profile = match existing_profile {
            Some(model) => model.into_active_model(),
            None => user_profiles::ActiveModel {
                foundation_id: Set(user.foundation_id),
                user_id: Set(user_id),
                ..Default::default()
            },
        };
        if data.phone.is_some() { profile.phone = Set(data.phone.clone()); }
        if data.dob.is_some() {
            profile.dob = Set(data
                .dob
                .clone()
                .and_then(|v| NaiveDate::parse_from_str(&v, "%Y-%m-%d").ok()));
        }
        if data.pob.is_some() { profile.pob = Set(data.pob.clone()); }
        if data.bio.is_some() { profile.bio = Set(data.bio.clone()); }
        if data.gender.is_some() { profile.gender = Set(Self::parse_gender(data.gender.clone())); }
        if data.address.is_some() { profile.address = Set(data.address.clone()); }
        if data.city.is_some() { profile.city = Set(data.city.clone()); }
        if data.province.is_some() { profile.province = Set(data.province.clone()); }
        if data.country.is_some() { profile.country = Set(data.country.clone()); }
        if data.postal_code.is_some() { profile.postal_code = Set(data.postal_code.clone()); }
        if data.latitude.is_some() { profile.latitude = Set(data.latitude.clone()); }
        if data.longitude.is_some() { profile.longitude = Set(data.longitude.clone()); }
        if data.timezone.is_some() { profile.timezone = Set(data.timezone.clone()); }
        if let Some(image_path) = &data.image_path {
            profile.avatar = Set(Some(image_path.clone()));
        }
        if profile.id.is_not_set() {
            profile.insert(self.repository.conn()).await?;
        } else {
            profile.update(self.repository.conn()).await?;
        }

        if let Some(roles) = &data.roles {
            let role_ids: Result<Vec<i64>, AppError> = roles
                .iter()
                .map(|r| {
                    r.parse::<i64>()
                        .map_err(|_| AppError::BadRequest(format!("Invalid role id: {r}")))
                })
                .collect();
            self.sync_roles(ctx, user_id, role_ids?).await?;
        }

        Ok(UserResponse::from(updated_user))
    }

    fn parse_gender(value: Option<String>) -> Option<Gender> {
        match value.as_deref() {
            Some("m") => Some(Gender::M),
            Some("f") => Some(Gender::F),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // TODO: Add unit tests
    // - test_create_user_success
    // - test_create_user_duplicate_email
    // - test_change_password_success
    // - test_change_password_wrong_old_password
    // - test_assign_role_success
    // - test_sync_roles_success
}
