// api/src/middleware/permission.rs
//
// Penegakan permission per endpoint berdasarkan klaim JWT.
// Sebelumnya permission hanya dipakai memfilter menu, sehingga role
// tanpa akses tetap bisa memanggil API (mis. daftar users) dan
// membuka halamannya. Middleware ini menolak request bila token
// tidak membawa permission <resource>.<action> yang dibutuhkan:
//   GET = view, POST = create, PUT/PATCH = update, DELETE = delete.
//
// Pengecualian:
// - system_owner / user yayasan 1 yang TIDAK sedang login-as role
//   (can_cross_foundation && as_role kosong) = akses penuh.
//   Saat login-as role, akses dibatasi persis role tersebut.
// - GET /api/menus/my-menus (sidebar) selalu boleh untuk user login.
// - GET /api/foundations & GET /api/roles untuk yang boleh lintas
//   yayasan (kebutuhan dropdown yayasan/login-as di frontend).
// - Endpoint di luar peta resource (auth) tidak dibatasi di sini.
// - Uploads/files ikut peta resource "uploads": GET status/unduh =
//   uploads.view, POST init/complete/sync-local = uploads.create,
//   PUT chunk = uploads.update, DELETE cancel = uploads.delete.
//   Sebelumnya endpoint ini bebas untuk user login mana pun, termasuk
//   sync-local yang memindah+menghapus file lokal dan unduh file
//   hanya bermodal tahu path.
use crate::utils::jwt::Claims;
use actix_web::{
    body::EitherBody,
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    http::{Method, StatusCode},
    Error, HttpMessage, HttpResponse,
};
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};

/// Prefix path -> resource permission.
const RESOURCE_MAP: &[(&str, &str)] = &[
    ("/api/users", "users"),
    ("/api/roles", "roles"),
    ("/api/permissions", "permissions"),
    ("/api/menus", "menus"),
    ("/api/foundations", "foundations"),
    ("/api/foundation_types", "foundation_types"),
    ("/api/foundation-regulations", "foundation_regulations"),
    ("/api/units", "units"),
    ("/api/unit-types", "unit_types"),
    ("/api/teachers", "teachers"),
    ("/api/employees", "employees"),
    ("/api/positions", "positions"),
    ("/api/departments", "departments"),
    ("/api/settings", "settings"),
    ("/api/academic_years", "academic_years"),
    ("/api/class_levels", "class_levels"),
    ("/api/classes", "classes"),
    ("/api/subjects", "subjects"),
    ("/api/semesters", "semesters"),
    ("/api/rooms", "rooms"),
    ("/api/attendances", "attendances"),
    ("/api/regulations", "regulations"),
    ("/api/students", "students"),
    ("/api/guardians", "guardians"),
    ("/api/user_profiles", "user_profiles"),
    ("/api/applicants", "applicants"),
    ("/api/registrations", "registrations"),
    ("/api/payments", "payments"),
    ("/api/invoices", "invoices"),
    ("/api/books", "books"),
    ("/api/book_categories", "book_categories"),
    ("/api/book_copies", "book_copies"),
    ("/api/borrowings", "borrowings"),
    ("/api/authors", "authors"),
    ("/api/publishers", "publishers"),
    ("/api/schools", "schools"),
    ("/api/universities", "universities"),
    ("/api/boarding_schools", "boarding_schools"),
    ("/api/courses", "courses"),
    ("/api/sports", "sports"),
    ("/api/notifications", "notifications"),
    ("/api/reports", "reports"),
    ("/api/calendar", "calendar"),
    ("/api/uploads", "uploads"),
    ("/api/files", "uploads"),
];

fn required_permission(path: &str, method: &Method) -> Option<String> {
    if path == "/api/menus/my-menus" {
        return None;
    }
    let resource = RESOURCE_MAP
        .iter()
        .find(|(prefix, _)| path == *prefix || path.starts_with(&format!("{prefix}/")))?
        .1;
    let action = match *method {
        Method::GET => "view",
        Method::POST => "create",
        Method::PUT | Method::PATCH => "update",
        Method::DELETE => "delete",
        _ => return None,
    };
    Some(format!("{resource}.{action}"))
}

pub struct PermissionMiddleware;

impl<S, B> Transform<S, ServiceRequest> for PermissionMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = PermissionMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(PermissionMiddlewareService { service }))
    }
}

pub struct PermissionMiddlewareService<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for PermissionMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let claims = req.extensions().get::<Claims>().cloned();
        if let Some(claims) = claims {
            let path = req.path().to_string();
            let method = req.method().clone();

            // Super admin selalu akses penuh tanpa cek permission,
            // termasuk login-as memakai role super admin. Owner
            // yayasan 1 tanpa login-as role juga akses penuh;
            // login-as role biasa dibatasi role tersebut.
            let owner_full_access = claims.is_super_admin()
                || (claims.can_cross_foundation && claims.as_role_id.is_none());
            let owner_tooling = claims.can_cross_foundation
                && method == Method::GET
                && (path == "/api/foundations" || path == "/api/roles");

            if !owner_full_access && !owner_tooling {
                if let Some(required) = required_permission(&path, &method) {
                    if !claims.has_permission(&required) {
                        let response = HttpResponse::build(StatusCode::FORBIDDEN).json(
                            serde_json::json!({
                                "success": false,
                                "error": format!(
                                    "Forbidden: role Anda tidak memiliki permission {required}"
                                ),
                            }),
                        );
                        return Box::pin(async move {
                            Ok(req.into_response(response).map_into_right_body())
                        });
                    }
                }
            }
        }
        let fut = self.service.call(req);
        Box::pin(async move { fut.await.map(|res| res.map_into_left_body()) })
    }
}

#[cfg(test)]
mod tests {
    use super::required_permission;
    use actix_web::http::Method;

    #[test]
    fn uploads_and_files_require_uploads_permission() {
        assert_eq!(
            required_permission("/api/uploads/status", &Method::GET).as_deref(),
            Some("uploads.view")
        );
        assert_eq!(
            required_permission("/api/files/uploads/users/foto.jpg", &Method::GET).as_deref(),
            Some("uploads.view")
        );
        assert_eq!(
            required_permission("/api/uploads/init", &Method::POST).as_deref(),
            Some("uploads.create")
        );
        assert_eq!(
            required_permission("/api/uploads/sync-local", &Method::POST).as_deref(),
            Some("uploads.create")
        );
        assert_eq!(
            required_permission("/api/uploads/abc/chunk/0", &Method::PUT).as_deref(),
            Some("uploads.update")
        );
        assert_eq!(
            required_permission("/api/uploads/abc", &Method::DELETE).as_deref(),
            Some("uploads.delete")
        );
    }

    #[test]
    fn my_menus_stays_open_and_auth_unmapped() {
        assert_eq!(required_permission("/api/menus/my-menus", &Method::GET), None);
        assert_eq!(required_permission("/api/auth/login", &Method::POST), None);
    }
}
