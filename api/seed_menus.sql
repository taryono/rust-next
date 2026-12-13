-- ============================================================================
-- Seed menu awal dari bo/config/tree_menu.js (+ item Kelola Menu)
-- ============================================================================
-- Cara pakai (sekali, di database api):
--   mysql -u <user> -p <database> < api/seed_menus.sql
--
-- Setelah ter-seed, sidebar frontend memakai menu dari tabel ini
-- (GET /api/menus/my-menus?context=bo|portal|onboarding) dan admin bisa
-- mengatur menu apa saja yang tampil lewat halaman Kelola Menu
-- (/dashboard/menus): aktif/nonaktif, urutan, portal tujuan
-- (menu_context: global/bo/portal/onboarding), serta pembatasan
-- role/permission. Menu tanpa pembatasan role/permission tampil untuk
-- semua user login. Config statis tree_menu.js tetap menjadi fallback
-- bila tabel menus kosong.
--
-- Aman dijalankan ulang: baris dengan `key` yang sama diperbarui.
-- foundation_id = 1 (yayasan utama). Untuk yayasan lain, salin baris ini
-- dengan foundation_id tujuan dan `key` yang berbeda (key unik global).
-- ============================================================================

INSERT INTO `menus`
  (`id`, `key`, `label`, `foundation_id`, `href`, `icon`, `parent_id`, `sort_order`, `menu_context`, `is_active`)
VALUES
  (101, 'dashboard',           'Dashboard',          1, '/dashboard',                      'ti ti-dashboard',          NULL, 1, 'global', 1),
  (102, 'foundations',         'Foundations',        1, NULL,                              'ti ti-building',           NULL, 2, 'bo',     1),
  (103, 'foundation_list',     'All Foundations',    1, '/dashboard/foundations',          'ti ti-list',               102,  1, 'bo',     1),
  (104, 'units',               'Unit',               1, '/dashboard/units',                'ti ti-building-community', 102,  2, 'bo',     1),
  (105, 'unit_types',          'Tipe Unit',          1, '/dashboard/unit_types',           'ti ti-building-community', 102,  3, 'bo',     1),
  (106, 'auth',                'Authentications',    1, NULL,                              'ti ti-users',              NULL, 3, 'bo',     1),
  (107, 'user',                'User',               1, '/dashboard/users',                'ti ti-list',               106,  1, 'bo',     1),
  (108, 'role',                'Role',               1, '/dashboard/roles',                'ti ti-shield',             106,  2, 'bo',     1),
  (109, 'permission',          'Permission',         1, '/dashboard/permissions',          'ti ti-key',                106,  3, 'bo',     1),
  (110, 'role_permission',     'Role Permissions',   1, '/dashboard/role-permissions',     'ti ti-link',               106,  4, 'bo',     1),
  (111, 'menus',               'Kelola Menu',        1, '/dashboard/menus',                'ti ti-menu-2',             106,  5, 'bo',     1),
  (112, 'hr',                  'HR',                 1, NULL,                              'ti ti-package',            NULL, 4, 'bo',     1),
  (113, 'position',            'Jabatan',            1, '/dashboard/positions',            'ti ti-list',               112,  1, 'bo',     1),
  (114, 'foundation_employee', 'Karyawan Yayasan',   1, NULL,                              'ti ti-users',              112,  2, 'bo',     1),
  (115, 'permanent',           'Permanent',          1, '/dashboard/employees/permanent',  'ti ti-package',            114,  1, 'bo',     1),
  (116, 'contract',            'Contract',           1, '/dashboard/employees/contract',   'ti ti-package',            114,  2, 'bo',     1),
  (117, 'honorary',            'Honorer',            1, '/dashboard/employees/honorary',   'ti ti-package',            114,  3, 'bo',     1),
  (118, 'teacher',             'Guru (Per Unit)',    1, NULL,                              'ti ti-school',             112,  3, 'bo',     1),
  (119, 'teacher_list',        'All Teachers',       1, '/dashboard/teachers',             'ti ti-package',            118,  1, 'bo',     1),
  (120, 'departments',         'Departments',        1, '/dashboard/departments',          'ti ti-package',            NULL, 5, 'bo',     1),
  (121, 'foundation_types',    'Tipe Yayasan',       1, '/dashboard/foundation_types',     'ti ti-package',            NULL, 6, 'bo',     1),
  (122, 'setting',             'Settings',           1, '/dashboard/settings',             'ti ti-settings',           NULL, 7, 'bo',     1),
  (123, 'classes',             'Kelas',              1, '/dashboard/classes',              'ti ti-school',             NULL, 8, 'bo',     1),
  (124, 'semesters',           'Semester',           1, '/dashboard/semesters',            'ti ti-calendar',           NULL, 9, 'bo',     1),
  (125, 'employees',           'Karyawan',           1, '/dashboard/employees',            'ti ti-id-badge',           NULL, 10, 'bo',    1),
  (126, 'students',            'Siswa',              1, '/dashboard/students',             'ti ti-users',              NULL, 11, 'bo',    1),
  (127, 'notifications',       'Notifikasi',         1, NULL,                              'ti ti-bell',               NULL, 12, 'bo',    1),
  (128, 'send_email',          'Kirim Email',        1, '/dashboard/notifications/email',    'ti ti-mail',               127,  1, 'bo',    1),
  (129, 'send_whatsapp',       'Kirim WhatsApp',     1, '/dashboard/notifications/whatsapp', 'ti ti-brand-whatsapp',     127,  2, 'bo',    1),
  (130, 'notification_logs',   'Log Pengiriman',     1, '/dashboard/notifications/logs',     'ti ti-list-details',       127,  3, 'bo',    1),
  (131, 'notification_templates', 'Template Notifikasi', 1, '/dashboard/notifications/templates', 'ti ti-template', 127, 4, 'bo', 1),
  (132, 'notification_type_settings', 'Kelola Jenis Pengiriman', 1, '/dashboard/notifications/type-settings', 'ti ti-adjustments', 127, 5, 'bo', 1),
  (133, 'reports', 'Reporting', 1, '/dashboard/reports', 'ti ti-chart-bar', NULL, 13, 'bo', 1),
  (134, 'report_widgets', 'Kelola Grafik', 1, '/dashboard/reports/widgets', 'ti ti-adjustments-horizontal', NULL, 14, 'bo', 1),
  (135, 'calendar', 'Kalender Event', 1, '/dashboard/calendar', 'ti ti-calendar-event', NULL, 15, 'bo', 1),
  (136, 'academic_years', 'Tahun Ajaran', 1, '/dashboard/academic_years', 'ti ti-calendar-stats', NULL, 16, 'bo', 1),
  (137, 'class_levels', 'Jenjang Kelas', 1, '/dashboard/class_levels', 'ti ti-layers', NULL, 17, 'bo', 1),
  (138, 'academic_years_portal', 'Tahun Ajaran', 1, '/dashboard/academic_years', 'ti ti-calendar-stats', NULL, 2, 'portal', 1)
ON DUPLICATE KEY UPDATE
  `label` = VALUES(`label`),
  `href` = VALUES(`href`),
  `icon` = VALUES(`icon`),
  `parent_id` = VALUES(`parent_id`),
  `sort_order` = VALUES(`sort_order`),
  `menu_context` = VALUES(`menu_context`),
  `is_active` = VALUES(`is_active`);

-- Tabel menus lama bisa punya created_at/updated_at NULL (tanpa DEFAULT),
-- padahal entity mewajibkannya. Isi yang kosong agar API tidak error 500.
UPDATE `menus` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `menus` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
