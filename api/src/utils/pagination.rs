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

    /// Filter per kolom dari frontend: f_<nama_kolom>=nilai
    /// contoh: f_name=andi&f_class_id=3&f_enrollment_date=2026-07-01
    #[serde(flatten)]
    #[param(ignore)]
    pub filters: std::collections::HashMap<String, String>,
}

impl Default for PaginationParams {
    fn default() -> Self {
        Self {
            page: Some(1),
            per_page: Some(10),
            search: None,
            sort_by: None,
            sort_order: Some("desc".to_string()),
            filters: std::collections::HashMap::new(),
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
    /// Filter per kolom yang valid: hanya kunci berawalan f_ dan
    /// bernilai tidak kosong. Kunci dikembalikan tanpa awalan f_.
    pub fn column_filters(&self) -> Vec<(String, String)> {
        self.filters
            .iter()
            .filter_map(|(k, v)| {
                let column = k.strip_prefix("f_")?;
                let value = v.trim();
                if value.is_empty() {
                    None
                } else {
                    Some((column.to_string(), value.to_string()))
                }
            })
            .collect()
    }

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
