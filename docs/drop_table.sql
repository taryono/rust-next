-- ============================================================
-- DROP ALL TABLES in actix_db
-- Aman dari FK constraint error
-- ============================================================

-- 1. Matikan foreign key check
SET FOREIGN_KEY_CHECKS = 0;

-- 2. Drop semua tabel (urutan tidak masalah karena FK check off)
DROP TABLE IF EXISTS `academic_calendars`;
DROP TABLE IF EXISTS `academic_years`;
DROP TABLE IF EXISTS `applicants`;
DROP TABLE IF EXISTS `attendances`;
DROP TABLE IF EXISTS `authors`;
DROP TABLE IF EXISTS `boarding_schools`;
DROP TABLE IF EXISTS `book_categories`;
DROP TABLE IF EXISTS `book_copies`;
DROP TABLE IF EXISTS `books`;
DROP TABLE IF EXISTS `borrowings`;
DROP TABLE IF EXISTS `character_assessments`;
DROP TABLE IF EXISTS `character_traits`;
DROP TABLE IF EXISTS `class_levels`;
DROP TABLE IF EXISTS `class_schedules`;
DROP TABLE IF EXISTS `class_subjects`;
DROP TABLE IF EXISTS `classes`;
DROP TABLE IF EXISTS `classrooms`;
DROP TABLE IF EXISTS `courses`;
DROP TABLE IF EXISTS `departments`;
DROP TABLE IF EXISTS `employees`;
DROP TABLE IF EXISTS `extracurricular_activities`;
DROP TABLE IF EXISTS `extracurricular_enrollments`;
DROP TABLE IF EXISTS `foundation_regulations`;
DROP TABLE IF EXISTS `foundation_types`;
DROP TABLE IF EXISTS `foundations`;
DROP TABLE IF EXISTS `grades`;
DROP TABLE IF EXISTS `guardians`;
DROP TABLE IF EXISTS `holidays`;
DROP TABLE IF EXISTS `homeroom_teachers`;
DROP TABLE IF EXISTS `invoices`;
DROP TABLE IF EXISTS `levels`;
DROP TABLE IF EXISTS `members`;
DROP TABLE IF EXISTS `menu_permissions`;
DROP TABLE IF EXISTS `menu_roles`;
DROP TABLE IF EXISTS `menus`;
DROP TABLE IF EXISTS `notifications`;
DROP TABLE IF EXISTS `payments`;
DROP TABLE IF EXISTS `permissions`;
DROP TABLE IF EXISTS `positions`;
DROP TABLE IF EXISTS `publishers`;
DROP TABLE IF EXISTS `registrations`;
DROP TABLE IF EXISTS `regulations`;
DROP TABLE IF EXISTS `report_cards`;
DROP TABLE IF EXISTS `role_permissions`;
DROP TABLE IF EXISTS `role_users`;
DROP TABLE IF EXISTS `roles`;
DROP TABLE IF EXISTS `room_facilities`;
DROP TABLE IF EXISTS `room_types`;
DROP TABLE IF EXISTS `rooms`;
DROP TABLE IF EXISTS `salary_grades`;
DROP TABLE IF EXISTS `salary_payments`;
DROP TABLE IF EXISTS `schedule_generation_logs`;
DROP TABLE IF EXISTS `schools`;
DROP TABLE IF EXISTS `scopes`;
DROP TABLE IF EXISTS `semesters`;
DROP TABLE IF EXISTS `settings`;
DROP TABLE IF EXISTS `sports`;
DROP TABLE IF EXISTS `student_enrollments`;
DROP TABLE IF EXISTS `students`;
DROP TABLE IF EXISTS `subject_preferences`;
DROP TABLE IF EXISTS `subject_room_requirements`;
DROP TABLE IF EXISTS `subjects`;
DROP TABLE IF EXISTS `teacher_assignments`;
DROP TABLE IF EXISTS `teacher_availability`;
DROP TABLE IF EXISTS `teacher_salaries`;
DROP TABLE IF EXISTS `teacher_subjects`;
DROP TABLE IF EXISTS `teachers`;
DROP TABLE IF EXISTS `time_slots`;
DROP TABLE IF EXISTS `unit_types`;
DROP TABLE IF EXISTS `units`;
DROP TABLE IF EXISTS `universities`;
DROP TABLE IF EXISTS `user_permissions`;
DROP TABLE IF EXISTS `user_profiles`;
DROP TABLE IF EXISTS `users`;

-- 3. Nyalakan kembali FK check
SET FOREIGN_KEY_CHECKS = 1;