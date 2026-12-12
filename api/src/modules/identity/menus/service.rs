// ============================================================================
// api/src/modules/menus/service.rs
// ============================================================================
use super::dto::{
    CreateMenuRequest, FlatMenu, MenuDetailResponse, MenuResponse, MenuTree, UpdateMenuRequest,
};
use super::repository::MenuRepository;
use crate::context::service_context::ServiceContext;
use crate::errors::AppError;
use crate::traits::AuditFields;
use crate::utils::pagination::{PaginatedResponse, PaginationParams};
use entity::menu_permissions;
use entity::menu_roles;
use entity::{menus, permissions, role_users};
use sea_orm::{ColumnTrait, EntityTrait, IntoActiveModel, QueryFilter, QueryOrder, Set};
use std::collections::HashSet;
use validator::Validate;

#[derive(Clone)]
pub struct MenuService {
    repository: MenuRepository,
}

impl MenuService {
    pub fn new(repository: MenuRepository) -> Self {
        Self { repository }
    }

    pub async fn create(
        &self,
        ctx: &ServiceContext,
        request: CreateMenuRequest,
    ) -> Result<MenuResponse, AppError> {
        request
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        if self
            .repository
            .find_by_name(&request.label, ctx.foundation_id)
            .await?
            .is_some()
        {
            return Err(AppError::conflict(
                "Menu with this label already exists".to_string(),
            ));
        }

        let role_ids = dedup(request.role_ids.clone().unwrap_or_default());
        let permission_ids = dedup(request.permission_ids.clone().unwrap_or_default());
        self.validate_access_ids(&role_ids, &permission_ids).await?;

        let active_model = menus::ActiveModel {
            key: Set(request.key),
            label: Set(request.label),
            href: Set(empty_to_none(request.href)),
            icon: Set(empty_to_none(request.icon)),
            parent_id: Set(request.parent_id), // ✅ tambah
            sort_order: Set(request.sort_order.unwrap_or(0)), // ✅ tambah
            menu_context: Set(empty_to_none(request.menu_context)),
            is_active: Set(request.is_active.unwrap_or(true) as i8),
            ..Default::default()
        }
        .set_foundation(ctx)
        .set_created_by(ctx)
        .set_updated_at(ctx);

        let created = self.repository.create(active_model).await?;
        self.repository
            .replace_access(created.id, &role_ids, &permission_ids)
            .await?;
        crate::cache::invalidate_menu_cache();
        Ok(MenuResponse::from(created))
    }

    pub async fn get_by_id(&self, ctx: &ServiceContext, id: i64) -> Result<MenuDetailResponse, AppError> {
        let menu = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Menu not found".to_string()))?;
        ctx.ensure_foundation_access(menu.foundation_id, "Menu not found")?;
        let (role_ids, permission_ids) = self.repository.find_access(id).await?;
        Ok(MenuDetailResponse {
            menu: MenuResponse::from(menu),
            role_ids,
            permission_ids,
        })
    }

    pub async fn get_all(
        &self,
        ctx: &ServiceContext,
        params: PaginationParams,
    ) -> Result<PaginatedResponse<MenuResponse>, AppError> {
        params
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let (items, total) = self.repository.find_all(&params, ctx.foundation_id).await?;

        let responses = items.into_iter().map(MenuResponse::from).collect();

        Ok(PaginatedResponse::new(
            responses,
            total,
            params.page(),
            params.per_page(),
        ))
    }

    pub async fn update(
        &self,
        ctx: &ServiceContext,
        id: i64,
        request: UpdateMenuRequest,
    ) -> Result<MenuResponse, AppError> {
        request
            .validate()
            .map_err(|e| AppError::validation(e.to_string()))?;

        let existing = self
            .repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Menu not found".to_string()))?;
        ctx.ensure_foundation_access(existing.foundation_id, "Menu not found")?;

        // Cek duplikat label jika label berubah
        if let Some(ref label) = request.label {
            if *label != existing.label {
                if self
                    .repository
                    .find_by_name(label, existing.foundation_id)
                    .await?
                    .is_some()
                {
                    return Err(AppError::conflict(
                        "Menu with this label already exists".to_string(),
                    ));
                }
            }
        }

        // ✅ Semua field diupdate, bukan hanya label
        let mut active_model = existing.into_active_model();

        if let Some(key) = request.key {
            active_model.key = Set(key);
        }
        if let Some(label) = request.label {
            active_model.label = Set(label);
        }
        if request.href.is_some() {
            active_model.href = Set(empty_to_none(request.href));
        }
        if request.icon.is_some() {
            active_model.icon = Set(empty_to_none(request.icon));
        }
        if let Some(parent_id) = request.parent_id {
            if parent_id == Some(id) {
                return Err(AppError::BadRequest(
                    "Menu tidak boleh menjadi induk dirinya sendiri".to_string(),
                ));
            }
            active_model.parent_id = Set(parent_id);
        }
        if let Some(sort_order) = request.sort_order {
            active_model.sort_order = Set(sort_order);
        }
        if request.menu_context.is_some() {
            active_model.menu_context = Set(empty_to_none(request.menu_context));
        }
        if let Some(is_active) = request.is_active {
            active_model.is_active = Set(is_active as i8);
        }

        active_model.updated_at = Set(chrono::Utc::now());

        let updated = self.repository.update(id, active_model).await?;

        // Pembatasan tampil: ganti sisi yang dikirim, pertahankan sisi lain.
        if request.role_ids.is_some() || request.permission_ids.is_some() {
            let (current_roles, current_permissions) =
                self.repository.find_access(id).await?;
            let role_ids = dedup(request.role_ids.unwrap_or(current_roles));
            let permission_ids = dedup(request.permission_ids.unwrap_or(current_permissions));
            self.validate_access_ids(&role_ids, &permission_ids).await?;
            self.repository
                .replace_access(id, &role_ids, &permission_ids)
                .await?;
        }

        crate::cache::invalidate_menu_cache();
        Ok(MenuResponse::from(updated))
    }

    pub async fn delete(&self, ctx: &ServiceContext, id: i64) -> Result<(), AppError> {
        let existing = self.repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::not_found("Menu not found".to_string()))?;
        ctx.ensure_foundation_access(existing.foundation_id, "Menu not found")?;

        if self.repository.count_children(id).await? > 0 {
            return Err(AppError::BadRequest(
                "Menu masih punya submenu; hapus atau pindahkan submenunya dulu".to_string(),
            ));
        }

        self.repository.delete(id).await
    }

    async fn validate_access_ids(
        &self,
        role_ids: &[i64],
        permission_ids: &[i64],
    ) -> Result<(), AppError> {
        if self.repository.count_existing_roles(role_ids).await? != role_ids.len() as u64 {
            return Err(AppError::BadRequest(
                "Ada role_id yang tidak ditemukan".to_string(),
            ));
        }
        if self.repository.count_existing_permissions(permission_ids).await?
            != permission_ids.len() as u64
        {
            return Err(AppError::BadRequest(
                "Ada permission_id yang tidak ditemukan".to_string(),
            ));
        }
        crate::cache::invalidate_menu_cache();
        Ok(())
    }

    // ============================================================
    // Menu tree untuk user — return AppError bukan Box<dyn Error>
    // ============================================================
    pub async fn get_menus_for_user(
        &self,
        user_id: i64,
        foundation_id: i64,
        permission_codes: &[String],
        context: Option<&str>,
        as_role_id: Option<i64>,
        bypass_filter: bool,
    ) -> Result<Vec<Box<MenuTree>>, AppError> {
        // Saat login-as role, pembatasan menu berbasis role harus
        // memakai role yang sedang dipakai, bukan role asli user.
        let user_role_ids = match as_role_id {
            Some(role_id) => vec![role_id],
            None => self.get_user_role_ids(user_id).await?,
        };
        // Izin TIDAK diturunkan ulang di sini: kode izin yang dipakai
        // adalah hasil resolve_user_permissions saat login (klaim JWT),
        // sehingga menu yang tampil selalu konsisten dengan token.
        // (Sebelumnya service ini menurunkan izin sendiri dari
        // role_permissions tanpa scope yayasan dan tanpa izin langsung,
        // sehingga menu bisa berbeda dari klaim JWT.)
        let mut flat_menus = self
            .get_filtered_flat_menus(&user_role_ids, permission_codes, foundation_id, context, bypass_filter)
            .await?;

        // Struktur menu yayasan utama (1) menjadi template untuk
        // yayasan lain: menu yayasan ini digabung dengan template,
        // menu sendiri menang bila key sama. Keduanya tetap terfilter
        // role/permission sesi ini, jadi menu yang tampil mengikuti
        // yayasan + role terpilih.
        if foundation_id != 1 {
            let template = self
                .get_filtered_flat_menus(&user_role_ids, permission_codes, 1, context, bypass_filter)
                .await?;
            let own_keys: std::collections::HashSet<String> =
                flat_menus.iter().map(|m| m.key.clone()).collect();
            for menu in template {
                if !own_keys.contains(menu.key.as_str()) {
                    flat_menus.push(menu);
                }
            }
        }

        Ok(Self::build_menu_tree(&flat_menus, None))
    }

    async fn get_user_role_ids(&self, user_id: i64) -> Result<Vec<i64>, AppError> {
        let role_ids = role_users::Entity::find()
            .filter(role_users::Column::UserId.eq(user_id))
            .filter(role_users::Column::DeletedAt.is_null())
            .all(self.repository.conn())
            .await
            .map_err(|e| AppError::DatabaseError(e.to_string()))?
            .into_iter()
            .map(|row| row.role_id)
            .collect();

        Ok(role_ids)
    }

    async fn get_filtered_flat_menus(
        &self,
        user_role_ids: &[i64],
        permission_codes: &[String],
        foundation_id: i64,
        context: Option<&str>,
        bypass_filter: bool,
    ) -> Result<Vec<FlatMenu>, AppError> {
        // Load menu_roles entries (cache in-memory, lihat cache.rs)
        let conn = self.repository.conn().clone();
        let all_menu_role_entries = crate::cache::menu_roles(|| async move {
            menu_roles::Entity::find()
                .all(&conn)
                .await
                .map(|rows| {
                    std::sync::Arc::new(
                        rows.into_iter()
                            .map(|row| (row.menu_id, row.role_id))
                            .collect::<Vec<(i64, i64)>>(),
                    )
                })
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(AppError::DatabaseError)?;

        let menus_with_roles: HashSet<i64> = all_menu_role_entries
            .iter()
            .map(|(menu_id, _)| *menu_id)
            .collect();

        let menus_role_matched: HashSet<i64> = all_menu_role_entries
            .iter()
            .filter(|(_, role_id)| user_role_ids.contains(role_id))
            .map(|(menu_id, _)| *menu_id)
            .collect();

        // Load menu_permissions entries (cache in-memory)
        let conn = self.repository.conn().clone();
        let all_menu_perm_entries = crate::cache::menu_permissions(|| async move {
            menu_permissions::Entity::find()
                .all(&conn)
                .await
                .map(|rows| {
                    std::sync::Arc::new(
                        rows.into_iter()
                            .map(|row| (row.menu_id, row.permission_id))
                            .collect::<Vec<(i64, i64)>>(),
                    )
                })
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(AppError::DatabaseError)?;

        let menus_with_permissions: HashSet<i64> = all_menu_perm_entries
            .iter()
            .map(|(menu_id, _)| *menu_id)
            .collect();

        // Petakan permission_id -> code untuk izin milik yayasan user,
        // lalu cocokkan dengan kode izin dari klaim JWT.
        // Katalog permission global (code unik), tanpa filter yayasan.
        let conn = self.repository.conn().clone();
        let perm_code_by_id = crate::cache::permission_catalog(|| async move {
            permissions::Entity::find()
                .filter(permissions::Column::DeletedAt.is_null())
                .all(&conn)
                .await
                .map(|rows| {
                    std::sync::Arc::new(
                        rows.into_iter()
                            .map(|row| (row.id, row.code))
                            .collect::<std::collections::HashMap<i64, String>>(),
                    )
                })
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(AppError::DatabaseError)?;

        let menus_perm_matched: HashSet<i64> = all_menu_perm_entries
            .iter()
            .filter(|(_, perm_id)| {
                perm_code_by_id
                    .get(perm_id)
                    .is_some_and(|code| permission_codes.iter().any(|c| c == code))
            })
            .map(|(menu_id, _)| *menu_id)
            .collect();

        // Query semua menu aktif yayasan ini (cache in-memory)
        let conn = self.repository.conn().clone();
        let all_menus = crate::cache::menus_of_foundation(foundation_id, || async move {
            menus::Entity::find()
                .filter(menus::Column::FoundationId.eq(foundation_id))
                .filter(menus::Column::IsActive.eq(true))
                .filter(menus::Column::DeletedAt.is_null())
                .order_by_asc(menus::Column::ParentId)
                .order_by_asc(menus::Column::SortOrder)
                .all(&conn)
                .await
                .map(std::sync::Arc::new)
                .map_err(|e| e.to_string())
        })
        .await
        .map_err(AppError::DatabaseError)?;

        let filtered = all_menus
            .iter()
            .cloned()
            .filter(|menu| {
                let role_ok =
                    !menus_with_roles.contains(&menu.id) || menus_role_matched.contains(&menu.id);
                let perm_ok = !menus_with_permissions.contains(&menu.id)
                    || menus_perm_matched.contains(&menu.id);
                // Menu tanpa context / context "global" tampil di semua
                // portal; selain itu hanya di portal yang cocok.
                let context_ok = match (context, menu.menu_context.as_deref()) {
                    (None, _) => true,
                    (Some(_), None) => true,
                    (Some(_), Some("global")) => true,
                    (Some(ctx), Some(menu_ctx)) => ctx == menu_ctx,
                };
                (bypass_filter || (role_ok && perm_ok)) && context_ok
            })
            .map(FlatMenu::from) // ✅ pakai From trait yang sudah diimplementasi
            .collect();

        Ok(filtered)
    }

    fn build_menu_tree(flat_menus: &[FlatMenu], parent_id: Option<i64>) -> Vec<Box<MenuTree>> {
        flat_menus
            .iter()
            .filter(|menu| menu.parent_id == parent_id)
            .filter_map(|menu| {
                let children = Self::build_menu_tree(flat_menus, Some(menu.id));

                // Buang group kosong (tidak clickable dan tidak ada children)
                if menu.href.is_none() && children.is_empty() {
                    return None;
                }

                Some(Box::new(MenuTree {
                    id: menu.id, // ✅ tambah id
                    key: menu.key.clone(),
                    label: menu.label.clone(),
                    href: menu.href.clone(),
                    icon: menu.icon.clone(),
                    sort_order: menu.sort_order, // ✅ tambah sort_order
                    menu_context: menu.menu_context.clone(),
                    children,
                }))
            })
            .collect()
    }
}

fn dedup(mut ids: Vec<i64>) -> Vec<i64> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn empty_to_none(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}
