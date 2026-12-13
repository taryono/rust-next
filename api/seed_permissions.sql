-- ============================================================================
-- Seed katalog permission + pembatasan menu + grant role admin/system_owner
-- ============================================================================
-- Cara pakai (sekali, setelah seed_menus.sql):
--   mysql -u <user> -p <database> < api/seed_permissions.sql
--
-- Kenapa perlu: menu seed awal tidak punya pembatasan role/permission,
-- sehingga semua menu tampil untuk semua role, dan API tidak memeriksa
-- permission. Seed ini:
--   1. Membuat katalog permission <resource>.<view|create|update|delete>
--      (foundation_id=1; katalog dipakai bersama semua yayasan, scope
--      pemberian diatur di role_permissions.foundation_id).
--   2. Mengaitkan menu daun ke permission .view-nya (menu_permissions),
--      sehingga menu hanya tampil bila role punya permission tersebut.
--   3. Memastikan role system_owner & admin (yayasan 1) ada dan
--      memiliki seluruh katalog (scope global/NULL).
-- Role lain diatur lewat halaman Role Permissions.
-- Aman dijalankan ulang.
-- ============================================================================

INSERT INTO `permissions` (`foundation_id`, `code`, `name`) VALUES
  (1, 'users.view', 'Lihat User'),
  (1, 'users.create', 'Tambah User'),
  (1, 'users.update', 'Ubah User'),
  (1, 'users.delete', 'Hapus User'),
  (1, 'roles.view', 'Lihat Role'),
  (1, 'roles.create', 'Tambah Role'),
  (1, 'roles.update', 'Ubah Role'),
  (1, 'roles.delete', 'Hapus Role'),
  (1, 'permissions.view', 'Lihat Permission'),
  (1, 'permissions.create', 'Tambah Permission'),
  (1, 'permissions.update', 'Ubah Permission'),
  (1, 'permissions.delete', 'Hapus Permission'),
  (1, 'menus.view', 'Lihat Menu'),
  (1, 'menus.create', 'Tambah Menu'),
  (1, 'menus.update', 'Ubah Menu'),
  (1, 'menus.delete', 'Hapus Menu'),
  (1, 'foundations.view', 'Lihat Yayasan'),
  (1, 'foundations.create', 'Tambah Yayasan'),
  (1, 'foundations.update', 'Ubah Yayasan'),
  (1, 'foundations.delete', 'Hapus Yayasan'),
  (1, 'foundation_types.view', 'Lihat Tipe Yayasan'),
  (1, 'foundation_types.create', 'Tambah Tipe Yayasan'),
  (1, 'foundation_types.update', 'Ubah Tipe Yayasan'),
  (1, 'foundation_types.delete', 'Hapus Tipe Yayasan'),
  (1, 'foundation_regulations.view', 'Lihat Peraturan Yayasan'),
  (1, 'foundation_regulations.create', 'Tambah Peraturan Yayasan'),
  (1, 'foundation_regulations.update', 'Ubah Peraturan Yayasan'),
  (1, 'foundation_regulations.delete', 'Hapus Peraturan Yayasan'),
  (1, 'units.view', 'Lihat Unit'),
  (1, 'units.create', 'Tambah Unit'),
  (1, 'units.update', 'Ubah Unit'),
  (1, 'units.delete', 'Hapus Unit'),
  (1, 'unit_types.view', 'Lihat Tipe Unit'),
  (1, 'unit_types.create', 'Tambah Tipe Unit'),
  (1, 'unit_types.update', 'Ubah Tipe Unit'),
  (1, 'unit_types.delete', 'Hapus Tipe Unit'),
  (1, 'teachers.view', 'Lihat Guru'),
  (1, 'teachers.create', 'Tambah Guru'),
  (1, 'teachers.update', 'Ubah Guru'),
  (1, 'teachers.delete', 'Hapus Guru'),
  (1, 'employees.view', 'Lihat Karyawan'),
  (1, 'employees.create', 'Tambah Karyawan'),
  (1, 'employees.update', 'Ubah Karyawan'),
  (1, 'employees.delete', 'Hapus Karyawan'),
  (1, 'positions.view', 'Lihat Jabatan'),
  (1, 'positions.create', 'Tambah Jabatan'),
  (1, 'positions.update', 'Ubah Jabatan'),
  (1, 'positions.delete', 'Hapus Jabatan'),
  (1, 'departments.view', 'Lihat Departemen'),
  (1, 'departments.create', 'Tambah Departemen'),
  (1, 'departments.update', 'Ubah Departemen'),
  (1, 'departments.delete', 'Hapus Departemen'),
  (1, 'settings.view', 'Lihat Pengaturan'),
  (1, 'settings.create', 'Tambah Pengaturan'),
  (1, 'settings.update', 'Ubah Pengaturan'),
  (1, 'settings.delete', 'Hapus Pengaturan'),
  (1, 'academic_years.view', 'Lihat Tahun Ajaran'),
  (1, 'academic_years.create', 'Tambah Tahun Ajaran'),
  (1, 'academic_years.update', 'Ubah Tahun Ajaran'),
  (1, 'academic_years.delete', 'Hapus Tahun Ajaran'),
  (1, 'class_levels.view', 'Lihat Jenjang Kelas'),
  (1, 'class_levels.create', 'Tambah Jenjang Kelas'),
  (1, 'class_levels.update', 'Ubah Jenjang Kelas'),
  (1, 'class_levels.delete', 'Hapus Jenjang Kelas'),
  (1, 'classes.view', 'Lihat Kelas'),
  (1, 'classes.create', 'Tambah Kelas'),
  (1, 'classes.update', 'Ubah Kelas'),
  (1, 'classes.delete', 'Hapus Kelas'),
  (1, 'subjects.view', 'Lihat Mata Pelajaran'),
  (1, 'subjects.create', 'Tambah Mata Pelajaran'),
  (1, 'subjects.update', 'Ubah Mata Pelajaran'),
  (1, 'subjects.delete', 'Hapus Mata Pelajaran'),
  (1, 'semesters.view', 'Lihat Semester'),
  (1, 'semesters.create', 'Tambah Semester'),
  (1, 'semesters.update', 'Ubah Semester'),
  (1, 'semesters.delete', 'Hapus Semester'),
  (1, 'rooms.view', 'Lihat Ruangan'),
  (1, 'rooms.create', 'Tambah Ruangan'),
  (1, 'rooms.update', 'Ubah Ruangan'),
  (1, 'rooms.delete', 'Hapus Ruangan'),
  (1, 'attendances.view', 'Lihat Kehadiran'),
  (1, 'attendances.create', 'Tambah Kehadiran'),
  (1, 'attendances.update', 'Ubah Kehadiran'),
  (1, 'attendances.delete', 'Hapus Kehadiran'),
  (1, 'regulations.view', 'Lihat Peraturan'),
  (1, 'regulations.create', 'Tambah Peraturan'),
  (1, 'regulations.update', 'Ubah Peraturan'),
  (1, 'regulations.delete', 'Hapus Peraturan'),
  (1, 'students.view', 'Lihat Siswa'),
  (1, 'students.create', 'Tambah Siswa'),
  (1, 'students.update', 'Ubah Siswa'),
  (1, 'students.delete', 'Hapus Siswa'),
  (1, 'guardians.view', 'Lihat Wali Siswa'),
  (1, 'guardians.create', 'Tambah Wali Siswa'),
  (1, 'guardians.update', 'Ubah Wali Siswa'),
  (1, 'guardians.delete', 'Hapus Wali Siswa'),
  (1, 'user_profiles.view', 'Lihat Profil User'),
  (1, 'user_profiles.create', 'Tambah Profil User'),
  (1, 'user_profiles.update', 'Ubah Profil User'),
  (1, 'user_profiles.delete', 'Hapus Profil User'),
  (1, 'applicants.view', 'Lihat Pendaftar'),
  (1, 'applicants.create', 'Tambah Pendaftar'),
  (1, 'applicants.update', 'Ubah Pendaftar'),
  (1, 'applicants.delete', 'Hapus Pendaftar'),
  (1, 'registrations.view', 'Lihat Pendaftaran'),
  (1, 'registrations.create', 'Tambah Pendaftaran'),
  (1, 'registrations.update', 'Ubah Pendaftaran'),
  (1, 'registrations.delete', 'Hapus Pendaftaran'),
  (1, 'payments.view', 'Lihat Pembayaran'),
  (1, 'payments.create', 'Tambah Pembayaran'),
  (1, 'payments.update', 'Ubah Pembayaran'),
  (1, 'payments.delete', 'Hapus Pembayaran'),
  (1, 'invoices.view', 'Lihat Tagihan'),
  (1, 'invoices.create', 'Tambah Tagihan'),
  (1, 'invoices.update', 'Ubah Tagihan'),
  (1, 'invoices.delete', 'Hapus Tagihan'),
  (1, 'books.view', 'Lihat Buku'),
  (1, 'books.create', 'Tambah Buku'),
  (1, 'books.update', 'Ubah Buku'),
  (1, 'books.delete', 'Hapus Buku'),
  (1, 'book_categories.view', 'Lihat Kategori Buku'),
  (1, 'book_categories.create', 'Tambah Kategori Buku'),
  (1, 'book_categories.update', 'Ubah Kategori Buku'),
  (1, 'book_categories.delete', 'Hapus Kategori Buku'),
  (1, 'book_copies.view', 'Lihat Eksemplar Buku'),
  (1, 'book_copies.create', 'Tambah Eksemplar Buku'),
  (1, 'book_copies.update', 'Ubah Eksemplar Buku'),
  (1, 'book_copies.delete', 'Hapus Eksemplar Buku'),
  (1, 'borrowings.view', 'Lihat Peminjaman'),
  (1, 'borrowings.create', 'Tambah Peminjaman'),
  (1, 'borrowings.update', 'Ubah Peminjaman'),
  (1, 'borrowings.delete', 'Hapus Peminjaman'),
  (1, 'authors.view', 'Lihat Penulis'),
  (1, 'authors.create', 'Tambah Penulis'),
  (1, 'authors.update', 'Ubah Penulis'),
  (1, 'authors.delete', 'Hapus Penulis'),
  (1, 'publishers.view', 'Lihat Penerbit'),
  (1, 'publishers.create', 'Tambah Penerbit'),
  (1, 'publishers.update', 'Ubah Penerbit'),
  (1, 'publishers.delete', 'Hapus Penerbit'),
  (1, 'schools.view', 'Lihat Sekolah'),
  (1, 'schools.create', 'Tambah Sekolah'),
  (1, 'schools.update', 'Ubah Sekolah'),
  (1, 'schools.delete', 'Hapus Sekolah'),
  (1, 'universities.view', 'Lihat Universitas'),
  (1, 'universities.create', 'Tambah Universitas'),
  (1, 'universities.update', 'Ubah Universitas'),
  (1, 'universities.delete', 'Hapus Universitas'),
  (1, 'boarding_schools.view', 'Lihat Pesantren'),
  (1, 'boarding_schools.create', 'Tambah Pesantren'),
  (1, 'boarding_schools.update', 'Ubah Pesantren'),
  (1, 'boarding_schools.delete', 'Hapus Pesantren'),
  (1, 'courses.view', 'Lihat Kursus'),
  (1, 'courses.create', 'Tambah Kursus'),
  (1, 'courses.update', 'Ubah Kursus'),
  (1, 'courses.delete', 'Hapus Kursus'),
  (1, 'sports.view', 'Lihat Olahraga'),
  (1, 'sports.create', 'Tambah Olahraga'),
  (1, 'sports.update', 'Ubah Olahraga'),
  (1, 'sports.delete', 'Hapus Olahraga'),
  (1, 'notifications.view', 'Lihat Log Notifikasi'),
  (1, 'notifications.create', 'Kirim Email/WhatsApp'),
  (1, 'notifications.update', 'Ubah Notifikasi'),
  (1, 'notifications.delete', 'Hapus Notifikasi'),
  (1, 'reports.view', 'Lihat Reporting Grafik'),
  (1, 'reports.create', 'Tambah Widget Grafik'),
  (1, 'reports.update', 'Ubah Widget Grafik'),
  (1, 'reports.delete', 'Hapus Widget Grafik'),
  (1, 'calendar.view', 'Lihat Kalender Event'),
  (1, 'calendar.create', 'Tambah Event Kalender'),
  (1, 'calendar.update', 'Ubah Event Kalender'),
  (1, 'calendar.delete', 'Hapus Event Kalender'),
  (1, 'uploads.view', 'Lihat Status Penyimpanan & Unduh File'),
  (1, 'uploads.create', 'Upload File & Sinkronisasi Lokal ke SFTP'),
  (1, 'uploads.update', 'Kirim Chunk Upload'),
  (1, 'uploads.delete', 'Batalkan Sesi Upload')
ON DUPLICATE KEY UPDATE `name` = VALUES(`name`);

-- Menu hanya tampil untuk role yang memiliki permission terkait.
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'foundation_list' AND p.`code` = 'foundations.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'units' AND p.`code` = 'units.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'unit_types' AND p.`code` = 'unit_types.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'user' AND p.`code` = 'users.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'role' AND p.`code` = 'roles.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'permission' AND p.`code` = 'permissions.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'role_permission' AND p.`code` = 'roles.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'menus' AND p.`code` = 'menus.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'position' AND p.`code` = 'positions.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'permanent' AND p.`code` = 'employees.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'contract' AND p.`code` = 'employees.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'honorary' AND p.`code` = 'employees.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'teacher_list' AND p.`code` = 'teachers.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'departments' AND p.`code` = 'departments.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'foundation_types' AND p.`code` = 'foundation_types.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'setting' AND p.`code` = 'settings.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'classes' AND p.`code` = 'classes.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'semesters' AND p.`code` = 'semesters.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'employees' AND p.`code` = 'employees.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'students' AND p.`code` = 'students.view';

INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'send_email' AND p.`code` = 'notifications.create';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'send_whatsapp' AND p.`code` = 'notifications.create';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'notification_logs' AND p.`code` = 'notifications.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'notification_templates' AND p.`code` = 'notifications.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'notification_type_settings' AND p.`code` = 'notifications.view';

INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'reports' AND p.`code` = 'reports.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'report_widgets' AND p.`code` = 'reports.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'calendar' AND p.`code` = 'calendar.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'academic_years' AND p.`code` = 'academic_years.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'class_levels' AND p.`code` = 'class_levels.view';
INSERT IGNORE INTO `menu_permissions` (`menu_id`, `permission_id`) SELECT m.`id`, p.`id` FROM `menus` m, `permissions` p WHERE m.`key` = 'academic_years_portal' AND p.`code` = 'academic_years.view';

-- Role pengelola yayasan utama + grant seluruh katalog (scope global).
INSERT INTO `roles` (`foundation_id`, `code`, `name`, `description`) VALUES
  (1, 'system_owner', 'System Owner', 'Pengelola seluruh yayasan'),
  (1, 'admin', 'Admin', 'Administrator yayasan')
ON DUPLICATE KEY UPDATE `name` = VALUES(`name`);

INSERT IGNORE INTO `role_permissions` (`role_id`, `permission_id`, `foundation_id`)
SELECT r.`id`, p.`id`, NULL
FROM `roles` r, `permissions` p
WHERE r.`code` IN ('system_owner', 'admin') AND r.`foundation_id` = 1;

-- Isi timestamp kosong dari seed/tabel lama (entity mewajibkan non-NULL).
UPDATE `permissions` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `permissions` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
UPDATE `roles` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `roles` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
