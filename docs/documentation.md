# Dokumentasi Teknologi — rust-next

Platform sekolah multi-yayasan (multi-tenant): satu API Rust melayani tiga
portal Next.js, ditambah aplikasi manajemen dokumen (DocManager) yang
digabung ke repo yang sama.

Dokumen ini mencatat teknologi yang **sudah diterapkan** di repo, bukan
rencana. Hal yang belum ada disebut eksplisit di bagian akhir.

## 1. Struktur repo

| Folder | Isi |
| --- | --- |
| `api/` | Service API Rust (Actix Web + SeaORM + MySQL), satu-satunya API untuk semua portal |
| `bo/` | Back office Next.js untuk admin, guru, dan staf yayasan |
| `onboarding/` | Portal PMB (pendaftaran siswa baru) Next.js untuk pendaftar, panitia, admin PMB |
| `portal/` | Portal Next.js untuk siswa dan orang tua |
| `packages/` | Package bersama `@sekolah/*` untuk ketiga portal |
| `backend/` + `frontend/` | DocManager (Rust Actix + Next.js TypeScript), port 8081 |
| `scripts/` | Skrip pemeriksa: smoke test API, cakupan menu |
| `docs/` | Dokumen dan SQL milik pemilik project |
| `docker-compose.yml` | Orkestrasi container api/bo/onboarding/portal + MySQL DocManager |

## 2. Backend API (`api/`)

Binary bernama `eduPulse`, default port **8080** (`SERVER_PORT`).

### Stack

| Teknologi | Versi | Kegunaan |
| --- | --- | --- |
| Rust | edition 2021 | Bahasa utama, workspace Cargo (`api` + crate `entity`) |
| Actix Web | 4 | Framework HTTP, middleware, multipart |
| Tokio | 1 | Runtime async |
| SeaORM | 2.0 (sqlx 0.9, sea-query 1.0) | ORM async di atas MySQL, fitur `schema-sync` + `entity-registry` |
| MySQL | 8 | Database utama `actix_db` (lokal port 3307) |
| serde / serde_json | 1 | Serialisasi JSON |
| validator | 0.18 | Validasi DTO request |
| jsonwebtoken | 9 | JWT access token (15 menit) + refresh token (7 hari) |
| bcrypt | 0.15 | Hash password |
| utoipa + utoipa-swagger-ui | 5 / 8 | Dokumentasi OpenAPI/Swagger, digenerate `build.rs` dari `docs.rs` tiap modul |
| actix-governor | 0.5 | Rate limiting (10 request/detik, burst 20) |
| actix-cors | 0.7 | CORS untuk origin portal (localhost 3000–3003) |
| moka | 0.12 | Cache in-memory menu + katalog permission |
| reqwest | 0.12 (rustls) | HTTP client ke Mandrill, WhatsApp Meta, MessageBird/Bird |
| russh + russh-sftp | 0.54 / 2 | Client SFTP murni Rust untuk penyimpanan file |
| chrono, uuid, regex, tracing, log/env_logger | — | Waktu, ID unik, pola teks, logging |
| clap | 4 | CLI (binary tambahan `gen_module` untuk scaffolding modul) |
| anyhow / thiserror | 1 | Error handling (`AppError` terpusat) |

TLS memakai **rustls**, bukan OpenSSL sistem.

### Modul domain

`api/src/modules/` terbagi per domain, tiap modul pola yang sama
(`routes.rs`, `handler.rs`, `service.rs`, `repository.rs`, `dto.rs`,
`docs.rs`, `searchable.rs`):

- **identity**: auth, users, user_profiles, roles, permissions, menus
- **academic**: academic_years, class_levels, classes, departments,
  employees, positions, regulations, rooms, semesters, subjects,
  teachers, unit_types, units, attendances
- **admission**: applicants, registrations
- **finance**: invoices, payments
- **institution**: boarding_schools, courses, schools, sports,
  universities
- **library**: authors, publishers, book_categories, books, book_copies,
  borrowings
- **student**: students, guardians
- **platform**: foundations, foundation_types, foundation_regulations,
  settings, uploads, notifications, reports, calendar

### Database dan skema

- Entity SeaORM di `api/entity/src/` (82 tabel unik). Entity adalah
  sumber kebenaran struktur tabel.
- **Schema sync saat startup**: API membuat tabel/kolom/unique key/
  foreign key yang belum ada secara non-destruktif (tanpa DROP/ALTER
  kolom lama). Matikan dengan `SCHEMA_SYNC=false` di `api/.env`.
- `api/schema.sql`: DDL lengkap hasil generate dari entity
  (`cargo run -p entity --bin generate_schema`) plus seed tertanam.
- Seed terpisah, aman dijalankan ulang:
  `api/seed_menus.sql`, `api/seed_permissions.sql`,
  `api/seed_notification_templates.sql`, `api/seed_reports.sql`.
- Diagnostik data lama: `api/fix_data_null.sql` (membersihkan NULL
  `foundation_id` + timestamp) dan `api/check_data_null.sql`
  (read-only, memeriksa NULL/tanggal nol di semua kolom wajib).
- Catatan warisan: `homerooms.rs` dan `levels.rs` sama-sama memetakan
  tabel `levels`, `teachers_payments.rs` memetakan `teacher_subjects`
  (sisa copy-paste entity, belum dibersihkan).

## 3. Autentikasi, multi-tenant, dan otorisasi

- Login/register/refresh di `POST /api/auth/*`. Register tidak menerbitkan
  token; user login setelah daftar.
- **`foundation_id` hanya dari JWT**, tidak pernah dari body request
  (field di DTO diterima tapi diabaikan). Semua list ter-scope yayasan
  efektif dari token; record yayasan lain yang diakses per-id menjawab
  **404** (bukan 403, agar keberadaannya tidak bocor).
- **Login-as**: `system_owner`/user yayasan 1 boleh lintas yayasan
  (`POST /api/auth/login-as`), memilih yayasan tujuan (termasuk mode
  "semua yayasan" = `foundation_id 0`) dan role di yayasan itu; data dan
  menu mengikuti pilihan tersebut. Refresh token mempertahankan sesi
  login-as.
- **Permission middleware**: setiap endpoint dipetakan ke
  `<resource>.<action>` (GET=view, POST=create, PUT/PATCH=update,
  DELETE=delete); tanpa permission di JWT → **403**. Token tidak valid/
  kedaluwarsa → **401**.
- **Super admin bypass**: role efektif `system_owner`, `super_admin`,
  atau `superadmin` akses penuh tanpa cek permission, termasuk saat
  login-as memakai role itu. Login-as role biasa tetap dibatasi persis
  role tersebut.
- Klaim permission di JWT dikompaksi (`"users:vcud;roles:v;!kode.custom"`)
  agar cookie token tidak melewati batas 4 KB.
- **Sesi & rotasi refresh token**: setiap login membuat family sesi di
  `auth_sessions` (hanya hash SHA-256 refresh token yang disimpan).
  Refresh merotasi token (lama dicabut, ditandai `replaced_by`);
  token lama dipakai lagi membatalkan seluruh family (indikasi
  pencurian). Browser menerima refresh token sebagai cookie
  `httpOnly` path `/api/auth` (`COOKIE_SECURE=true` di produksi),
  tidak terbaca JavaScript; klien API tetap bisa memakai body.
  `POST /api/auth/logout` mencabut family sesi ini,
  `POST /api/auth/logout-all` mencabut semua sesi + menaikkan
  `users.token_version` sehingga access token lama langsung ditolak
  middleware (cek di-cache moka). `GET /api/auth/sessions` dan
  `DELETE /api/auth/sessions/{session_id}` untuk melihat/mencabut
  sesi per perangkat.
- **Audit keamanan** `auth_audit_logs`: login, gagal login, login-as,
  logout, logout semua, pencabutan sesi, dan deteksi pemakaian ulang
  refresh token, lengkap dengan IP dan user agent.
- **Verifikasi email**: user register baru wajib memverifikasi email
  sebelum login (tautan 24 jam, token sekali pakai di `auth_tokens`,
  hanya hash yang disimpan; email lewat Mandrill memakai template
  `verifikasi_registrasi` per yayasan). User lama tidak dikunci.
  Endpoint: `POST /api/auth/verify-email`,
  `POST /api/auth/resend-verification` (respons generik).
- **Reset password**: `POST /api/auth/forgot-password` (respons
  generik, tautan 1 jam, template `reset_password`) dan
  `POST /api/auth/reset-password`; reset mencabut semua sesi dan
  menaikkan `token_version`. Halaman `/verify-email`,
  `/forgot-password`, `/reset-password` tersedia di ketiga portal
  dari `@sekolah/auth/AuthActionPages`; tautan email memakai
  `APP_URL` di `api/.env`.
- **Kebijakan password + Argon2id**: password baru minimal 10
  karakter mengandung huruf dan angka. Hash baru Argon2id; hash
  bcrypt lama tetap terverifikasi dan di-rehash transparan saat
  login berhasil. Ganti password juga menaikkan `token_version`.
- **Lockout per akun**: 5 kali gagal login berturut-turut mengunci
  akun 15 menit (`LOGIN_MAX_ATTEMPTS`/`LOGIN_LOCK_MINUTES`),
  tercatat di audit (`account_locked`, `login_locked`).
- Katalog permission bersifat global (176 kode, code unik), scope per
  yayasan diatur lewat `role_permissions.foundation_id`.
- **Menu dinamis dari database**: sidebar diambil dari
  `GET /api/menus/my-menus?context=bo|portal|onboarding`, terfilter
  role+permission; menu tanpa pembatasan tampil untuk semua user login.
  Config statis `tree_menu.js` hanya fallback bila tabel kosong.
  Admin mengatur menu lewat halaman Kelola Menu di bo.
- Guard halaman frontend: URL yang menunya tidak tampil untuk role
  tersebut diarahkan kembali ke `/dashboard`.

## 4. Pencarian dan pagination

- `GlobalSearch` (`api/src/filters/global_search.rs`): pencarian kata
  kunci lintas kolom teks + relasi (LEFT JOIN dengan kolom eksplisit),
  wildcard LIKE di-escape, skema tabel di-cache, hasil JOIN di-DISTINCT
  agar total pagination benar, kolom sensitif (password/token/secret)
  tidak pernah dicari. Dipakai 37 repository.
- **Filter per kolom**: parameter `f_<kolom>=nilai` (teks = LIKE,
  angka = sama dengan, tanggal = tanggal WIB). Di frontend berupa baris
  filter di bawah header tabel; request hanya terkirim saat tombol
  **Cari** diklik, bukan live search.
- Pagination: `page`/`per_page` (maks 100)/`search`/`sort_by`/
  `sort_order`, respons meta camelCase (`totalPages`, `hasNext`, …).
  Dropdown yang butuh semua baris memakai helper `fetchAllPages`
  (mengikuti `totalPages`), bukan `per_page=100` sekali ambil.

## 5. Notifikasi

Modul `platform/notifications`, semua percobaan kirim tercatat di
`notification_logs` (termasuk yang gagal/dilewati).

- **Email via Mandrill**: `POST /api/notifications/email`
  (`MANDRILL_API_KEY`, `MAIL_FROM_EMAIL`, `MAIL_FROM_NAME`).
- **WhatsApp**: Meta Cloud API resmi sebagai default
  (`WHATSAPP_META_ACCESS_TOKEN`, `WHATSAPP_META_PHONE_NUMBER_ID`),
  MessageBird/Bird sebagai opsi (`MESSAGEBIRD_*`), dipilih lewat
  `WHATSAPP_PROVIDER`. Nomor dinormalisasi `08xx` → `628xx`.
  Pesan pertama di luar jendela 24 jam memakai template terdaftar
  di provider.
- **Template per yayasan + jenis**: `notification_templates`
  (unik per yayasan+channel+jenis) untuk `verifikasi_registrasi`,
  `va_registrasi`, `va_uang_pangkal`, `va_spp`, `pembayaran_sukses`,
  `reminder_pembayaran`, dengan placeholder `{{variabel}}`.
  Yayasan tanpa template sendiri jatuh ke template yayasan 1.
  Kirim lewat `POST /api/notifications/send-template`.
- **Kelola jenis pengiriman**: `notification_type_settings` mengaktifkan/
  menonaktifkan per yayasan+channel+jenis (termasuk `type='*'` untuk
  menolak semua email, misalnya), alasan wajib saat menonaktifkan.
  Kiriman yang nonaktif tidak dikirim dan tercatat `skipped` + alasan.
- Halaman bo: Kirim Email, Kirim WhatsApp, Log Pengiriman,
  Template Notifikasi, Kelola Jenis Pengiriman.

Kredensial provider hanya di `api/.env` milik pemilik, tidak di repo.

## 6. Reporting dan kalender

- **Grafik per role**: `report_widgets` + pivot `widget_roles`/
  `widget_permissions` (kosong = tampil semua). Struktur dan query
  agregasi di kode (`siswa_per_unit`, `siswa_per_kelas`,
  `karyawan_per_unit`, `pendaftar_per_bulan`, `notifikasi_per_status`),
  visibilitas diatur admin di database. `GET /api/reports/widgets`
  terfilter JWT, `GET /api/reports/data/{key}` menjawab
  `{labels, datasets}` dan 403 bila role tidak berhak, dengan filter
  tanggal opsional `?from=YYYY-MM-DD&to=YYYY-MM-DD` per grafik.
  Frontend memakai ApexCharts (`react-apexcharts`).
- **Kalender event**: `calendar_events` ter-scope yayasan, CRUD dengan
  permission `calendar.*`, `GET /api/calendar/events?start=&end=`
  berformat FullCalendar. Frontend memakai `@fullcalendar/react` v7
  (dayGrid/timeGrid/list/interaction), locale Indonesia, warna per
  kategori (libur/ujian/kegiatan/rapat).

## 7. Upload dan penyimpanan file

- **Chunked upload**: `POST /api/uploads/init`,
  `PUT /api/uploads/{id}/chunk/{index}`, `POST .../complete`,
  `DELETE /api/uploads/{id}` — file besar tidak timeout, chunk bisa
  diulang. Sesi di `uploads/.tmp`, kedaluwarsa 24 jam.
- **SFTP sebagai penyimpanan utama** (`SFTP_HOST/USER/PASSWORD` atau
  `SFTP_KEY_PATH`, pinning fingerprint host key opsional): file disimpan
  ke server dokumen khusus dengan path `sftp:<modul>/<uuid>_<nama>`.
- **Fallback lokal**: bila SFTP tidak merespons/bermasalah, file disimpan
  dulu di `api/uploads/<modul>/` dan respons menyebut alasannya;
  `POST /api/uploads/sync-local` memindahkan file lokal ke SFTP setelah
  pulih. `GET /api/uploads/status` melaporkan konfigurasi + keterjangkauan.
- Unduh lewat `GET /api/files/{path}` (butuh login + permission
  `uploads.view`; bukan URL publik). Seluruh endpoint uploads/files
  terikat permission `uploads.*`.

## 8. Cache

- **moka in-memory** (`api/src/cache.rs`): menu per yayasan, pivot
  `menu_roles`/`menu_permissions`, dan katalog permission — empat query
  yang sebelumnya jalan tiap sidebar dimuat.
- Invalidasi eksplisit setiap menu/role-permission/permission diubah
  lewat API, plus TTL 60 detik (`CACHE_TTL_SECS`, `0` = mati) untuk
  perubahan di luar API. Per proses: multi-instance menunggu TTL,
  saat itu Redis baru masuk akal.
- Cache skema tabel terpisah di `global_search.rs`
  (`OnceLock<Mutex<HashMap>>`).

## 9. Frontend (`bo/`, `portal/`, `onboarding/`)

| Teknologi | Kegunaan |
| --- | --- |
| Next.js 16 (App Router) + React 19 | Framework ketiga portal (JavaScript/JSX) |
| Tabler + Bootstrap 5 | Tema admin bo/portal |
| Bootstrap 5 + bootstrap-icons | Onboarding dan ikon |
| axios | HTTP client + interceptor JWT/refresh (`@sekolah/auth`) |
| zustand | State auth, menu, modal, toast |
| js-cookie | Cookie access/refresh token |
| react-hook-form | Form modal CRUD |
| react-select, react-bootstrap | Komponen select/modal |
| sweetalert2 | Konfirmasi dan notifikasi |
| ApexCharts, FullCalendar v7 | Grafik reporting dan kalender (bo) |

### Package bersama (`packages/`)

npm workspaces di root; package internal menunjuk langsung ke `src`
(`transpilePackages` di `next.config`), tanpa build/publish:

- `@sekolah/auth`: `api.js` (axios + refresh + helper semua endpoint,
  termasuk `fetchAllPages`), `cookies.js`, `authStore.js` (login,
  login-as, sesi yayasan, menu dari API), `withAuth.js`,
  `LoginPage.jsx` (desain EduPulse).
- `@sekolah/ui`: ToastProvider + toastStore.
- `@sekolah/dashboard`: SidebarMenu multilevel data-driven + TopNav.

bo/portal terhubung lewat shim re-export (`lib/api.js`,
`store/authStore.js`, dan sejenisnya) agar import `@/...` lama tetap
jalan. `packages/auth/eduPulse/` dan `packages/dashboard/dashboard-edu-pulse/`
adalah referensi desain, bukan kode berjalan.

Pola halaman bo: tabel + grid, filter per kolom (relasi = dropdown tabel
terkait, tanggal = input date, kirim hanya saat Cari), modal CRUD
bersama lewat registry, pagination server-side.

## 10. DocManager (`backend/` + `frontend/`)

Aplikasi manajemen dokumen terpisah yang digabung ke repo ini
(port **8081**, database `rust_api_db`):

- Backend Rust Actix Web 4 + sqlx MySQL, JWT, Argon2, migrasi SQL
  tertanam, soft delete + trash dengan retensi.
- Frontend Next.js 16 + React 19 + TypeScript, **Bootstrap 5**
  (bukan Tailwind — keputusan pemilik agar bisa dirawat sendiri),
  axios, zustand.
- Fitur: dokumen/album/galeri per user, folder hierarkis dengan kuota
  dan hak akses per role, multi-role (`roles` + `user_roles`),
  audit log, chunked upload dengan antrean, pengaturan sistem yang
  bisa diubah dari UI (batas ukuran, ekstensi, kuota, retensi sampah),
  dashboard admin ArsipKu.

## 11. Menjalankan

```bash
# API (butuh MySQL + api/.env dari api/.env.example)
cd api && cargo run            # http://localhost:8080

# Frontend dari root repo (npm workspaces)
npm install                    # sekali, dari root — bukan dari bo/
npm run dev:bo                 # back office
npm run dev:onboarding         # PMB
npm run dev:portal             # siswa/orang tua
```

Seed awal database baru: jalankan `api/seed_menus.sql`,
`api/seed_permissions.sql`, `api/seed_notification_templates.sql`,
`api/seed_reports.sql` (semua aman diulang), lalu login ulang agar
menu dan permission masuk token.

Variabel lingkungan penting ada di `api/.env.example`: database, JWT,
CORS, rate limit, `SCHEMA_SYNC`, `CACHE_TTL_SECS`, SFTP, Mandrill,
WhatsApp. File `.env` tidak pernah masuk repo.

Docker: `docker-compose.yml` menyediakan service api/bo/onboarding/
portal dan MySQL DocManager. Catatan: mapping port api di compose
(`8000`) belum diselaraskan dengan port dengar API (`8080`).

## 12. Skrip pemeriksa (`scripts/`)

- `smoke-test-api.py`: login sekali lalu GET 50 endpoint, melaporkan
  yang gagal (mis. error NULL data lama) — hanya membaca, tidak
  mengubah data.
- `check-menu-coverage.py`: memeriksa setiap halaman `/dashboard/*`
  punya entri seed menu, href fallback menunjuk halaman yang ada, dan
  salinan seed di `schema.sql` sama dengan file seed-nya.

## 13. Belum diterapkan / batas yang diketahui

- **Payment gateway / generate VA** belum ada; template VA dan
  pembayaran sukses sudah siap tapi belum ada pemicu otomatisnya.
  Pengingat pembayaran terjadwal (cron) juga belum dibuat.
- Modul `levels` belum punya backend (halaman bo-nya masih clone Units
  dan tidak terjangkau guard); total 8 grup helper di `api.js` (masing-masing
  CRUD) menunjuk endpoint yang belum ada: class-schedules,
  class-subjects, report-cards, time-slots, student-enrollments,
  subject-preferences, subject-room-requirements, dan levels itu sendiri.
- Halaman portal masih terbatas (dashboard, Tahun Ajaran, profil,
  role-permissions, courses di luar dashboard).
- Submenu karyawan tetap/kontrak/honorer di bo halamannya ada
  (`employees/[status]`, menu ter-seed), tapi filternya belum bekerja:
  frontend mengirim `status=permanent|contract|honorary`, sedangkan
  repository employees tidak menerapkan field `status`/`employment_type`
  dari DTO-nya, jadi ketiga halaman menampilkan daftar yang sama tanpa
  filter. Nilai `honorary` juga belum punya padanan di enum
  `employment_type` (permanent/contract/daily/freelance) — perlu
  keputusan pemilik apakah honorer = daily, freelance, atau nilai enum
  baru.
- Unduhan file terikat permission tapi belum ter-scope yayasan per file
  (butuh tabel metadata file).
- MFA/TOTP belum diimplementasikan (fase 3).
- Keycloak/SSO eksternal sengaja tidak diadopsi: tiga portal sudah
  berbagi satu API dan tabel `users`.
- Lockfile (`Cargo.lock`, `package-lock.json`) diabaikan `.gitignore`
  mengikuti konvensi repo.
