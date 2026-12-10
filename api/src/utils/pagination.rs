// api/src/utils/pagination.rs
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema}; // ← Tambah IntoParams di sini
                                    // untuk menghindari error error[E0277]: the trait bound `PaginationParams: IntoParams` is not satisfied
                                    //   --> src/modules/academic_years/handler.rs:64:23
                                    //    |
                                    // 64 |     query: web::Query<PaginationParams>,
                                    //    |                       ^^^^^^^^^^^^^^^^ the trait `IntoParams` is not implemented for `PaginationParams`

use validator::Validate;

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub pagination: PaginationMeta,
}

#[derive(Debug, Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct PaginationMeta {
    pub total: u64,
    pub page: u64,
    pub per_page: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_prev: bool,
}

#[derive(Debug, Deserialize, Validate, ToSchema, Clone, IntoParams)]
pub struct PaginationParams {
    #[validate(range(min = 1))]
    pub page: Option<u64>,

    #[validate(range(min = 1, max = 100))]
    pub per_page: Option<u64>,

    pub search: Option<String>,
    pub sort_by: Option<String>,
    pub sort_order: Option<String>, // "asc" or "desc"
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(10),
            search: None,
            sort_by: None,
            sort_order: Some("desc".to_string()),
        }
    }
}

impl PaginationParams {
    pub fn page(&self) -> u64 {
        self.page.unwrap_or(1)
    }

    pub fn per_page(&self) -> u64 {
        self.per_page.unwrap_or(10).clamp(1, 100)
    }

    /// Jumlah baris yang dilewati sebelum halaman ini dimulai.
    /// Dipakai bersama QuerySelect::limit()/.offset() untuk pagination
    /// manual, contohnya di modules/identity/users/repository.rs (find_all).
    pub fn offset(&self) -> u64 {
        self.page().saturating_sub(1) * self.per_page()
    }
}

impl PaginationMeta {
    pub fn new(total: u64, page: u64, per_page: u64) -> Self {
        let total_pages = ((total as f64) / (per_page as f64)).ceil() as u64;
        Self {
            total,
            page,
            per_page,
            total_pages,
            has_next: page < total_pages,
            has_prev: page > 1,
        }
    }
}

impl<T> PaginatedResponse<T> {
    pub fn new(data: Vec<T>, total: u64, page: u64, per_page: u64) -> Self {
        Self {
            data,
            pagination: PaginationMeta::new(total, page, per_page),
        }
    }
}
