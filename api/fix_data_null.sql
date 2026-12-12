-- ============================================================================
-- Perbaikan data NULL di tabel lama (semua tabel)
-- ============================================================================
-- Entity Rust mewajibkan foundation_id dan created_at/updated_at terisi
-- (non-NULL) di tabel-tabel di bawah. Tabel lama yang kolomnya nullable
-- tanpa DEFAULT bisa punya baris NULL, dan API membalas 500
-- "Missing value for column ..." saat halaman tabel itu dibuka.
-- File ini mencakup SEMUA tabel entity (bukan hanya yang sudah ketahuan
-- error), supaya tidak muncul satu-satu per halaman. Aman diulang:
-- hanya baris yang NULL yang diubah.
--
-- Jalankan sekali di database api, SETELAH git pull + restart API sekali
-- (schema sync membuat tabel yang belum ada). Pakai --force agar tabel
-- yang kebetulan belum ada tidak menghentikan tabel berikutnya:
--   mysql --force -u <user> -p -P 3307 -h 127.0.0.1 <database> < api/fix_data_null.sql
--
-- Catatan: baris foundation_id NULL dianggap milik yayasan 1. Kalau ada
-- baris lama yang sebenarnya milik yayasan lain, betulkan manual setelahnya.
-- ============================================================================

UPDATE `academic_calendars` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `academic_years` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `applicants` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `attendances` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `authors` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `boarding_schools` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `book_categories` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `book_copies` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `books` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `borrowings` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `calendar_events` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `character_assessments` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `character_traits` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `class_levels` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `class_schedules` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `class_subjects` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `classes` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `courses` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `departments` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `employees` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `extracurricular_activities` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `extracurricular_enrollments` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `facilities` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `foundation_regulations` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `foundation_types` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `foundations` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `grades` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `guardians` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `holidays` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `invoices` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `levels` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `menus` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `notification_logs` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `notification_templates` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `notification_type_settings` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `notifications` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `payments` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `permissions` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `positions` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `publishers` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `registrations` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `regulations` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `report_cards` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `report_widgets` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `role_permissions` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `role_users` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `roles` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `room_facilities` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `room_types` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `rooms` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `salary_grades` SET `foundation_id` = COALESCE(`foundation_id`, 1) WHERE `foundation_id` IS NULL;
UPDATE `schedule_generation_logs` SET `created_at` = COALESCE(`created_at`, NOW()) WHERE `created_at` IS NULL;
UPDATE `schools` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `scopes` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `semesters` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `settings` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `sports` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `student_enrollments` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `students` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `subject_preferences` SET `created_at` = COALESCE(`created_at`, NOW()) WHERE `created_at` IS NULL;
UPDATE `subject_room_requirements` SET `created_at` = COALESCE(`created_at`, NOW()) WHERE `created_at` IS NULL;
UPDATE `subjects` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `teacher_availability` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `teachers` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `time_slots` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `unit_types` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `units` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `universities` SET `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `user_permissions` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL;
UPDATE `user_profiles` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
UPDATE `users` SET `foundation_id` = COALESCE(`foundation_id`, 1), `created_at` = COALESCE(`created_at`, NOW()), `updated_at` = COALESCE(`updated_at`, NOW()) WHERE `foundation_id` IS NULL OR `created_at` IS NULL OR `updated_at` IS NULL;
