# rust-next — Platform Sekolah Multi-Yayasan

Platform sekolah multi-tenant: satu API Rust melayani tiga portal
Next.js untuk banyak yayasan. Setiap yayasan ter-scope lewat
`foundation_id` di JWT, menu dan permission diatur dari database,
dan penegakan aksesnya di backend.

Aplikasi manajemen dokumen DocManager adalah project terpisah di
repo `rust-next-app`, bukan bagian repo ini.

## Struktur repo

| Folder | Isi |
| --- | --- |
| `api/` | Service API Rust (Actix Web + SeaORM + MySQL), satu-satunya API untuk semua portal |
| `bo/` | Back office Next.js untuk admin, guru, dan staf yayasan |
| `onboarding/` | Portal PMB (pendaftaran siswa baru) Next.js untuk pendaftar, panitia, dan admin PMB |
| `portal/` | Portal Next.js untuk siswa dan orang tua |
| `packages/` | Package bersama `@sekolah/*` (auth, ui, dashboard) untuk ketiga portal |
| `scripts/` | Skrip pemeriksa: smoke test API dan cakupan menu |
| `docs/` | Dokumentasi teknologi dan SQL milik pemilik project |

Dokumentasi teknologi lengkap ada di
[`docs/documentation.md`](docs/documentation.md).

## Menjalankan

API membutuhkan MySQL dan file `api/.env` (salin dari
`api/.env.example`, lalu isi kredensialnya sendiri — file `.env`
tidak pernah masuk repo):

```bash
cd api && cargo run            # http://localhost:8080
```

Frontend dijalankan dari root repo (npm workspaces), bukan dari
dalam folder portalnya:

```bash
npm install                    # sekali, dari root
npm run dev:bo                 # back office
npm run dev:onboarding         # PMB
npm run dev:portal             # siswa/orang tua
```

Untuk database baru, jalankan seed awal (semua aman diulang), lalu
login ulang agar menu dan permission masuk token:

```bash
mysql -u <user> -p -P 3307 -h 127.0.0.1 actix_db < api/seed_menus.sql
mysql -u <user> -p -P 3307 -h 127.0.0.1 actix_db < api/seed_permissions.sql
mysql -u <user> -p -P 3307 -h 127.0.0.1 actix_db < api/seed_notification_templates.sql
mysql -u <user> -p -P 3307 -h 127.0.0.1 actix_db < api/seed_reports.sql
```

`docker-compose.yml` menyediakan service api/bo/onboarding/portal.
Catatan: mapping port api di compose (`8000`) belum diselaraskan
dengan port dengar API (`8080`).
