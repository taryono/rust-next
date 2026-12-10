# Packages bersama (`packages/`)

Resource bersama untuk tiga app Next.js di repo ini — **bo**, **onboarding**,
dan **portal** — yang semuanya berbicara ke satu API Rust (`api/`).
Dikelola sebagai **npm workspaces** dari `package.json` di root repo, dengan
pola *internal packages*: Next.js mengompilasi source package langsung
(`transpilePackages`), jadi tidak ada langkah build per package dan tidak
perlu publish ke registry mana pun.

## Cara pakai

1. Install sekali dari root repo (menghubungkan semua app + package):

   ```bash
   npm install
   ```

2. Di `package.json` app pemakai, tambahkan package yang dibutuhkan:

   ```json
   "dependencies": {
     "@sekolah/auth": "*"
   }
   ```

3. Di `next.config.mjs` app pemakai:

   ```js
   const nextConfig = {
     transpilePackages: ['@sekolah/auth', '@sekolah/ui', '@sekolah/dashboard'],
   };
   ```

4. Import seperti package biasa:

   ```js
   import { api, cookies, useAuthStore, withAuth, LoginPage } from '@sekolah/auth';
   // atau subpath spesifik:
   import { api } from '@sekolah/auth/api';
   import { SidebarMenu, TopNav } from '@sekolah/dashboard';
   import { ToastProvider } from '@sekolah/ui';
   ```

Mengubah file di `packages/*` langsung berlaku di semua app yang memakainya
saat dev (hot reload) maupun build — tidak ada proses salin-menyalin lagi.

## Isi

| Package | Isi | Berasal dari |
|---|---|---|
| `@sekolah/auth` | `api` (axios + interceptor token & refresh), `cookies`, `useAuthStore` (zustand), `withAuth`, `LoginPage` (desain EduPulse, terima props `onLogin` & `redirectTo`) | implementasi hidup di bo (dulu tersalin identik di portal) + desain di `auth/eduPulse/` |
| `@sekolah/ui` | `ToastProvider`, `useToastStore` | komponen bo yang juga tersalin identik di portal |
| `@sekolah/dashboard` | `SidebarMenu` (multilevel, data-driven), `TopNav` | catatan desain `dashboard/dashboard-edu-pulse/note-dashboard.md` |

Folder `auth/eduPulse/` dan `dashboard/dashboard-edu-pulse/` dipertahankan
sebagai referensi desain asli.

## Status migrasi

- **bo** — sudah terhubung penuh: `lib/api.js`, `lib/cookies.js`,
  `store/authStore.js`, `store/toastStore.js`, `components/withAuth.js`, dan
  `components/ToastProvider.jsx` kini hanya re-export dari package bersama,
  jadi semua import lama (`@/lib/api`, dst.) tetap berfungsi.
- **portal** — belum dialihkan. File-file-nya terverifikasi identik dengan
  versi yang kini ada di packages (selisih `authStore.js` hanya baris kosong),
  jadi pengalihannya cukup mengulang pola shim yang sama seperti bo.
- **onboarding** — belum dialihkan; saat fitur auth-nya dibangun, langsung
  pakai `@sekolah/auth` sejak awal.

## Aturan main

- Kode yang dipakai ≥ 2 app, atau jelas akan dipakai bersama (auth, API
  client, komponen UI dasar, kerangka dashboard), tinggal di sini — bukan
  disalin antar app.
- Package tidak boleh mengimpor dari app mana pun. Ketergantungan arahnya
  satu arah: app → package.
- Di dalam package, import antar file selalu relatif (`./api`), bukan alias
  `@/` milik app.
