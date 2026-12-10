-- ============================================================
-- SEEDER for actix_db
-- Generated: 2026-12-10
-- Order respects FK dependencies
-- ============================================================

SET NAMES utf8mb4;
SET FOREIGN_KEY_CHECKS = 0;

-- ----------------------------
-- 1. foundations (root entity, no FK)
-- ----------------------------
INSERT INTO `foundations` (`id`, `name`, `code`, `foundation_type`, `parent_id`, `address`, `description`, `city`, `province`, `phone`, `email`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 'Yayasan Pendidikan Nusantara', 'YPN-001', 'pusat', NULL, 'Jl. Merdeka No. 1', 'Yayasan pusat pendidikan', 'Jakarta', 'DKI Jakarta', '021-1234567', 'info@ypn.sch.id', 1, NOW(), NOW()),
(2, 'Yayasan Pendidikan Nusantara Cabang Bandung', 'YPN-002', 'cabang', 1, 'Jl. Asia Afrika No. 10', 'Cabang Bandung', 'Bandung', 'Jawa Barat', '022-7654321', 'bandung@ypn.sch.id', 1, NOW(), NOW()),
(3, 'Yayasan Pendidikan Nusantara Cabang Surabaya', 'YPN-003', 'cabang', 1, 'Jl. Pemuda No. 5', 'Cabang Surabaya', 'Surabaya', 'Jawa Timur', '031-5551234', 'surabaya@ypn.sch.id', 1, NOW(), NOW());

-- ----------------------------
-- 2. foundation_types (no FK)
-- ----------------------------
INSERT INTO `foundation_types` (`id`, `name`, `created_at`, `updated_at`) VALUES
(1, 'Pusat', NOW(), NOW()),
(2, 'Cabang', NOW(), NOW());

-- ----------------------------
-- 3. users (FK foundation_id -> foundations)
-- ----------------------------
INSERT INTO `users` (`id`, `name`, `email`, `foundation_id`, `username`, `password`, `is_verified`, `is_active`, `avatar`, `created_at`, `updated_at`) VALUES
(1, 'Super Admin', 'denmas.yono@gmail.com', 1, 'superadmin', '$2b$12$W4R9DuHxrCZvc2Ag9bt3hOPRm.M3ncOXHj9vjyffHk8YLLUhsOnBK', 1, 1, NULL, NOW(), NOW()),
(2, 'Admin Bandung', 'admin.bdg@ypn.sch.id', 2, 'adminbdg', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW()),
(3, 'Budi Santoso', 'budi@ypn.sch.id', 1, 'budisantoso', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW()),
(4, 'Siti Aminah', 'siti@ypn.sch.id', 1, 'sitiaminah', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW()),
(5, 'Ahmad Fauzi', 'ahmad@ypn.sch.id', 2, 'ahmadfauzi', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW()),
(6, 'Dewi Lestari', 'dewi@ypn.sch.id', 1, 'dewilestari', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW()),
(7, 'Rudi Hartono', 'rudi@ypn.sch.id', 3, 'rudihartono', '$2y$10$abcdefghijklmnopqrstuv', 1, 1, NULL, NOW(), NOW());

-- ----------------------------
-- 4. user_profiles (FK user_id -> users)
-- ----------------------------
INSERT INTO `user_profiles` (`id`, `foundation_id`, `user_id`, `phone`, `dob`, `pob`, `bio`, `avatar`, `gender`, `address`, `city`, `province`, `country`, `postal_code`, `latitude`, `longitude`, `timezone`, `created_at`, `updated_at`) VALUES
(1, 1, 1, '081234567890', '1985-05-10', 'Jakarta', 'Super administrator', NULL, 'm', 'Jl. Sudirman No. 1', 'Jakarta', 'DKI Jakarta', 'Indonesia', '10110', '-6.2088', '106.8456', 'Asia/Jakarta', NOW(), NOW()),
(2, 2, 2, '081234567891', '1990-08-15', 'Bandung', 'Admin cabang', NULL, 'm', 'Jl. Dago No. 2', 'Bandung', 'Jawa Barat', 'Indonesia', '40135', '-6.9175', '107.6191', 'Asia/Jakarta', NOW(), NOW()),
(3, 1, 3, '081234567892', '1992-03-20', 'Surabaya', 'Guru matematika', NULL, 'm', 'Jl. Pemuda No. 3', 'Jakarta', 'DKI Jakarta', 'Indonesia', '10220', '-6.2000', '106.8166', 'Asia/Jakarta', NOW(), NOW()),
(4, 1, 4, '081234567893', '1993-11-05', 'Semarang', 'Guru bahasa', NULL, 'f', 'Jl. Gatot Subroto No. 4', 'Jakarta', 'DKI Jakarta', 'Indonesia', '10270', '-6.2200', '106.8200', 'Asia/Jakarta', NOW(), NOW()),
(5, 2, 5, '081234567894', '1991-07-25', 'Bandung', 'Guru IPA', NULL, 'm', 'Jl. Braga No. 5', 'Bandung', 'Jawa Barat', 'Indonesia', '40111', '-6.9175', '107.6098', 'Asia/Jakarta', NOW(), NOW()),
(6, 1, 6, '081234567895', '1994-02-14', 'Yogyakarta', 'Guru IPS', NULL, 'f', 'Jl. Thamrin No. 6', 'Jakarta', 'DKI Jakarta', 'Indonesia', '10350', '-6.1950', '106.8200', 'Asia/Jakarta', NOW(), NOW()),
(7, 3, 7, '081234567896', '1988-09-30', 'Malang', 'Guru olahraga', NULL, 'm', 'Jl. Tunjungan No. 7', 'Surabaya', 'Jawa Timur', 'Indonesia', '60275', '-7.2575', '112.7521', 'Asia/Jakarta', NOW(), NOW());

-- ----------------------------
-- 5. permissions (FK foundation_id -> foundations)
-- ----------------------------
INSERT INTO `permissions` (`id`, `foundation_id`, `name`, `code`, `created_at`, `updated_at`) VALUES
(1, 1, 'Lihat Dashboard', 'dashboard.view', NOW(), NOW()),
(2, 1, 'Kelola Siswa', 'students.manage', NOW(), NOW()),
(3, 1, 'Kelola Guru', 'teachers.manage', NOW(), NOW()),
(4, 1, 'Kelola Akademik', 'academic.manage', NOW(), NOW()),
(5, 1, 'Kelola Perpustakaan', 'library.manage', NOW(), NOW()),
(6, 1, 'Kelola Keuangan', 'finance.manage', NOW(), NOW()),
(7, 2, 'Kelola Siswa (Cabang)', 'students.manage.branch', NOW(), NOW());

-- ----------------------------
-- 6. roles (FK foundation_id -> foundations)
-- ----------------------------
INSERT INTO `roles` (`id`, `foundation_id`, `code`, `name`, `description`, `created_at`, `updated_at`) VALUES
(1, 1, 'SUPER_ADMIN', 'Super Administrator', 'Akses penuh sistem', NOW(), NOW()),
(2, 1, 'ADMIN', 'Administrator', 'Administrator yayasan', NOW(), NOW()),
(3, 1, 'TEACHER', 'Guru', 'Tenaga pendidik', NOW(), NOW()),
(4, 1, 'STUDENT', 'Siswa', 'Peserta didik', NOW(), NOW()),
(5, 1, 'GUARDIAN', 'Orang Tua/Wali', 'Wali siswa', NOW(), NOW()),
(6, 2, 'ADMIN_BRANCH', 'Admin Cabang', 'Administrator cabang', NOW(), NOW());

-- ----------------------------
-- 7. role_permissions (FK role_id, permission_id, foundation_id)
-- ----------------------------
INSERT INTO `role_permissions` (`id`, `role_id`, `permission_id`, `foundation_id`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, NOW(), NOW()),
(2, 1, 2, 1, NOW(), NOW()),
(3, 1, 3, 1, NOW(), NOW()),
(4, 1, 4, 1, NOW(), NOW()),
(5, 1, 5, 1, NOW(), NOW()),
(6, 1, 6, 1, NOW(), NOW()),
(7, 2, 1, 1, NOW(), NOW()),
(8, 2, 2, 1, NOW(), NOW()),
(9, 2, 3, 1, NOW(), NOW()),
(10, 3, 1, 1, NOW(), NOW()),
(11, 3, 4, 1, NOW(), NOW()),
(12, 6, 7, 2, NOW(), NOW());

-- ----------------------------
-- 8. role_users (FK user_id, role_id, foundation_id)
-- ----------------------------
INSERT INTO `role_users` (`id`, `user_id`, `role_id`, `scope_level`, `foundation_id`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 'system', 1, NOW(), NOW()),
(2, 2, 6, 'foundation', 2, NOW(), NOW()),
(3, 3, 3, 'foundation', 1, NOW(), NOW()),
(4, 4, 3, 'foundation', 1, NOW(), NOW()),
(5, 5, 3, 'foundation', 2, NOW(), NOW()),
(6, 6, 3, 'foundation', 1, NOW(), NOW()),
(7, 7, 3, 'foundation', 3, NOW(), NOW());

-- ----------------------------
-- 9. user_permissions (FK user_id, permission_id, foundation_id)
-- ----------------------------
INSERT INTO `user_permissions` (`id`, `user_id`, `permission_id`, `foundation_id`, `created_at`) VALUES
(1, 2, 1, 2, NOW()),
(2, 3, 4, 1, NOW());

-- ----------------------------
-- 10. menus (FK foundation_id -> foundations)
-- ----------------------------
INSERT INTO `menus` (`id`, `key`, `label`, `foundation_id`, `href`, `icon`, `parent_id`, `sort_order`, `menu_context`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 'dashboard', 'Dashboard', 1, '/dashboard', 'dashboard-icon', NULL, 1, 'main', 1, NOW(), NOW()),
(2, 'students', 'Siswa', 1, '/students', 'users-icon', NULL, 2, 'main', 1, NOW(), NOW()),
(3, 'teachers', 'Guru', 1, '/teachers', 'teacher-icon', NULL, 3, 'main', 1, NOW(), NOW()),
(4, 'academic', 'Akademik', 1, '/academic', 'book-icon', NULL, 4, 'main', 1, NOW(), NOW()),
(5, 'library', 'Perpustakaan', 1, '/library', 'library-icon', NULL, 5, 'main', 1, NOW(), NOW()),
(6, 'finance', 'Keuangan', 1, '/finance', 'money-icon', NULL, 6, 'main', 1, NOW(), NOW()),
(7, 'settings', 'Pengaturan', 1, '/settings', 'gear-icon', NULL, 7, 'main', 1, NOW(), NOW()),
(8, 'students_list', 'Daftar Siswa', 1, '/students/list', NULL, 2, 1, 'sub', 1, NOW(), NOW()),
(9, 'students_enrollment', 'Pendaftaran', 1, '/students/enrollment', NULL, 2, 2, 'sub', 1, NOW(), NOW());

-- ----------------------------
-- 11. menu_permissions (FK menu_id, permission_id) - no explicit FK but logical
-- ----------------------------
INSERT INTO `menu_permissions` (`menu_id`, `permission_id`) VALUES
(1, 1),
(2, 2),
(2, 7),
(3, 3),
(4, 4),
(5, 5),
(6, 6);

-- ----------------------------
-- 12. menu_roles (FK menu_id, role_id)
-- ----------------------------
INSERT INTO `menu_roles` (`menu_id`, `role_id`) VALUES
(1, 1), (1, 2), (1, 3), (1, 6),
(2, 1), (2, 2), (2, 6),
(3, 1), (3, 2),
(4, 1), (4, 2), (4, 3),
(5, 1), (5, 2),
(6, 1), (6, 2),
(7, 1);

-- ----------------------------
-- 13. unit_types (FK foundation_id)
-- ----------------------------
INSERT INTO `unit_types` (`id`, `foundation_id`, `name`, `created_at`, `updated_at`) VALUES
(1, 1, 'TK', NOW(), NOW()),
(2, 1, 'SD', NOW(), NOW()),
(3, 1, 'SMP', NOW(), NOW()),
(4, 1, 'SMA', NOW(), NOW());

-- ----------------------------
-- 14. levels (FK foundation_id)
-- ----------------------------
INSERT INTO `levels` (`id`, `foundation_id`, `name`, `created_at`, `updated_at`) VALUES
(1, 1, 'Level 1', NOW(), NOW()),
(2, 1, 'Level 2', NOW(), NOW()),
(3, 1, 'Level 3', NOW(), NOW());

-- ----------------------------
-- 15. units (FK foundation_id, level_id, parent_id)
-- ----------------------------
INSERT INTO `units` (`id`, `name`, `foundation_id`, `unit_type_id`, `class_level_id`, `level_id`, `parent_id`, `created_at`, `updated_at`) VALUES
(1, 'SD Nusantara Jakarta', 1, '2', 1, 1, 1, NOW(), NOW()),
(2, 'SMP Nusantara Jakarta', 1, '3', 2, 2, 1, NOW(), NOW()),
(3, 'SMA Nusantara Jakarta', 1, '4', 3, 3, 1, NOW(), NOW()),
(4, 'SD Nusantara Bandung', 2, '5', 1, 1, 2, NOW(), NOW()),
(5, 'SMP Nusantara Bandung', 2, '6', 2, 2, 2, NOW(), NOW()),
(6, 'SD Nusantara Surabaya', 3, '5', 1, 1, 3, NOW(), NOW());

-- ----------------------------
-- 16. departments (FK foundation_id)
-- ----------------------------
INSERT INTO `departments` (`id`, `name`, `foundation_id`, `created_at`, `updated_at`) VALUES
(1, 'Matematika', 1, NOW(), NOW()),
(2, 'Bahasa Indonesia', 1, NOW(), NOW()),
(3, 'IPA', 1, NOW(), NOW()),
(4, 'IPS', 1, NOW(), NOW()),
(5, 'Olahraga', 1, NOW(), NOW()),
(6, 'Matematika', 2, NOW(), NOW());

-- ----------------------------
-- 17. positions (FK foundation_id)
-- ----------------------------
INSERT INTO `positions` (`id`, `foundation_id`, `name`, `created_at`, `updated_at`) VALUES
(1, 1, 'Kepala Sekolah', NOW(), NOW()),
(2, 1, 'Wakil Kepala Sekolah', NOW(), NOW()),
(3, 1, 'Guru', NOW(), NOW()),
(4, 1, 'Staf Administrasi', NOW(), NOW()),
(5, 1, 'BK', NOW(), NOW());

-- ----------------------------
-- 18. academic_calendars (no FK)
-- ----------------------------
INSERT INTO `academic_calendars` (`id`, `name`, `parent_id`, `start_period`, `end_period`, `created_at`, `updated_at`) VALUES
(1, 'Tahun Ajaran 2025/2026', NULL, '2025-07-01', '2026-06-30', NOW(), NOW()),
(2, 'Semester Ganjil 2025/2026', 1, '2025-07-01', '2025-12-31', NOW(), NOW()),
(3, 'Semester Genap 2025/2026', 1, '2026-01-01', '2026-06-30', NOW(), NOW());

-- ----------------------------
-- 19. academic_years (FK foundation_id)
-- ----------------------------
INSERT INTO `academic_years` (`id`, `foundation_id`, `name`, `start_date`, `end_date`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 1, '2024/2025', '2024-07-01', '2025-06-30', 0, NOW(), NOW()),
(2, 1, '2025/2026', '2025-07-01', '2026-06-30', 1, NOW(), NOW()),
(3, 2, '2025/2026', '2025-07-01', '2026-06-30', 1, NOW(), NOW());

-- ----------------------------
-- 20. semesters (FK foundation_id, unit_id, academic_calendar_id)
-- ----------------------------
INSERT INTO `semesters` (`id`, `foundation_id`, `unit_id`, `academic_calendar_id`, `name`, `year`, `semester_number`, `start_date`, `end_date`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 2, 'Ganjil 2025/2026', 2025, 1, '2025-07-01', '2025-12-31', 1, NOW(), NOW()),
(2, 1, 1, 3, 'Genap 2025/2026', 2026, 2, '2026-01-01', '2026-06-30', 0, NOW(), NOW()),
(3, 1, 2, 2, 'Ganjil 2025/2026', 2025, 1, '2025-07-01', '2025-12-31', 1, NOW(), NOW()),
(4, 2, 4, 2, 'Ganjil 2025/2026', 2025, 1, '2025-07-01', '2025-12-31', 1, NOW(), NOW());

-- ----------------------------
-- 21. settings (FK foundation_id, unit_id, academic_year_id)
-- ----------------------------
INSERT INTO `settings` (`id`, `name`, `foundation_id`, `unit_id`, `academic_year_id`, `start_date`, `end_date`, `created_at`, `is_active`, `updated_at`) VALUES
(1, 'Pengaturan SD Jakarta', 1, 1, 2, '2025-07-01', '2026-06-30', NOW(), 1, NOW()),
(2, 'Pengaturan SMP Jakarta', 1, 2, 2, '2025-07-01', '2026-06-30', NOW(), 1, NOW()),
(3, 'Pengaturan SD Bandung', 2, 4, 3, '2025-07-01', '2026-06-30', NOW(), 1, NOW());

-- ----------------------------
-- 22. holidays (FK foundation_id)
-- ----------------------------
INSERT INTO `holidays` (`id`, `foundation_id`, `name`, `created_at`, `updated_at`) VALUES
(1, 1, 'Hari Kemerdekaan RI', NOW(), NOW()),
(2, 1, 'Hari Raya Idul Fitri', NOW(), NOW()),
(3, 1, 'Hari Natal', NOW(), NOW()),
(4, 2, 'Hari Kemerdekaan RI', NOW(), NOW());

-- ----------------------------
-- 23. time_slots (FK foundation_id)
-- ----------------------------
INSERT INTO `time_slots` (`id`, `foundation_id`, `name`, `day_of_week`, `start_time`, `end_time`, `slot_type`, `order`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 1, 'Senin Jam 1', 1, '07:00:00', '07:45:00', 'lesson', 1, 1, NOW(), NOW()),
(2, 1, 'Senin Jam 2', 1, '07:45:00', '08:30:00', 'lesson', 2, 1, NOW(), NOW()),
(3, 1, 'Senin Istirahat', 1, '08:30:00', '09:00:00', 'break', 3, 1, NOW(), NOW()),
(4, 1, 'Senin Jam 3', 1, '09:00:00', '09:45:00', 'lesson', 4, 1, NOW(), NOW()),
(5, 1, 'Selasa Jam 1', 2, '07:00:00', '07:45:00', 'lesson', 1, 1, NOW(), NOW()),
(6, 1, 'Selasa Jam 2', 2, '07:45:00', '08:30:00', 'lesson', 2, 1, NOW(), NOW()),
(7, 2, 'Senin Jam 1', 1, '07:00:00', '07:45:00', 'lesson', 1, 1, NOW(), NOW());

-- ----------------------------
-- 24. subjects (FK foundation_id)
-- ----------------------------
INSERT INTO `subjects` (`id`, `foundation_id`, `code`, `name`, `description`, `credit_hours`, `created_at`, `updated_at`) VALUES
(1, 1, 'MTK', 'Matematika', 'Mata pelajaran Matematika', 4, NOW(), NOW()),
(2, 1, 'BIN', 'Bahasa Indonesia', 'Mata pelajaran Bahasa Indonesia', 4, NOW(), NOW()),
(3, 1, 'IPA', 'Ilmu Pengetahuan Alam', 'Mata pelajaran IPA', 4, NOW(), NOW()),
(4, 1, 'IPS', 'Ilmu Pengetahuan Sosial', 'Mata pelajaran IPS', 3, NOW(), NOW()),
(5, 1, 'PJOK', 'Pendidikan Jasmani', 'Mata pelajaran Olahraga', 2, NOW(), NOW()),
(6, 2, 'MTK', 'Matematika', 'Mata pelajaran Matematika', 4, NOW(), NOW());

-- ----------------------------
-- 25. class_levels (FK foundation_id)
-- ----------------------------
INSERT INTO `class_levels` (`id`, `foundation_id`, `name`, `level_id`, `created_at`, `updated_at`) VALUES
(1, 1, 'Kelas 1', 1, NOW(), NOW()),
(2, 1, 'Kelas 2', 1, NOW(), NOW()),
(3, 1, 'Kelas 3', 1, NOW(), NOW()),
(4, 1, 'Kelas 7', 2, NOW(), NOW()),
(5, 1, 'Kelas 8', 2, NOW(), NOW()),
(6, 2, 'Kelas 1', 1, NOW(), NOW());

-- ----------------------------
-- 26. classes (FK foundation_id)
-- ----------------------------
INSERT INTO `classes` (`id`, `foundation_id`, `name`, `class_level_id`, `created_at`, `updated_at`) VALUES
(1, 1, '1A', 1, NOW(), NOW()),
(2, 1, '1B', 1, NOW(), NOW()),
(3, 1, '2A', 2, NOW(), NOW()),
(4, 1, '7A', 4, NOW(), NOW()),
(5, 2, '1A', 6, NOW(), NOW());

-- ----------------------------
-- 27. class_subjects (FK foundation_id, class_id, subject_id, semester_id)
-- ----------------------------
INSERT INTO `class_subjects` (`id`, `foundation_id`, `class_id`, `subject_id`, `semester_id`, `teacher_id`, `credit_hours`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 1, NULL, 4, NOW(), NOW()),
(2, 1, 1, 2, 1, NULL, 4, NOW(), NOW()),
(3, 1, 1, 3, 1, NULL, 4, NOW(), NOW()),
(4, 1, 2, 1, 1, NULL, 4, NOW(), NOW()),
(5, 1, 4, 1, 3, NULL, 4, NOW(), NOW());

-- ----------------------------
-- 28. classrooms (FK academic_year_id)
-- ----------------------------
INSERT INTO `classrooms` (`id`, `academic_year_id`, `grade_level`, `name`, `homeroom_teacher_id`, `capacity`, `created_at`, `updated_at`) VALUES
(1, 2, 1, '1A', NULL, 30, NOW(), NOW()),
(2, 2, 1, '1B', NULL, 30, NOW(), NOW()),
(3, 2, 2, '2A', NULL, 30, NOW(), NOW()),
(4, 2, 7, '7A', NULL, 35, NOW(), NOW()),
(5, 3, 1, '1A', NULL, 28, NOW(), NOW());

-- ----------------------------
-- 29. room_types (no FK)
-- ----------------------------
INSERT INTO `room_types` (`id`, `name`, `created_at`, `updated_at`) VALUES
(1, 'Kelas', NOW(), NOW()),
(2, 'Laboratorium', NOW(), NOW()),
(3, 'Perpustakaan', NOW(), NOW()),
(4, 'Aula', NOW(), NOW()),
(5, 'Lapangan', NOW(), NOW());

-- ----------------------------
-- 30. facilities (no FK in file, but referenced by room_facilities)
-- ----------------------------
-- NOTE: tabel `facilities` tidak ada di dump, tapi direferensikan.
-- Jika Anda punya tabelnya, uncomment dan sesuaikan.
-- INSERT INTO `facilities` (`id`, `name`, `created_at`, `updated_at`) VALUES
-- (1, 'Proyektor', NOW(), NOW()),
-- (2, 'Whiteboard', NOW(), NOW()),
-- (3, 'AC', NOW(), NOW());

-- ----------------------------
-- 31. rooms (FK unit_id)
-- ----------------------------
INSERT INTO `rooms` (`id`, `unit_id`, `name`, `foundation_id`, `room_type_id`, `capacity`, `is_available`, `created_at`, `updated_at`) VALUES
(1, 1, 'Ruang 1A', 1, 1, 30, 1, NOW(), NOW()),
(2, 1, 'Ruang 1B', 1, 1, 30, 1, NOW(), NOW()),
(3, 2, 'Ruang 7A', 1, 1, 35, 1, NOW(), NOW()),
(4, 1, 'Lab IPA', 1, 2, 25, 1, NOW(), NOW()),
(5, 4, 'Ruang 1A Bandung', 2, 1, 28, 1, NOW(), NOW());

-- ----------------------------
-- 32. room_facilities (FK room_id, facility_id) - skip if facilities table absent
-- ----------------------------
-- INSERT INTO `room_facilities` (`id`, `room_id`, `facility_id`, `foundation_id`, `qty`, `created_at`, `updated_at`) VALUES
-- (1, 1, 1, 1, 1, NOW(), NOW()),
-- (2, 1, 2, 1, 1, NOW(), NOW()),
-- (3, 4, 1, 1, 1, NOW(), NOW());

-- ----------------------------
-- 33. teachers (FK user_id, teacher_assignment_id) - teacher_assignment_id NULL dulu
-- ----------------------------
INSERT INTO `teachers` (`id`, `user_id`, `name`, `foundation_id`, `unit_id`, `nik`, `employee_number`, `specialization`, `qualification`, `teacher_assignment_id`, `hire_date`, `end_date`, `salary`, `employment_status`, `created_at`, `updated_at`) VALUES
(1, 3, 'Budi Santoso', 1, 1, '3171010101010001', 'TCH-001', 'Matematika', 'S1 Pendidikan Matematika', NULL, '2020-07-01', NULL, '5000000', 'permanent', NOW(), NOW()),
(2, 4, 'Siti Aminah', 1, 1, '3171010101010002', 'TCH-002', 'Bahasa Indonesia', 'S1 Bahasa Indonesia', NULL, '2021-07-01', NULL, '4500000', 'permanent', NOW(), NOW()),
(3, 5, 'Ahmad Fauzi', 2, 4, '3273010101010003', 'TCH-003', 'IPA', 'S1 Pendidikan IPA', NULL, '2022-07-01', NULL, '4200000', 'contract', NOW(), NOW()),
(4, 6, 'Dewi Lestari', 1, 2, '3171010101010004', 'TCH-004', 'IPS', 'S1 Pendidikan IPS', NULL, '2019-07-01', NULL, '4800000', 'permanent', NOW(), NOW()),
(5, 7, 'Rudi Hartono', 3, 6, '3578010101010005', 'TCH-005', 'Olahraga', 'S1 PJOK', NULL, '2023-07-01', NULL, '4000000', 'freelance', NOW(), NOW());

-- ----------------------------
-- 34. teacher_assignments (FK teacher_id, unit_id, academic_year_id, department_id)
-- ----------------------------
INSERT INTO `teacher_assignments` (`id`, `teacher_id`, `unit_id`, `academic_year_id`, `employment_status`, `employment_type`, `position`, `position_level`, `department_id`, `teaching_hours_per_week`, `max_teaching_hours`, `assignment_start_date`, `assignment_end_date`, `is_active`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 2, 'permanent', 'full_time', 'Guru Matematika', 'Senior', 1, 20, 24, '2025-07-01', NULL, 1, 'Guru tetap', NOW(), NOW()),
(2, 2, 1, 2, 'permanent', 'full_time', 'Guru Bahasa', 'Senior', 2, 18, 24, '2025-07-01', NULL, 1, NULL, NOW(), NOW()),
(3, 3, 4, 3, 'contract', 'full_time', 'Guru IPA', 'Junior', 6, 16, 24, '2025-07-01', NULL, 1, NULL, NOW(), NOW()),
(4, 4, 2, 2, 'permanent', 'full_time', 'Guru IPS', 'Senior', 4, 18, 24, '2025-07-01', NULL, 1, NULL, NOW(), NOW()),
(5, 5, 6, 2, 'freelance', 'part_time', 'Guru Olahraga', 'Junior', 5, 8, 12, '2025-07-01', NULL, 1, NULL, NOW(), NOW());

-- Update teachers.teacher_assignment_id
UPDATE `teachers` SET `teacher_assignment_id` = 1 WHERE `id` = 1;
UPDATE `teachers` SET `teacher_assignment_id` = 2 WHERE `id` = 2;
UPDATE `teachers` SET `teacher_assignment_id` = 3 WHERE `id` = 3;
UPDATE `teachers` SET `teacher_assignment_id` = 4 WHERE `id` = 4;
UPDATE `teachers` SET `teacher_assignment_id` = 5 WHERE `id` = 5;

-- ----------------------------
-- 35. teacher_subjects (FK teacher_assignment_id, subject_id, classroom_id, academic_year_id, semester_id)
-- ----------------------------
INSERT INTO `teacher_subjects` (`id`, `teacher_assignment_id`, `subject_id`, `classroom_id`, `academic_year_id`, `semester_id`, `hours_per_week`, `is_active`, `assigned_at`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 2, 1, 4, 1, '2025-07-01', NOW(), NOW()),
(2, 1, 1, 3, 2, 1, 4, 1, '2025-07-01', NOW(), NOW()),
(3, 2, 2, 1, 2, 1, 4, 1, '2025-07-01', NOW(), NOW()),
(4, 3, 3, 5, 3, 4, 4, 1, '2025-07-01', NOW(), NOW()),
(5, 4, 4, 4, 2, 3, 3, 1, '2025-07-01', NOW(), NOW()),
(6, 5, 5, 2, 2, 1, 2, 1, '2025-07-01', NOW(), NOW());

-- ----------------------------
-- 36. homeroom_teachers (FK teacher_assignment_id, classroom_id, academic_year_id, semester_id)
-- ----------------------------
INSERT INTO `homeroom_teachers` (`id`, `teacher_assignment_id`, `classroom_id`, `academic_year_id`, `semester_id`, `is_active`, `assigned_at`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 2, 1, 1, '2025-07-01', NOW(), NOW()),
(2, 2, 2, 2, 1, 1, '2025-07-01', NOW(), NOW()),
(3, 3, 5, 3, 4, 1, '2025-07-01', NOW(), NOW());

-- ----------------------------
-- 37. salary_grades (FK foundation_id)
-- ----------------------------
INSERT INTO `salary_grades` (`id`, `foundation_id`, `name`, `code`, `education_level`, `min_years_experience`, `base_salary`, `created_at`, `updated_at`) VALUES
(1, 1, 'Golongan I', 'SG-01', 'S1', 0, 4000000.00, NOW(), NOW()),
(2, 1, 'Golongan II', 'SG-02', 'S1', 3, 5000000.00, NOW(), NOW()),
(3, 1, 'Golongan III', 'SG-03', 'S2', 5, 6500000.00, NOW(), NOW()),
(4, 2, 'Golongan I', 'SG-01-BDG', 'S1', 0, 3800000.00, NOW(), NOW());

-- ----------------------------
-- 38. teacher_salaries (FK teacher_assignment_id, salary_grade_id)
-- ----------------------------
INSERT INTO `teacher_salaries` (`id`, `teacher_assignment_id`, `salary_grade_id`, `base_salary`, `position_allowance`, `teaching_allowance`, `certification_allowance`, `performance_allowance`, `transport_allowance`, `meal_allowance`, `other_allowances`, `tax_deduction`, `insurance_deduction`, `loan_deduction`, `other_deductions`, `gross_salary`, `net_salary`, `effective_date`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 2, 5000000.00, 500000.00, 1000000.00, 750000.00, 300000.00, 400000.00, 300000.00, 0.00, 250000.00, 100000.00, 0.00, 0.00, 8250000.00, 7900000.00, '2025-07-01', NULL, NOW(), NOW()),
(2, 2, 2, 5000000.00, 0.00, 900000.00, 750000.00, 250000.00, 400000.00, 300000.00, 0.00, 250000.00, 100000.00, 0.00, 0.00, 7600000.00, 7250000.00, '2025-07-01', NULL, NOW(), NOW()),
(3, 3, 1, 4000000.00, 0.00, 800000.00, 0.00, 200000.00, 350000.00, 300000.00, 0.00, 150000.00, 100000.00, 0.00, 0.00, 5650000.00, 5400000.00, '2025-07-01', NULL, NOW(), NOW()),
(4, 4, 3, 6500000.00, 500000.00, 1000000.00, 1000000.00, 400000.00, 400000.00, 300000.00, 0.00, 300000.00, 100000.00, 0.00, 0.00, 9600000.00, 9200000.00, '2025-07-01', NULL, NOW(), NOW()),
(5, 5, 1, 4000000.00, 0.00, 400000.00, 0.00, 100000.00, 200000.00, 200000.00, 0.00, 100000.00, 50000.00, 0.00, 0.00, 4900000.00, 4750000.00, '2025-07-01', NULL, NOW(), NOW());

-- ----------------------------
-- 39. salary_payments (FK teacher_salary_id)
-- ----------------------------
INSERT INTO `salary_payments` (`id`, `teacher_salary_id`, `payment_period_month`, `payment_period_year`, `base_salary`, `total_allowances`, `total_deductions`, `gross_salary`, `net_salary`, `working_days`, `present_days`, `absent_days`, `late_days`, `bonus`, `penalty`, `payment_status`, `payment_date`, `payment_method`, `approved_by`, `approved_at`, `paid_by`, `paid_at`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 7, 2025, 5000000.00, 3250000.00, 350000.00, 8250000.00, 7900000.00, 22, 21, 1, 0, 0.00, 0.00, 'paid', '2025-08-01', 'transfer', 1, '2025-07-31 10:00:00', 1, '2025-08-01 09:00:00', NULL, NOW(), NOW()),
(2, 2, 7, 2025, 5000000.00, 2600000.00, 350000.00, 7600000.00, 7250000.00, 22, 22, 0, 0, 0.00, 0.00, 'paid', '2025-08-01', 'transfer', 1, '2025-07-31 10:00:00', 1, '2025-08-01 09:00:00', NULL, NOW(), NOW()),
(3, 3, 7, 2025, 4000000.00, 1650000.00, 250000.00, 5650000.00, 5400000.00, 22, 20, 2, 1, 0.00, 0.00, 'paid', '2025-08-01', 'transfer', 1, '2025-07-31 10:00:00', 1, '2025-08-01 09:00:00', NULL, NOW(), NOW()),
(4, 4, 7, 2025, 6500000.00, 3100000.00, 400000.00, 9600000.00, 9200000.00, 22, 22, 0, 0, 0.00, 0.00, 'paid', '2025-08-01', 'transfer', 1, '2025-07-31 10:00:00', 1, '2025-08-01 09:00:00', NULL, NOW(), NOW()),
(5, 5, 7, 2025, 4000000.00, 900000.00, 150000.00, 4900000.00, 4750000.00, 22, 18, 4, 0, 0.00, 0.00, 'pending', NULL, NULL, NULL, NULL, NULL, NULL, NULL, NOW(), NOW());

-- ----------------------------
-- 40. students (FK user_id)
-- ----------------------------
INSERT INTO `students` (`id`, `user_id`, `name`, `foundation_id`, `unit_id`, `student_number`, `class_id`, `parent_name`, `parent_phone`, `enrollment_date`, `graduation_date`, `created_at`, `updated_at`) VALUES
(1, 3, 'Andi Pratama', 1, 1, 'STD-2025-001', 1, 'Budi Santoso', '081234567890', '2025-07-15 00:00:00', NULL, NOW(), NOW()),
(2, 4, 'Rina Wulandari', 1, 1, 'STD-2025-002', 1, 'Siti Aminah', '081234567891', '2025-07-15 00:00:00', NULL, NOW(), NOW()),
(3, 5, 'Doni Saputra', 1, 1, 'STD-2025-003', 2, 'Ahmad Fauzi', '081234567892', '2025-07-15 00:00:00', NULL, NOW(), NOW()),
(4, 6, 'Maya Sari', 1, 2, 'STD-2025-004', 4, 'Dewi Lestari', '081234567893', '2025-07-15 00:00:00', NULL, NOW(), NOW()),
(5, 7, 'Fajar Nugroho', 2, 4, 'STD-2025-005', 5, 'Rudi Hartono', '081234567894', '2025-07-15 00:00:00', NULL, NOW(), NOW());

-- ----------------------------
-- 41. student_enrollments (FK student_id, class_id, academic_year_id)
-- ----------------------------
INSERT INTO `student_enrollments` (`id`, `student_id`, `class_id`, `academic_year_id`, `enrollment_date`, `status`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 2, '2025-07-15', 'active', NOW(), NOW()),
(2, 2, 1, 2, '2025-07-15', 'active', NOW(), NOW()),
(3, 3, 2, 2, '2025-07-15', 'active', NOW(), NOW()),
(4, 4, 4, 2, '2025-07-15', 'active', NOW(), NOW()),
(5, 5, 5, 3, '2025-07-15', 'active', NOW(), NOW());

-- ----------------------------
-- 42. guardians (FK foundation_id, user_id)
-- ----------------------------
INSERT INTO `guardians` (`id`, `foundation_id`, `user_id`, `name`, `cellphone`, `salary`, `address`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 'Budi Santoso (Wali)', '081234567890', '8000000', 'Jl. Merdeka No. 10', NOW(), NOW()),
(2, 1, 2, 'Siti Aminah (Wali)', '081234567891', '7000000', 'Jl. Merdeka No. 11', NOW(), NOW()),
(3, 1, 3, 'Ahmad Fauzi (Wali)', '081234567892', '6500000', 'Jl. Merdeka No. 12', NOW(), NOW());

-- ----------------------------
-- 43. applicants (FK foundation_id)
-- ----------------------------
INSERT INTO `applicants` (`id`, `foundation_id`, `date_in`, `name`, `birth_place`, `birth_date`, `gender`, `status`, `email`, `phone`, `address`, `created_at`, `updated_at`) VALUES
(1, 1, '2025-06-01', 'Calon Siswa A', 'Jakarta', '2018-01-01', 'male', 'active', 'calon.a@email.com', '081111111111', 'Jl. Calon No. 1', NOW(), NOW()),
(2, 1, '2025-06-02', 'Calon Siswa B', 'Bandung', '2018-02-02', 'female', 'active', 'calon.b@email.com', '082222222222', 'Jl. Calon No. 2', NOW(), NOW()),
(3, 2, '2025-06-03', 'Calon Siswa C', 'Surabaya', '2018-03-03', 'male', 'transferred', 'calon.c@email.com', '083333333333', 'Jl. Calon No. 3', NOW(), NOW());

-- ----------------------------
-- 44. attendances (FK student_id, foundation_id, class_subject_id)
-- ----------------------------
INSERT INTO `attendances` (`id`, `student_id`, `foundation_id`, `class_subject_id`, `date`, `status`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, '2025-07-21', 'active', 'Hadir', NOW(), NOW()),
(2, 1, 1, 2, '2025-07-21', 'active', 'Hadir', NOW(), NOW()),
(3, 2, 1, 1, '2025-07-21', 'active', 'Hadir', NOW(), NOW()),
(4, 3, 1, 2, '2025-07-21', 'active', 'Hadir', NOW(), NOW()),
(5, 4, 1, 5, '2025-07-21', 'active', 'Hadir', NOW(), NOW());

-- ----------------------------
-- 45. grades (FK student_id, class_subject_id, semester_id)
-- ----------------------------
INSERT INTO `grades` (`id`, `student_id`, `class_subject_id`, `semester_id`, `attendance_score`, `assignment_score`, `quiz_score`, `midterm_score`, `final_score`, `final_grade`, `grade_letter`, `predicate`, `teacher_notes`, `is_finalized`, `finalized_at`, `finalized_by`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 90.00, 85.00, 80.00, 88.00, 92.00, 87.50, 'A', 'Sangat Baik', 'Bagus', 1, NOW(), 1, NOW(), NOW()),
(2, 2, 1, 1, 88.00, 84.00, 82.00, 85.00, 90.00, 85.80, 'A', 'Sangat Baik', 'Bagus', 1, NOW(), 1, NOW(), NOW()),
(3, 3, 2, 1, 80.00, 75.00, 70.00, 78.00, 82.00, 76.50, 'B', 'Baik', 'Perlu peningkatan', 1, NOW(), 1, NOW(), NOW()),
(4, 4, 5, 3, 85.00, 80.00, 78.00, 82.00, 88.00, 82.30, 'B', 'Baik', 'Bagus', 1, NOW(), 1, NOW(), NOW()),
(5, 5, 5, 4, 75.00, 70.00, 65.00, 72.00, 78.00, 71.50, 'C', 'Cukup', 'Perlu peningkatan', 0, NULL, NULL, NOW(), NOW());

-- ----------------------------
-- 46. character_traits (FK foundation_id)
-- ----------------------------
INSERT INTO `character_traits` (`id`, `foundation_id`, `name`, `description`, `created_at`, `updated_at`) VALUES
(1, 1, 'Kejujuran', 'Sikap jujur dalam berkata dan bertindak', NOW(), NOW()),
(2, 1, 'Kedisiplinan', 'Ketaatan terhadap aturan', NOW(), NOW()),
(3, 1, 'Tanggung Jawab', 'Kesediaan menanggung akibat perbuatan', NOW(), NOW()),
(4, 2, 'Kejujuran', 'Sikap jujur', NOW(), NOW());

-- ----------------------------
-- 47. character_assessments (FK foundation_id, student_id, semester_id, character_trait_id)
-- ----------------------------
INSERT INTO `character_assessments` (`id`, `foundation_id`, `student_id`, `semester_id`, `character_trait_id`, `grade`, `notes`, `assessed_by`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 1, 'A', 'Sangat jujur', 1, NOW(), NOW()),
(2, 1, 1, 1, 2, 'B', 'Cukup disiplin', 1, NOW(), NOW()),
(3, 1, 2, 1, 1, 'A', 'Sangat jujur', 1, NOW(), NOW()),
(4, 1, 3, 1, 3, 'B', 'Bertanggung jawab', 1, NOW(), NOW()),
(5, 1, 4, 3, 1, 'A', 'Jujur', 1, NOW(), NOW());

-- ----------------------------
-- 48. extracurricular_activities (FK foundation_id)
-- ----------------------------
INSERT INTO `extracurricular_activities` (`id`, `foundation_id`, `name`, `description`, `created_at`, `updated_at`) VALUES
(1, 1, 'Pramuka', 'Kegiatan kepramukaan', NOW(), NOW()),
(2, 1, 'Basket', 'Ekstrakurikuler basket', NOW(), NOW()),
(3, 1, 'Paduan Suara', 'Ekstrakurikuler seni suara', NOW(), NOW()),
(4, 2, 'Futsal', 'Ekstrakurikuler futsal', NOW(), NOW());

-- ----------------------------
-- 49. extracurricular_enrollments (FK foundation_id, student_id, extracurricular_id, semester_id)
-- ----------------------------
INSERT INTO `extracurricular_enrollments` (`id`, `foundation_id`, `student_id`, `extracurricular_id`, `semester_id`, `grade`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 1, 'A', 'Aktif', NOW(), NOW()),
(2, 1, 2, 2, 1, 'B', 'Aktif', NOW(), NOW()),
(3, 1, 3, 1, 1, 'A', 'Aktif', NOW(), NOW()),
(4, 1, 4, 3, 3, 'B', 'Aktif', NOW(), NOW()),
(5, 2, 5, 4, 4, 'A', 'Aktif', NOW(), NOW());

-- ----------------------------
-- 50. courses (no FK)
-- ----------------------------
INSERT INTO `courses` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'CRS-MTK', 'Matematika Dasar', 'Kursus matematika dasar', NULL, NOW(), NOW()),
(2, 'CRS-BIN', 'Bahasa Indonesia', 'Kursus bahasa Indonesia', NULL, NOW(), NOW()),
(3, 'CRS-IPA', 'IPA Terpadu', 'Kursus IPA', NULL, NOW(), NOW());

-- ----------------------------
-- 51. invoices (no FK)
-- ----------------------------
INSERT INTO `invoices` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'INV-SPP', 'SPP Bulanan', 'Tagihan SPP', NULL, NOW(), NOW()),
(2, 'INV-UKT', 'Uang Kegiatan', 'Tagihan uang kegiatan', NULL, NOW(), NOW());

-- ----------------------------
-- 52. payments (FK foundation_id)
-- ----------------------------
INSERT INTO `payments` (`id`, `foundation_id`, `name`, `created_at`, `updated_at`) VALUES
(1, 1, 'Transfer Bank', NOW(), NOW()),
(2, 1, 'Tunai', NOW(), NOW()),
(3, 1, 'QRIS', NOW(), NOW()),
(4, 2, 'Transfer Banks', NOW(), NOW());

-- ----------------------------
-- 53. registrations (FK foundation_id)
-- ----------------------------
INSERT INTO `registrations` (`id`, `code`, `foundation_id`, `name`, `address`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'REG-2025-001', 1, 'Pendaftaran Siswa Baru 2025/2026', 'Jl. Merdeka No. 1', NULL, NOW(), NOW()),
(2, 'REG-2025-002', 2, 'Pendaftaran Siswa Baru 2025/2026 Cabang', 'Jl. Asia Afrika No. 10', NULL, NOW(), NOW());

-- ----------------------------
-- 54. regulations (no FK)
-- ----------------------------
INSERT INTO `regulations` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'REG-KEHADIRAN', 'Regulasi Kehadiran', 'Aturan kehadiran siswa', NULL, NOW(), NOW()),
(2, 'REG-PENILAIAN', 'Regulasi Penilaian', 'Aturan penilaian', NULL, NOW(), NOW()),
(3, 'REG-SPP', 'Regulasi SPP', 'Aturan pembayaran SPP', NULL, NOW(), NOW());

-- ----------------------------
-- 55. foundation_regulations (FK foundation_id, regulation_id)
-- ----------------------------
INSERT INTO `foundation_regulations` (`id`, `foundation_id`, `regulation_id`, `is_active`, `config`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, NULL, NOW(), NOW()),
(2, 1, 2, 1, NULL, NOW(), NOW()),
(3, 2, 1, 1, NULL, NOW(), NOW()),
(4, 1, 3, 1, NULL, NOW(), NOW());

-- ----------------------------
-- 56. notifications (FK user_id)
-- ----------------------------
INSERT INTO `notifications` (`id`, `user_id`, `title`, `message`, `icon`, `link`, `was_read`, `created_at`, `updated_at`) VALUES
(1, 1, 'Selamat Datang', 'Selamat datang di sistem', 'welcome-icon', '/dashboard', 0, NOW(), NOW()),
(2, 1, 'Pengumuman', 'Rapat guru besok', 'announce-icon', '/announcements', 0, NOW(), NOW()),
(3, 2, 'Tugas Baru', 'Anda mendapat tugas baru', 'task-icon', '/tasks', 0, NOW(), NOW());

-- ----------------------------
-- 57. employees (FK user_id, foundation_id, unit_id)
-- ----------------------------
INSERT INTO `employees` (`id`, `name`, `user_id`, `foundation_id`, `unit_id`, `employee_number`, `nik`, `position_id`, `department_Id`, `employment_type`, `hire_date`, `end_date`, `salary`, `specialization`, `qualification`, `created_at`, `updated_at`) VALUES
(1, 'Super Admin', 1, 1, 1, 'EMP-001', '3171010101010001', 1, 1, 'permanent', '2018-01-01', NULL, '10000000', 'Administrasi', 'S2 Manajemen', NOW(), NOW()),
(2, 'Admin Bandung', 2, 2, 4, 'EMP-002', '3273010101010002', 2, 6, 'permanent', '2019-01-01', NULL, '8500000', 'Administrasi', 'S1 Manajemen', NOW(), NOW()),
(3, 'Budi Santoso (Staff)', 3, 1, 1, 'EMP-003', '3171010101010003', 3, 1, 'permanent', '2020-07-01', NULL, '5000000', 'Matematika', 'S1', NOW(), NOW()),
(4, 'Siti Aminah (Staff)', 4, 1, 1, 'EMP-004', '3171010101010004', 3, 2, 'contract', '2021-07-01', NULL, '4500000', 'Bahasa', 'S1', NOW(), NOW()),
(5, 'Ahmad Fauzi (Staff)', 5, 2, 4, 'EMP-005', '3273010101010005', 3, 6, 'daily', '2022-07-01', NULL, '4200000', 'IPA', 'S1', NOW(), NOW());

-- ----------------------------
-- 58. book_categories (FK school_id -> schools)
-- ----------------------------
-- Note: `schools` harus diisi dulu sebelum book_categories.
-- Namun di dump, `schools` muncul setelah `book_categories`.
-- Kita isi `schools` lebih dulu di sini.
INSERT INTO `schools` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'SCH-SD-JKT', 'SD Nusantara Jakarta', 'Sekolah Dasar Jakarta', NULL, NOW(), NOW()),
(2, 'SCH-SMP-JKT', 'SMP Nusantara Jakarta', 'Sekolah Menengah Pertama Jakarta', NULL, NOW(), NOW()),
(3, 'SCH-SD-BDG', 'SD Nusantara Bandung', 'Sekolah Dasar Bandung', NULL, NOW(), NOW());

-- ----------------------------
-- 59. book_categories (FK school_id)
-- ----------------------------
INSERT INTO `book_categories` (`id`, `foundation_id`, `name`, `code`, `description`, `parent_id`, `school_id`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 1, 'Fiksi', 'FIK', 'Buku fiksi', NULL, 1, 1, NOW(), NOW()),
(2, 1, 'Non-Fiksi', 'NFK', 'Buku non-fiksi', NULL, 1, 1, NOW(), NOW()),
(3, 1, 'Pelajaran', 'PLJ', 'Buku pelajaran', NULL, 2, 1, NOW(), NOW()),
(4, 2, 'Fiksi', 'FIK-BDG', 'Buku fiksi', NULL, 3, 1, NOW(), NOW());

-- ----------------------------
-- 60. authors (no FK)
-- ----------------------------
INSERT INTO `authors` (`id`, `full_name`, `biography`, `nationality`, `email`, `is_active`, `created_at`, `updated_at`) VALUES
(1, 'Andrea Hirata', 'Penulis novel Laskar Pelangi', 'Indonesia', 'andrea@email.com', 1, NOW(), NOW()),
(2, 'Pramoedya Ananta Toer', 'Penulis novel Bumi Manusia', 'Indonesia', 'pram@email.com', 1, NOW(), NOW()),
(3, 'Tere Liye', 'Penulis novel Negeri 5 Menara', 'Indonesia', 'tere@email.com', 1, NOW(), NOW()),
(4, 'J.K. Rowling', 'Penulis Harry Potter', 'Inggris', 'jk@email.com', 1, NOW(), NOW());

-- ----------------------------
-- 61. publishers (no FK)
-- ----------------------------
INSERT INTO `publishers` (`id`, `name`, `address`, `city`, `postal_code`, `phone`, `website`, `email`, `created_at`, `updated_at`) VALUES
(1, 'Gramedia Pustaka Utama', 'Jl. Sudirman No. 1', 'Jakarta', '10110', '021-123456', 'www.gramedia.com', 'gramedia@email.com', NOW(), NOW()),
(2, 'Mizan Pustaka', 'Jl. Dipatiukur No. 2', 'Bandung', '40135', '022-765432', 'www.mizan.com', 'mizan@email.com', NOW(), NOW()),
(3, 'Erlangga', 'Jl. Pemuda No. 3', 'Surabaya', '60275', '031-555123', 'www.erlangga.com', 'erlangga@email.com', NOW(), NOW());

-- ----------------------------
-- 62. books (FK foundation_id, author_id, publisher_id, book_category_id, school_id)
-- ----------------------------
INSERT INTO `books` (`id`, `foundation_id`, `isbn`, `title`, `subtitle`, `edition`, `language`, `author_id`, `publisher_id`, `publication_year`, `book_category_id`, `classification_code`, `pages`, `synopsis`, `cover_url`, `school_id`, `rack_location`, `total_stock`, `available_stock`, `price`, `source`, `status`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, '978-979-22-1234-5', 'Laskar Pelangi', NULL, '1', 'Indonesia', 1, 1, 2005, 1, '813', 400, 'Kisah anak-anak Belitung', NULL, 1, 'Rak A1', 10, 8, 85000, 'Pembelian', 'available', NULL, NOW(), NOW()),
(2, 1, '978-979-22-1234-6', 'Bumi Manusia', NULL, '1', 'Indonesia', 2, 1, 1980, 1, '813', 500, 'Kisah masa kolonial', NULL, 1, 'Rak A2', 5, 5, 95000, 'Pembelian', 'available', NULL, NOW(), NOW()),
(3, 1, '978-979-22-1234-7', 'Negeri 5 Menara', NULL, '1', 'Indonesia', 3, 1, 2009, 1, '813', 350, 'Kisah santri', NULL, 2, 'Rak B1', 7, 6, 75000, 'Pembelian', 'available', NULL, NOW(), NOW()),
(4, 1, '978-979-22-1234-8', 'Harry Potter dan Batu Bertuah', NULL, '1', 'Inggris', 4, 1, 1997, 1, '813', 400, 'Kisah penyihir', NULL, 1, 'Rak A3', 8, 7, 120000, 'Pembelian', 'available', NULL, NOW(), NOW()),
(5, 2, '978-979-22-1234-9', 'Matematika Dasar', NULL, '1', 'Indonesia', NULL, 3, 2020, 4, '510', 200, 'Buku matematika', NULL, 3, 'Rak C1', 20, 20, 60000, 'Pembelian', 'available', NULL, NOW(), NOW());

-- ----------------------------
-- 63. book_copies (FK book_id)
-- ----------------------------
INSERT INTO `book_copies` (`id`, `book_id`, `foundation_id`, `inventory_number`, `barcode`, `rack_code`, `shelf_number`, `condition`, `acquisition_date`, `price`, `status`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 'INV-001', 'BC-001', 'A1', '1', 'good', '2024-01-01', 85000, 'available', NULL, NOW(), NOW()),
(2, 1, 1, 'INV-002', 'BC-002', 'A1', '2', 'good', '2024-01-01', 85000, 'available', NULL, NOW(), NOW()),
(3, 2, 1, 'INV-003', 'BC-003', 'A2', '1', 'good', '2024-01-01', 95000, 'available', NULL, NOW(), NOW()),
(4, 3, 1, 'INV-004', 'BC-004', 'B1', '1', 'good', '2024-01-01', 75000, 'available', NULL, NOW(), NOW()),
(5, 4, 1, 'INV-005', 'BC-005', 'A3', '1', 'good', '2024-01-01', 120000, 'available', NULL, NOW(), NOW());

-- ----------------------------
-- 64. borrowings (FK foundation_id, book_copy_id, school_id)
-- ----------------------------
INSERT INTO `borrowings` (`id`, `foundation_id`, `book_copy_id`, `borrower_id`, `borrower_type`, `school_id`, `borrow_date`, `due_date`, `return_date`, `condition_on_borrow`, `condition_on_return`, `fine_amount`, `fine_paid`, `status`, `notes`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 'student', 1, '2025-07-01', '2025-07-15', '2025-07-10', 'good', 'good', 0, 1, 'returned', NULL, NOW(), NOW()),
(2, 1, 3, 2, 'student', 1, '2025-07-05', '2025-07-19', '2025-07-18', 'good', 'good', 0, 1, 'returned', NULL, NOW(), NOW()),
(3, 1, 5, 1, 'teacher', 1, '2025-07-10', '2025-07-24', NULL, 'good', NULL, 0, 0, 'borrowed', NULL, NOW(), NOW()),
(4, 2, 5, 5, 'student', 3, '2025-07-12', '2025-07-26', NULL, 'good', NULL, 0, 0, 'borrowed', NULL, NOW(), NOW());

-- ----------------------------
-- 65. sports (no FK)
-- ----------------------------
INSERT INTO `sports` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'SPR-BSK', 'Basket', 'Olahraga basket', NULL, NOW(), NOW()),
(2, 'SPR-FTS', 'Futsal', 'Olahraga futsal', NULL, NOW(), NOW()),
(3, 'SPR-BDM', 'Badminton', 'Olahraga badminton', NULL, NOW(), NOW()),
(4, 'SPR-RNG', 'Renang', 'Olahraga renang', NULL, NOW(), NOW());

-- ----------------------------
-- 66. universities (no FK)
-- ----------------------------
INSERT INTO `universities` (`id`, `code`, `name`, `description`, `config_schema`, `created_at`, `updated_at`) VALUES
(1, 'UNV-UI', 'Universitas Indonesia', 'Universitas negeri', NULL, NOW(), NOW()),
(2, 'UNV-ITB', 'Institut Teknologi Bandung', 'Institut teknologi', NULL, NOW(), NOW()),
(3, 'UNV-UGM', 'Universitas Gadjah Mada', 'Universitas negeri', NULL, NOW(), NOW());

-- ----------------------------
-- 67. report_cards (FK student_id, class_id, semester_id, academic_year_id)
-- ----------------------------
INSERT INTO `report_cards` (`id`, `student_id`, `class_id`, `semester_id`, `academic_year_id`, `class_rank`, `total_students`, `average_score`, `total_absences`, `homeroom_teacher_notes`, `principal_notes`, `status`, `finalized_at`, `finalized_by`, `printed_count`, `last_printed_at`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 2, 1, 25, 87.50, 0, 'Siswa berprestasi', 'Pertahankan', 'active', NOW(), 1, 1, NOW(), NOW(), NOW()),
(2, 2, 1, 1, 2, 2, 25, 85.80, 1, 'Siswa berprestasi', 'Pertahankan', 'active', NOW(), 1, 1, NOW(), NOW(), NOW()),
(3, 3, 2, 1, 2, 5, 25, 76.50, 2, 'Perlu bimbingan', 'Tingkatkan', 'active', NOW(), 1, 0, NULL, NOW(), NOW()),
(4, 4, 4, 3, 2, 3, 30, 82.30, 0, 'Bagus', 'Pertahankan', 'active', NOW(), 1, 1, NOW(), NOW(), NOW()),
(5, 5, 5, 4, 3, 10, 28, 71.50, 4, 'Perlu bimbingan', 'Tingkatkan', 'active', NULL, NULL, 0, NULL, NOW(), NOW());

-- ----------------------------
-- 68. members (FK user_id)
-- ----------------------------
INSERT INTO `members` (`id`, `user_id`, `membership_number`, `membership_type`, `join_date`, `expiry_date`, `referral_code`) VALUES
(1, 1, 'MEM-001', 'vip', '2025-01-01 00:00:00', '2026-01-01 00:00:00', 'REF001'),
(2, 2, 'MEM-002', 'premium', '2025-01-01 00:00:00', '2026-01-01 00:00:00', 'REF002'),
(3, 3, 'MEM-003', 'basic', '2025-01-01 00:00:00', '2026-01-01 00:00:00', NULL);

-- ----------------------------
-- 69. scopes (no FK)
-- ----------------------------
INSERT INTO `scopes` (`id`, `name`, `ref_id`, `created_at`, `updated_at`) VALUES
(1, 'system', 1, NOW(), NOW()),
(2, 'foundation', 1, NOW(), NOW()),
(3, 'unit', 1, NOW(), NOW()),
(4, 'foundations', 2, NOW(), NOW()),
(5, 'units', 4, NOW(), NOW());

-- ----------------------------
-- 70. subject_preferences (FK subject_id, time_slot_id)
-- ----------------------------
INSERT INTO `subject_preferences` (`id`, `subject_id`, `time_slot_id`, `preference_level`, `reason`, `created_at`) VALUES
(1, 1, 1, 'preferred', 'Pagi lebih fokus', NOW()),
(2, 2, 2, 'neutral', NULL, NOW()),
(3, 3, 4, 'preferred', 'Butuh waktu lebih', NOW()),
(4, 4, 5, 'avoid', 'Sore kurang fokus', NOW()),
(5, 5, 6, 'neutral', NULL, NOW());

-- ----------------------------
-- 71. subject_room_requirements (FK subject_id)
-- ----------------------------
INSERT INTO `subject_room_requirements` (`id`, `subject_id`, `required_room_type`, `required_facilities`, `created_at`) VALUES
(1, 1, 'classroom', '["whiteboard"]', NOW()),
(2, 2, 'classroom', '["whiteboard"]', NOW()),
(3, 3, 'lab', '["proyektor","whiteboard"]', NOW()),
(4, 4, 'classroome', '["whiteboard"]', NOW()),
(5, 5, 'outdoor', '[]', NOW());

-- ----------------------------
-- 72. teacher_availability (FK teacher_id, time_slot_id)
-- ----------------------------
INSERT INTO `teacher_availability` (`id`, `teacher_id`, `time_slot_id`, `is_available`, `reason`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, NULL, NOW(), NOW()),
(2, 1, 2, 1, NULL, NOW(), NOW()),
(3, 1, 3, 1, NULL, NOW(), NOW()),
(4, 2, 1, 1, NULL, NOW(), NOW()),
(5, 2, 4, 0, 'Ada kegiatan lain', NOW(), NOW()),
(6, 3, 5, 1, NULL, NOW(), NOW());

-- ----------------------------
-- 73. class_schedules (FK class_subject_id, time_slot_id, room_id, teacher_id)
-- ----------------------------
INSERT INTO `class_schedules` (`id`, `class_subject_id`, `time_slot_id`, `room_id`, `teacher_id`, `is_auto_generated`, `generation_batch_id`, `conflict_score`, `status`, `created_at`, `updated_at`) VALUES
(1, 1, 1, 1, 1, 0, NULL, 0, 'active', NOW(), NOW()),
(2, 2, 2, 1, 2, 0, NULL, 0, 'active', NOW(), NOW()),
(3, 3, 3, 4, 3, 0, NULL, 0, 'active', NOW(), NOW()),
(4, 4, 4, 2, 1, 0, NULL, 0, 'active', NOW(), NOW()),
(5, 5, 5, 3, 4, 0, NULL, 0, 'active', NOW(), NOW());

-- ----------------------------
-- 74. schedule_generation_logs (FK semester_id, unit_id, created_by)
-- ----------------------------
INSERT INTO `schedule_generation_logs` (`id`, `batch_id`, `semester_id`, `unit_id`, `algorithm`, `total_slots_needed`, `total_slots_filled`, `success_rate`, `conflicts_detected`, `execution_time_ms`, `status`, `error_message`, `created_by`, `created_at`) VALUES
(1, 'BATCH-2025-001', 1, 1, 'greedy', 20, 20, 100.00, NULL, 1500, 'active', NULL, 1, NOW()),
(2, 'BATCH-2025-002', 3, 2, 'genetic', 25, 24, 96.00, '["conflict1"]', 3000, 'active', NULL, 1, NOW());

SET FOREIGN_KEY_CHECKS = 1;