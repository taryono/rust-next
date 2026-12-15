-- =============================================================================
-- schema.sql — skema database platform sekolah (74 tabel unik; generator mengeluarkan 76 CREATE TABLE karena entity levels/class_levels dan dua entity teacher_subjects memetakan tabel yang sama)
--
-- Dihasilkan dari entity SeaORM di api/entity/src dengan generator yang
-- sudah ada di repo:
--     cargo run -p entity --bin generate_schema
--
-- Entity tidak membawa nilai DEFAULT kolom, padahal kode API mengandalkannya
-- (mis. register menyisipkan user tanpa foundation_id/created_at). Karena
-- itu DDL hasil generate dilengkapi penyesuaian berikut agar database baru
-- langsung bisa dipakai API:
--   1. created_at  -> DEFAULT CURRENT_TIMESTAMP
--   2. updated_at  -> DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
--   3. foundation_id (NOT NULL) -> DEFAULT 1 (bootstrap satu yayasan)
--   4. Seed satu baris foundations id=1 di akhir file.
-- Bila entity berubah, generate ulang lalu terapkan kembali penyesuaian ini.
-- =============================================================================

-- Auto-generated schema from SeaORM entities
SET FOREIGN_KEY_CHECKS = 0;
CREATE TABLE IF NOT EXISTS `academic_calendars` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL UNIQUE, `parent_id` int, `start_period` date, `end_period` date, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `academic_years` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `start_date` date NOT NULL, `end_date` date NOT NULL, `is_active` tinyint NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `applicants` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `date_in` date NOT NULL, `name` text, `birth_place` varchar(255) NOT NULL, `birth_date` date NOT NULL, `gender` varchar(255) NOT NULL, `status` ENUM('active', 'transferred', 'graduated', 'dropped') NOT NULL, `email` varchar(255), `phone` varchar(255), `address` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `attendances` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `student_id` bigint NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `class_subject_id` bigint NOT NULL, `date` date NOT NULL, `status` ENUM('active', 'transferred', 'graduated', 'dropped') NOT NULL, `notes` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `authors` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `full_name` varchar(255) NOT NULL, `biography` varchar(255), `nationality` varchar(255), `email` varchar(255), `is_active` bool NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `boarding_schools` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `level_id` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `book_categories` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `code` varchar(255), `description` varchar(255), `parent_id` bigint, `school_id` bigint NOT NULL, `is_active` bool NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-book_categories-school_id` FOREIGN KEY (`school_id`) REFERENCES `schools` (`id`) );
CREATE TABLE IF NOT EXISTS `book_copies` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `book_id` bigint NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `inventory_number` varchar(255) NOT NULL, `barcode` varchar(255), `rack_code` varchar(255), `shelf_number` varchar(255), `condition` varchar(255) NOT NULL, `acquisition_date` date NOT NULL, `price` bigint, `status` varchar(255) NOT NULL, `notes` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-book_copies-book_id` FOREIGN KEY (`book_id`) REFERENCES `books` (`id`) );
CREATE TABLE IF NOT EXISTS `books` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `isbn` varchar(255), `title` varchar(255) NOT NULL, `subtitle` varchar(255), `edition` varchar(255), `language` varchar(255) NOT NULL, `author_id` bigint, `publisher_id` bigint, `publication_year` smallint, `book_category_id` bigint, `classification_code` varchar(255), `pages` int, `synopsis` varchar(255), `cover_url` varchar(255), `school_id` bigint NOT NULL, `rack_location` varchar(255), `total_stock` int NOT NULL, `available_stock` int NOT NULL, `price` bigint, `source` varchar(255), `status` varchar(255) NOT NULL, `notes` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-books-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`), CONSTRAINT `fk-books-author_id` FOREIGN KEY (`author_id`) REFERENCES `authors` (`id`), CONSTRAINT `fk-books-publisher_id` FOREIGN KEY (`publisher_id`) REFERENCES `publishers` (`id`), CONSTRAINT `fk-books-book_category_id` FOREIGN KEY (`book_category_id`) REFERENCES `book_categories` (`id`), CONSTRAINT `fk-books-school_id` FOREIGN KEY (`school_id`) REFERENCES `schools` (`id`) );
CREATE TABLE IF NOT EXISTS `borrowings` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `book_copy_id` bigint NOT NULL, `borrower_id` bigint NOT NULL, `borrower_type` varchar(255) NOT NULL, `school_id` bigint NOT NULL, `borrow_date` date NOT NULL, `due_date` date NOT NULL, `return_date` date, `condition_on_borrow` varchar(255) NOT NULL, `condition_on_return` varchar(255), `fine_amount` bigint, `fine_paid` bool NOT NULL, `status` varchar(255) NOT NULL, `notes` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-borrowings-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`), CONSTRAINT `fk-borrowings-book_copy_id` FOREIGN KEY (`book_copy_id`) REFERENCES `book_copies` (`id`), CONSTRAINT `fk-borrowings-school_id` FOREIGN KEY (`school_id`) REFERENCES `schools` (`id`) );
CREATE TABLE IF NOT EXISTS `character_assessments` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `student_id` bigint NOT NULL, `semester_id` bigint NOT NULL, `character_trait_id` bigint NOT NULL, `grade` ENUM('A', 'B', 'C', 'D', 'E') NOT NULL, `notes` text, `assessed_by` bigint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `character_traits` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `description` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `class_levels` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `level_id` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `class_schedules` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `class_subject_id` bigint NOT NULL, `time_slot_id` bigint NOT NULL, `room_id` bigint, `teacher_id` bigint, `is_auto_generated` tinyint, `generation_batch_id` varchar(255), `conflict_score` int, `status` ENUM('active', 'transferred', 'graduated', 'dropped'), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, CONSTRAINT `fk-class_schedules-class_subject_id` FOREIGN KEY (`class_subject_id`) REFERENCES `class_subjects` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-class_schedules-room_id` FOREIGN KEY (`room_id`) REFERENCES `rooms` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-class_schedules-teacher_id` FOREIGN KEY (`teacher_id`) REFERENCES `teachers` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-class_schedules-time_slot_id` FOREIGN KEY (`time_slot_id`) REFERENCES `time_slots` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `class_subjects` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `class_id` bigint NOT NULL, `subject_id` bigint NOT NULL, `semester_id` bigint NOT NULL, `teacher_id` bigint, `credit_hours` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `classes` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `class_level_id` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `classrooms` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `academic_year_id` bigint NOT NULL, `grade_level` tinyint NOT NULL, `name` varchar(255) NOT NULL, `homeroom_teacher_id` bigint, `capacity` int, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-classrooms-academic_year_id` FOREIGN KEY (`academic_year_id`) REFERENCES `academic_years` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `courses` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `departments` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `employees` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(255) NOT NULL, `user_id` bigint NOT NULL UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_id` bigint, `employee_number` varchar(255) NOT NULL, `nik` varchar(255), `position_id` int NOT NULL, `department_Id` int, `employment_type` ENUM('permanent', 'contract', 'daily', 'freelance'), `hire_date` date, `end_date` date, `salary` varchar(255), `specialization` varchar(255), `qualification` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-employees-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE RESTRICT ON UPDATE NO ACTION, CONSTRAINT `fk-employees-unit_id` FOREIGN KEY (`unit_id`) REFERENCES `units` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-employees-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `extracurricular_activities` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `description` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `extracurricular_enrollments` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `student_id` bigint NOT NULL, `extracurricular_id` bigint NOT NULL, `semester_id` bigint NOT NULL, `grade` ENUM('A', 'B', 'C', 'D', 'E'), `notes` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `foundation_regulations` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `regulation_id` bigint NOT NULL, `is_active` tinyint, `config` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-foundation_regulations-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE NO ACTION ON UPDATE NO ACTION, CONSTRAINT `fk-foundation_regulations-regulation_id` FOREIGN KEY (`regulation_id`) REFERENCES `regulations` (`id`) ON DELETE NO ACTION ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `foundation_types` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL UNIQUE, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `foundations` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(255) NOT NULL, `code` varchar(255) UNIQUE, `foundation_type` ENUM('pusat', 'cabang'), `parent_id` bigint, `address` text, `description` text, `city` varchar(255), `province` varchar(255), `phone` varchar(255), `email` varchar(255), `is_active` tinyint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `grades` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `student_id` bigint NOT NULL, `class_subject_id` bigint NOT NULL, `semester_id` bigint NOT NULL, `attendance_score` decimal(5, 2), `assignment_score` decimal(5, 2), `quiz_score` decimal(5, 2), `midterm_score` decimal(5, 2), `final_score` decimal(5, 2), `final_grade` decimal(5, 2) NOT NULL, `grade_letter` varchar(255), `predicate` ENUM('Sangat Baik', 'Baik', 'Cukup', 'Kurang'), `teacher_notes` text, `is_finalized` tinyint, `finalized_at` timestamp, `finalized_by` bigint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `guardians` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `user_id` bigint NOT NULL, `name` varchar(255) NOT NULL, `cellphone` varchar(255), `salary` varchar(255) NOT NULL, `address` varchar(255) NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `holidays` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `homeroom_teachers` ( `id` bigint NOT NULL PRIMARY KEY, `teacher_assignment_id` bigint NOT NULL, `classroom_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `semester_id` bigint, `is_active` tinyint, `assigned_at` date NOT NULL, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-homeroom_teachers-academic_year_id` FOREIGN KEY (`academic_year_id`) REFERENCES `academic_years` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-homeroom_teachers-classroom_id` FOREIGN KEY (`classroom_id`) REFERENCES `classrooms` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-homeroom_teachers-semester_id` FOREIGN KEY (`semester_id`) REFERENCES `semesters` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-homeroom_teachers-teacher_assignment_id` FOREIGN KEY (`teacher_assignment_id`) REFERENCES `teacher_assignments` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `levels` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `invoices` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `levels` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `members` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `user_id` bigint NOT NULL UNIQUE, `membership_number` varchar(255) UNIQUE, `membership_type` ENUM('basic', 'premium', 'vip'), `join_date` timestamp, `expiry_date` timestamp, `referral_code` varchar(255) );
CREATE TABLE IF NOT EXISTS `menu_permissions` ( `menu_id` bigint NOT NULL, `permission_id` bigint NOT NULL, PRIMARY KEY `pk-menu_permissions` (`menu_id`, `permission_id`) );
CREATE TABLE IF NOT EXISTS `menu_roles` ( `menu_id` bigint NOT NULL, `role_id` bigint NOT NULL, PRIMARY KEY `pk-menu_roles` (`menu_id`, `role_id`) );
CREATE TABLE IF NOT EXISTS `menus` ( `id` bigint NOT NULL PRIMARY KEY, `key` varchar(255) NOT NULL UNIQUE, `label` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `href` varchar(255), `icon` varchar(255), `parent_id` bigint, `sort_order` smallint NOT NULL, `menu_context` varchar(255), `is_active` tinyint NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `notifications` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `user_id` bigint NOT NULL, `title` varchar(255) NOT NULL, `message` text NOT NULL, `icon` varchar(255), `link` varchar(255), `was_read` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, CONSTRAINT `fk-notifications-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE ON UPDATE CASCADE );
CREATE TABLE IF NOT EXISTS `payments` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL UNIQUE, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `permissions` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL UNIQUE, `code` varchar(255) NOT NULL UNIQUE, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text, CONSTRAINT `fk-permissions-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `positions` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL UNIQUE, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `publishers` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(255) NOT NULL, `address` varchar(255), `city` varchar(255), `postal_code` varchar(255), `phone` varchar(255), `website` varchar(255), `email` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `registrations` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `address` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `regulations` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `report_cards` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `student_id` bigint NOT NULL, `class_id` bigint NOT NULL, `semester_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `class_rank` int, `total_students` int, `average_score` decimal(5, 2), `total_absences` int, `homeroom_teacher_notes` text, `principal_notes` text, `status` ENUM('active', 'transferred', 'graduated', 'dropped'), `finalized_at` timestamp, `finalized_by` bigint, `printed_count` int, `last_printed_at` timestamp, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `role_permissions` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `role_id` bigint NOT NULL, `permission_id` bigint NOT NULL, `foundation_id` bigint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text, CONSTRAINT `fk-role_permissions-role_id` FOREIGN KEY (`role_id`) REFERENCES `roles` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-role_permissions-permission_id` FOREIGN KEY (`permission_id`) REFERENCES `permissions` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-role_permissions-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `role_users` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `user_id` bigint NOT NULL, `role_id` bigint NOT NULL, `scope_level` ENUM('system', 'foundation', 'unit') NOT NULL, `foundation_id` bigint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text, CONSTRAINT `fk-role_users-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-role_users-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`), CONSTRAINT `fk-role_users-role_id` FOREIGN KEY (`role_id`) REFERENCES `roles` (`id`) );
CREATE TABLE IF NOT EXISTS `roles` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `room_facilities` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `room_id` bigint NOT NULL, `facility_id` bigint NOT NULL, `foundation_id` bigint, `qty` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-room_facilities-facility_id` FOREIGN KEY (`facility_id`) REFERENCES `facilities` (`id`) ON DELETE NO ACTION ON UPDATE NO ACTION, CONSTRAINT `fk-room_facilities-room_id` FOREIGN KEY (`room_id`) REFERENCES `rooms` (`id`) ON DELETE NO ACTION ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `room_types` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `rooms` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `unit_id` bigint NOT NULL, `name` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `room_type_id` bigint NOT NULL, `capacity` int NOT NULL, `is_available` tinyint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, CONSTRAINT `fk-rooms-unit_id` FOREIGN KEY (`unit_id`) REFERENCES `units` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `salary_grades` ( `id` bigint NOT NULL PRIMARY KEY, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `code` varchar(255) NOT NULL UNIQUE, `education_level` varchar(255), `min_years_experience` int, `base_salary` decimal(15, 2) NOT NULL, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-salary_grades-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `salary_payments` ( `id` bigint NOT NULL PRIMARY KEY, `teacher_salary_id` bigint NOT NULL, `payment_period_month` int NOT NULL, `payment_period_year` int NOT NULL, `base_salary` decimal(15, 2) NOT NULL, `total_allowances` decimal(15, 2), `total_deductions` decimal(15, 2), `gross_salary` decimal(15, 2) NOT NULL, `net_salary` decimal(15, 2) NOT NULL, `working_days` int, `present_days` int, `absent_days` int, `late_days` int, `bonus` decimal(15, 2), `penalty` decimal(15, 2), `payment_status` varchar(255), `payment_date` date, `payment_method` varchar(255), `approved_by` bigint, `approved_at` timestamp, `paid_by` bigint, `paid_at` timestamp, `notes` text, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-salary_payments-teacher_salary_id` FOREIGN KEY (`teacher_salary_id`) REFERENCES `teacher_salaries` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `schedule_generation_logs` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `batch_id` varchar(255) NOT NULL UNIQUE, `semester_id` bigint NOT NULL, `unit_id` bigint NOT NULL, `algorithm` varchar(255), `total_slots_needed` int, `total_slots_filled` int, `success_rate` decimal(5, 2), `conflicts_detected` json, `execution_time_ms` int, `status` ENUM('active', 'transferred', 'graduated', 'dropped'), `error_message` text, `created_by` bigint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `schools` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `scopes` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL UNIQUE, `ref_id` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `semesters` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_id` bigint NOT NULL, `academic_calendar_id` bigint NOT NULL, `name` varchar(255) NOT NULL, `year` int NOT NULL, `semester_number` tinyint NOT NULL, `start_date` date NOT NULL, `end_date` date NOT NULL, `is_active` tinyint NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `settings` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `start_date` date NOT NULL, `end_date` date NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `is_active` tinyint NOT NULL, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` datetime );
CREATE TABLE IF NOT EXISTS `sports` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `student_enrollments` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `student_id` bigint NOT NULL, `class_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `enrollment_date` date NOT NULL, `status` ENUM('active', 'transferred', 'graduated', 'dropped'), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `students` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `user_id` bigint NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_id` bigint, `student_number` varchar(255) NOT NULL, `class_id` bigint, `parent_name` varchar(255), `parent_phone` varchar(255), `enrollment_date` timestamp, `graduation_date` timestamp, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-students-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE ON UPDATE RESTRICT );
CREATE TABLE IF NOT EXISTS `subject_preferences` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `subject_id` bigint NOT NULL, `time_slot_id` bigint NOT NULL, `preference_level` ENUM('preferred', 'neutral', 'avoid'), `reason` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `subject_room_requirements` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `subject_id` bigint NOT NULL, `required_room_type` ENUM('classroom', 'lab', 'hall', 'library', 'outdoor') NOT NULL, `required_facilities` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `subjects` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `code` varchar(255), `name` varchar(255) NOT NULL, `description` text, `credit_hours` int, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `teacher_assignments` ( `id` bigint NOT NULL PRIMARY KEY, `teacher_id` bigint NOT NULL, `unit_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `employment_status` varchar(255) NOT NULL, `employment_type` varchar(255) NOT NULL, `position` varchar(255) NOT NULL, `position_level` varchar(255), `department_id` bigint, `teaching_hours_per_week` int, `max_teaching_hours` int, `assignment_start_date` date NOT NULL, `assignment_end_date` date, `is_active` tinyint, `notes` text, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-teacher_assignments-academic_year_id` FOREIGN KEY (`academic_year_id`) REFERENCES `academic_years` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_assignments-department_id` FOREIGN KEY (`department_id`) REFERENCES `departments` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_assignments-teacher_id` FOREIGN KEY (`teacher_id`) REFERENCES `teachers` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_assignments-unit_id` FOREIGN KEY (`unit_id`) REFERENCES `units` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `teacher_availability` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `teacher_id` bigint NOT NULL, `time_slot_id` bigint NOT NULL, `is_available` tinyint, `reason` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP );
CREATE TABLE IF NOT EXISTS `teacher_salaries` ( `id` bigint NOT NULL PRIMARY KEY, `teacher_assignment_id` bigint NOT NULL, `salary_grade_id` bigint NOT NULL, `base_salary` decimal(15, 2) NOT NULL, `position_allowance` decimal(15, 2), `teaching_allowance` decimal(15, 2), `certification_allowance` decimal(15, 2), `performance_allowance` decimal(15, 2), `transport_allowance` decimal(15, 2), `meal_allowance` decimal(15, 2), `other_allowances` decimal(15, 2), `tax_deduction` decimal(15, 2), `insurance_deduction` decimal(15, 2), `loan_deduction` decimal(15, 2), `other_deductions` decimal(15, 2), `gross_salary` decimal(15, 2), `net_salary` decimal(15, 2), `effective_date` date NOT NULL, `notes` text, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-teacher_salaries-salary_grade_id` FOREIGN KEY (`salary_grade_id`) REFERENCES `salary_grades` (`id`) ON DELETE RESTRICT ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_salaries-teacher_assignment_id` FOREIGN KEY (`teacher_assignment_id`) REFERENCES `teacher_assignments` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `teacher_subjects` ( `id` bigint NOT NULL PRIMARY KEY, `teacher_assignment_id` bigint NOT NULL, `subject_id` bigint NOT NULL, `classroom_id` bigint NOT NULL, `academic_year_id` bigint NOT NULL, `semester_id` bigint, `hours_per_week` int, `is_active` tinyint, `assigned_at` date NOT NULL, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-teacher_subjects-academic_year_id` FOREIGN KEY (`academic_year_id`) REFERENCES `academic_years` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_subjects-classroom_id` FOREIGN KEY (`classroom_id`) REFERENCES `classrooms` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_subjects-semester_id` FOREIGN KEY (`semester_id`) REFERENCES `semesters` (`id`) ON DELETE SET NULL ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_subjects-subject_id` FOREIGN KEY (`subject_id`) REFERENCES `subjects` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_subjects-teacher_assignment_id` FOREIGN KEY (`teacher_assignment_id`) REFERENCES `teacher_assignments` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `teachers` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `user_id` bigint NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_id` bigint, `nik` varchar(255), `employee_number` varchar(255) NOT NULL, `specialization` varchar(255), `qualification` varchar(255), `teacher_assignment_id` bigint, `hire_date` date, `end_date` date, `salary` varchar(255), `employment_status` ENUM('permanent', 'contract', 'freelance'), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp, CONSTRAINT `fk-teachers-teacher_assignment_id` FOREIGN KEY (`teacher_assignment_id`) REFERENCES `teacher_assignments` (`id`), CONSTRAINT `fk-teachers-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE ON UPDATE RESTRICT );
CREATE TABLE IF NOT EXISTS `teacher_subjects` ( `id` bigint NOT NULL PRIMARY KEY, `academic_year_id` bigint NOT NULL, `teacher_assignment_id` bigint NOT NULL, `is_active` tinyint, `assigned_at` date NOT NULL, `created_at` timestamp, `updated_at` timestamp, CONSTRAINT `fk-teacher_subjects-academic_year_id` FOREIGN KEY (`academic_year_id`) REFERENCES `academic_years` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-teacher_subjects-teacher_assignment_id` FOREIGN KEY (`teacher_assignment_id`) REFERENCES `teacher_assignments` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION );
CREATE TABLE IF NOT EXISTS `time_slots` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL, `day_of_week` tinyint NOT NULL, `start_time` time NOT NULL, `end_time` time NOT NULL, `slot_type` ENUM('lesson', 'break', 'extracurricular'), `order` int NOT NULL, `is_active` tinyint, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `unit_types` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `name` varchar(255) NOT NULL UNIQUE, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `units` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `name` varchar(255) NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `unit_type_id` varchar(255), `class_level_id` int, `level_id` bigint NOT NULL, `parent_id` bigint NOT NULL, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
CREATE TABLE IF NOT EXISTS `universities` ( `id` bigint NOT NULL PRIMARY KEY, `code` varchar(255) NOT NULL UNIQUE, `name` varchar(255) NOT NULL, `description` text, `config_schema` json, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` timestamp );
CREATE TABLE IF NOT EXISTS `user_permissions` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT UNIQUE, `user_id` bigint NOT NULL, `permission_id` bigint NOT NULL, `foundation_id` bigint NOT NULL DEFAULT 1, `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `deleted_at` text, CONSTRAINT `fk-user_permissions-foundation_id` FOREIGN KEY (`foundation_id`) REFERENCES `foundations` (`id`) ON DELETE CASCADE ON UPDATE NO ACTION, CONSTRAINT `fk-user_permissions-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`), CONSTRAINT `fk-user_permissions-permission_id` FOREIGN KEY (`permission_id`) REFERENCES `permissions` (`id`) );
CREATE TABLE IF NOT EXISTS `user_profiles` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `foundation_id` bigint NOT NULL DEFAULT 1, `user_id` bigint NOT NULL UNIQUE, `phone` varchar(255), `dob` date, `pob` varchar(255), `bio` text, `avatar` varchar(255), `gender` ENUM('m', 'f'), `address` text, `city` varchar(255), `province` varchar(255), `country` varchar(255), `postal_code` varchar(255), `latitude` varchar(255), `longitude` varchar(255), `timezone` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text, CONSTRAINT `fk-user_profiles-user_id` FOREIGN KEY (`user_id`) REFERENCES `users` (`id`) ON DELETE CASCADE ON UPDATE RESTRICT );
CREATE TABLE IF NOT EXISTS `users` ( `id` bigint NOT NULL PRIMARY KEY AUTO_INCREMENT, `name` varchar(255) NOT NULL, `email` varchar(255) NOT NULL UNIQUE, `foundation_id` bigint NOT NULL DEFAULT 1, `username` varchar(255), `password` varchar(255) NOT NULL, `is_verified` tinyint, `is_active` tinyint, `avatar` varchar(255), `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP, `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP, `deleted_at` text );
SET FOREIGN_KEY_CHECKS = 1;

-- Seed bootstrap: yayasan pertama (dirujuk foundation_id DEFAULT 1).
INSERT IGNORE INTO `foundations` (`id`, `name`) VALUES (1, 'Yayasan Pusat');
SET FOREIGN_KEY_CHECKS = 1;

-- Seed menu awal (sama dengan api/seed_menus.sql): sidebar memakai menu
-- dari tabel ini; admin mengaturnya lewat halaman Kelola Menu.
-- Menu tanpa pembatasan role/permission tampil untuk semua user login.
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

-- ============================================================================
-- notification_logs: log pengiriman email (Mandrill) & WhatsApp
-- (Meta Cloud API / MessageBird). Ditambahkan 2026-12-11.
-- Untuk database yang sudah berjalan, jalankan blok ini + seed_menus.sql
-- + seed_permissions.sql sekali.
-- ============================================================================
CREATE TABLE IF NOT EXISTS `notification_logs` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `channel` varchar(20) NOT NULL,
  `provider` varchar(30) NOT NULL,
  `recipient` varchar(255) NOT NULL,
  `subject` varchar(255) DEFAULT NULL,
  `message` text NOT NULL,
  `status` varchar(20) NOT NULL,
  `provider_message_id` varchar(255) DEFAULT NULL,
  `provider_response` text,
  `sent_by` bigint DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `idx_notification_logs_foundation` (`foundation_id`, `created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ============================================================================
-- notification_templates: template email/WhatsApp per yayasan per jenis
-- pesan (verifikasi_registrasi, va_registrasi, va_uang_pangkal, va_spp,
-- pembayaran_sukses, reminder_pembayaran, dst). Placeholder {{variabel}}.
-- Ditambahkan 2026-12-11.
-- ============================================================================
CREATE TABLE IF NOT EXISTS `notification_templates` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `channel` varchar(20) NOT NULL,
  `type` varchar(100) NOT NULL,
  `name` varchar(255) NOT NULL,
  `subject` varchar(255) DEFAULT NULL,
  `body` text NOT NULL,
  `provider_template_name` varchar(255) DEFAULT NULL,
  `provider_template_language` varchar(20) DEFAULT NULL,
  `is_active` tinyint NOT NULL DEFAULT 1,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `deleted_at` timestamp NULL DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_template_foundation_channel_type` (`foundation_id`, `channel`, `type`),
  KEY `idx_template_lookup` (`foundation_id`, `channel`, `type`, `is_active`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ============================================================================
-- notification_type_settings: aktif/nonaktif jenis pengiriman per yayasan
-- beserta alasan. type='*' = semua jenis pada channel tsb (mis. yayasan
-- menolak semua email, hanya mau reminder WhatsApp). Tanpa baris = aktif.
-- Ditambahkan 2026-12-11.
-- ============================================================================
CREATE TABLE IF NOT EXISTS `notification_type_settings` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `channel` varchar(20) NOT NULL,
  `type` varchar(100) NOT NULL,
  `is_active` tinyint NOT NULL DEFAULT 1,
  `reason` varchar(500) DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_type_setting` (`foundation_id`, `channel`, `type`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- ============================================================================
-- report_widgets + widget_roles/widget_permissions: grafik reporting,
-- tampil dibatasi role/permission (kosong = semua). calendar_events:
-- event kalender sekolah untuk FullCalendar. Ditambahkan 2026-12-11.
-- ============================================================================
CREATE TABLE IF NOT EXISTS `report_widgets` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `key` varchar(100) NOT NULL,
  `title` varchar(255) NOT NULL,
  `chart_type` varchar(20) NOT NULL DEFAULT 'bar',
  `sort_order` int NOT NULL DEFAULT 0,
  `is_active` tinyint NOT NULL DEFAULT 1,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `deleted_at` timestamp NULL DEFAULT NULL,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_widget_key` (`foundation_id`, `key`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS `widget_roles` (
  `widget_id` bigint NOT NULL, `role_id` bigint NOT NULL,
  PRIMARY KEY (`widget_id`, `role_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS `widget_permissions` (
  `widget_id` bigint NOT NULL, `permission_id` bigint NOT NULL,
  PRIMARY KEY (`widget_id`, `permission_id`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS `calendar_events` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `unit_id` bigint DEFAULT NULL,
  `title` varchar(255) NOT NULL,
  `description` text,
  `start_at` timestamp NOT NULL,
  `end_at` timestamp NULL DEFAULT NULL,
  `all_day` tinyint NOT NULL DEFAULT 0,
  `category` varchar(50) NOT NULL DEFAULT 'kegiatan',
  `color` varchar(20) DEFAULT NULL,
  `created_by` bigint DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `deleted_at` timestamp NULL DEFAULT NULL,
  PRIMARY KEY (`id`),
  KEY `idx_calendar_range` (`foundation_id`, `start_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS `auth_sessions` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `session_id` varchar(36) NOT NULL,
  `family_id` varchar(36) NOT NULL,
  `user_id` bigint NOT NULL,
  `foundation_id` bigint NOT NULL DEFAULT 1,
  `token_hash` varchar(64) NOT NULL,
  `token_version` bigint NOT NULL DEFAULT 0,
  `ip_address` varchar(45) DEFAULT NULL,
  `user_agent` text,
  `expires_at` timestamp NOT NULL,
  `revoked_at` timestamp NULL DEFAULT NULL,
  `replaced_by` varchar(36) DEFAULT NULL,
  `last_used_at` timestamp NULL DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_auth_session_id` (`session_id`),
  UNIQUE KEY `uq_auth_token_hash` (`token_hash`),
  KEY `idx_auth_sessions_family` (`family_id`),
  KEY `idx_auth_sessions_user` (`user_id`, `revoked_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
CREATE TABLE IF NOT EXISTS `auth_audit_logs` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `user_id` bigint DEFAULT NULL,
  `foundation_id` bigint DEFAULT NULL,
  `action` varchar(50) NOT NULL,
  `detail` text,
  `ip_address` varchar(45) DEFAULT NULL,
  `user_agent` text,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  KEY `idx_auth_audit_user` (`user_id`, `created_at`),
  KEY `idx_auth_audit_action` (`action`, `created_at`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
-- users.token_version ditambahkan schema sync saat API startup
-- (atau manual: ALTER TABLE users ADD COLUMN token_version bigint NULL).
CREATE TABLE IF NOT EXISTS `auth_tokens` (
  `id` bigint NOT NULL AUTO_INCREMENT,
  `user_id` bigint NOT NULL,
  `purpose` varchar(30) NOT NULL,
  `token_hash` varchar(64) NOT NULL,
  `expires_at` timestamp NOT NULL,
  `used_at` timestamp NULL DEFAULT NULL,
  `created_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  `updated_at` timestamp NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (`id`),
  UNIQUE KEY `uq_auth_token_hash` (`token_hash`),
  KEY `idx_auth_tokens_user` (`user_id`, `purpose`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
-- users.email_verification_required, failed_login_attempts, locked_until
-- ditambahkan schema sync saat API startup.
