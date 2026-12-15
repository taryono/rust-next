// api/src/cache.rs
//
// Cache in-memory (moka) untuk data yang dibaca sangat sering tapi
// jarang berubah: menu sidebar (tabel menus + pivot menu_roles /
// menu_permissions) dan katalog permission (id -> code).
//
// Keamanan: ini data izin, jadi cache tidak boleh basi lama.
// - TTL pendek, default 60 detik (env CACHE_TTL_SECS, 0 = mati).
// - Invalidasi eksplisit setiap menu / role-permission / permission
//   diubah lewat API (lihat invalidate_menu_cache di service terkait),
//   sehingga perubahan admin langsung berlaku tanpa menunggu TTL.
// Cache per proses: bila API dijalankan lebih dari satu instance,
// tiap instance punya cache sendiri dan invalidasi hanya berlaku
// di instance yang menerima request ubah; TTL membatasi sisanya.
use entity::menus;
use moka::future::Cache;
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

fn ttl() -> Option<Duration> {
    let secs: u64 = std::env::var("CACHE_TTL_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(60);
    if secs == 0 {
        None
    } else {
        Some(Duration::from_secs(secs))
    }
}

fn build<K, V>() -> Cache<K, V>
where
    K: std::hash::Hash + Eq + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
{
    let mut builder = Cache::builder().max_capacity(1_000);
    if let Some(ttl) = ttl() {
        builder = builder.time_to_live(ttl);
    }
    builder.build()
}

type PairList = Arc<Vec<(i64, i64)>>;

fn menu_roles_cache() -> &'static Cache<(), PairList> {
    static CACHE: OnceLock<Cache<(), PairList>> = OnceLock::new();
    CACHE.get_or_init(build)
}

fn menu_permissions_cache() -> &'static Cache<(), PairList> {
    static CACHE: OnceLock<Cache<(), PairList>> = OnceLock::new();
    CACHE.get_or_init(build)
}

fn permission_catalog_cache() -> &'static Cache<(), Arc<HashMap<i64, String>>> {
    static CACHE: OnceLock<Cache<(), Arc<HashMap<i64, String>>>> = OnceLock::new();
    CACHE.get_or_init(build)
}

fn menus_cache() -> &'static Cache<i64, Arc<Vec<menus::Model>>> {
    static CACHE: OnceLock<Cache<i64, Arc<Vec<menus::Model>>>> = OnceLock::new();
    CACHE.get_or_init(build)
}

/// Hapus semua cache menu + katalog permission. Dipanggil setiap
/// ada perubahan menu, role-permission, atau permission lewat API.
pub fn invalidate_menu_cache() {
    // moka future: invalidate_all() mengembalikan future yang wajib
    // di-await; membuangnya berarti cache tidak pernah terhapus.
    if let Ok(handle) = tokio::runtime::Handle::try_current() {
        handle.spawn(async {
            menu_roles_cache().invalidate_all();
            menu_permissions_cache().invalidate_all();
            permission_catalog_cache().invalidate_all();
            menus_cache().invalidate_all();
        });
    }
}

// Loader mengembalikan Result<_, String> agar error bisa
// dibagikan moka ke penunggu lain (String: Clone); pemanggil
// memetakannya kembali ke AppError.
async fn cached<K, V, F, Fut>(cache: &Cache<K, V>, key: K, load: F) -> Result<V, String>
where
    K: std::hash::Hash + Eq + Clone + Send + Sync + 'static,
    V: Clone + Send + Sync + 'static,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<V, String>>,
{
    if ttl().is_none() {
        return load().await;
    }
    cache
        .try_get_with(key, load())
        .await
        .map_err(|e| (*e).clone())
}

pub async fn menu_roles<F, Fut>(load: F) -> Result<PairList, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<PairList, String>>,
{
    cached(menu_roles_cache(), (), load).await
}

pub async fn menu_permissions<F, Fut>(load: F) -> Result<PairList, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<PairList, String>>,
{
    cached(menu_permissions_cache(), (), load).await
}

pub async fn permission_catalog<F, Fut>(load: F) -> Result<Arc<HashMap<i64, String>>, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Arc<HashMap<i64, String>>, String>>,
{
    cached(permission_catalog_cache(), (), load).await
}

pub async fn menus_of_foundation<F, Fut>(
    foundation_id: i64,
    load: F,
) -> Result<Arc<Vec<menus::Model>>, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<Arc<Vec<menus::Model>>, String>>,
{
    cached(menus_cache(), foundation_id, load).await
}

// Cache token_version memakai map manual (bukan moka) agar
// invalidasi sinkron: pencabutan sesi harus berlaku seketika,
// bukan menunggu future invalidasi moka dijalankan.
fn token_version_map(
) -> &'static std::sync::RwLock<HashMap<i64, (i64, std::time::Instant)>> {
    static MAP: OnceLock<
        std::sync::RwLock<HashMap<i64, (i64, std::time::Instant)>>,
    > = OnceLock::new();
    MAP.get_or_init(|| std::sync::RwLock::new(HashMap::new()))
}

/// Versi token user saat ini (users.token_version), di-cache agar
/// middleware JWT tidak query database tiap request. Invalidasi
/// eksplisit saat versi dinaikkan (logout semua / ganti password)
/// membuat token lama langsung ditolak di instance ini; instance
/// lain menunggu TTL.
pub async fn token_version<F, Fut>(user_id: i64, load: F) -> Result<i64, String>
where
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<i64, String>>,
{
    if let Some(ttl) = ttl() {
        if let Ok(map) = token_version_map().read() {
            if let Some((tv, at)) = map.get(&user_id) {
                if at.elapsed() < ttl {
                    return Ok(*tv);
                }
            }
        }
    }
    let tv = load().await?;
    if ttl().is_some() {
        if let Ok(mut map) = token_version_map().write() {
            map.insert(user_id, (tv, std::time::Instant::now()));
        }
    }
    Ok(tv)
}

pub fn invalidate_token_version(user_id: i64) {
    if let Ok(mut map) = token_version_map().write() {
        map.remove(&user_id);
    }
}
