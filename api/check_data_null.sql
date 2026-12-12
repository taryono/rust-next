-- ============================================================================
-- Diagnostik data NULL / tanggal nol di SEMUA kolom wajib entity (read-only)
-- ============================================================================
-- Entity Rust mewajibkan kolom-kolom ini terisi (bukan Option). Baris lama
-- yang NULL (atau tanggal '0000-00-00') membuat API membalas 500
-- "Missing value for column ..." saat tabel itu dibuka.
-- fix_data_null.sql hanya memperbaiki foundation_id + created_at/updated_at;
-- file ini MEMERIKSA semua kolom wajib lain (nama, kode, tanggal, relasi,
-- dll) supaya ketahuan sekaligus, bukan satu-satu per halaman.
-- Tidak mengubah data apa pun. Hasil kosong = bersih.
--
-- Jalankan dengan --force agar tabel yang belum ada tidak menghentikan
-- pemeriksaan tabel berikutnya:
--   mysql --force -u taryono -p -P 3307 -h 127.0.0.1 actix_db < api/check_data_null.sql
--
-- Kalau ada baris hasil: perbaiki kolom itu per tabel (isi nilai yang benar,
-- jangan asal), atau kirim hasilnya ke Muse untuk dibuatkan UPDATE-nya.
-- ============================================================================

-- academic_calendars
SELECT 'academic_calendars' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_calendars` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_calendars' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_calendars` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_calendars' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_calendars` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- academic_years
SELECT 'academic_years' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'end_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `end_date` IS NULL OR CAST(`end_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'start_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `start_date` IS NULL OR CAST(`start_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'academic_years' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `academic_years` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- applicants
SELECT 'applicants' AS tabel, 'birth_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `birth_date` IS NULL OR CAST(`birth_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'birth_place' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `birth_place` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'date_in' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `date_in` IS NULL OR CAST(`date_in` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'gender' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `gender` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'applicants' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `applicants` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- attendances
SELECT 'attendances' AS tabel, 'class_subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `class_subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'date' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `date` IS NULL OR CAST(`date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'attendances' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `attendances` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- authors
SELECT 'authors' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `authors` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'authors' AS tabel, 'full_name' AS kolom, COUNT(*) AS baris_bermasalah FROM `authors` WHERE `full_name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'authors' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `authors` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'authors' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `authors` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- boarding_schools
SELECT 'boarding_schools' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `boarding_schools` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'boarding_schools' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `boarding_schools` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'boarding_schools' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `boarding_schools` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'boarding_schools' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `boarding_schools` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- book_categories
SELECT 'book_categories' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_categories' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_categories' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_categories' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_categories' AS tabel, 'school_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `school_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_categories' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_categories` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- book_copies
SELECT 'book_copies' AS tabel, 'acquisition_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `acquisition_date` IS NULL OR CAST(`acquisition_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'book_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `book_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'condition' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `condition` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'inventory_number' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `inventory_number` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'book_copies' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `book_copies` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- books
SELECT 'books' AS tabel, 'available_stock' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `available_stock` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'language' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `language` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'school_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `school_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'title' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `title` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'total_stock' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `total_stock` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'books' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `books` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- borrowings
SELECT 'borrowings' AS tabel, 'book_copy_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `book_copy_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'borrow_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `borrow_date` IS NULL OR CAST(`borrow_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'borrower_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `borrower_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'borrower_type' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `borrower_type` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'condition_on_borrow' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `condition_on_borrow` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'due_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `due_date` IS NULL OR CAST(`due_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'fine_paid' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `fine_paid` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'school_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `school_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'borrowings' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `borrowings` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- calendar_events
SELECT 'calendar_events' AS tabel, 'all_day' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `all_day` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'category' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `category` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'start_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `start_at` IS NULL OR CAST(`start_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'title' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `title` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'calendar_events' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `calendar_events` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- character_assessments
SELECT 'character_assessments' AS tabel, 'character_trait_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `character_trait_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'grade' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `grade` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_assessments' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_assessments` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- character_traits
SELECT 'character_traits' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_traits` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_traits' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_traits` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_traits' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_traits` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'character_traits' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `character_traits` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- class_levels
SELECT 'class_levels' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_levels` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_levels' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_levels` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_levels' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_levels` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_levels' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_levels` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- class_schedules
SELECT 'class_schedules' AS tabel, 'class_subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_schedules` WHERE `class_subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_schedules' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_schedules` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_schedules' AS tabel, 'time_slot_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_schedules` WHERE `time_slot_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_schedules' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_schedules` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- class_subjects
SELECT 'class_subjects' AS tabel, 'class_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `class_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_subjects' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_subjects' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_subjects' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_subjects' AS tabel, 'subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'class_subjects' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `class_subjects` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- classes
SELECT 'classes' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `classes` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'classes' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `classes` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'classes' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `classes` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'classes' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `classes` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- classrooms
SELECT 'classrooms' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `classrooms` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'classrooms' AS tabel, 'grade_level' AS kolom, COUNT(*) AS baris_bermasalah FROM `classrooms` WHERE `grade_level` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'classrooms' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `classrooms` WHERE `name` IS NULL HAVING COUNT(*) > 0;

-- courses
SELECT 'courses' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `courses` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'courses' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `courses` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'courses' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `courses` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'courses' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `courses` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- departments
SELECT 'departments' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `departments` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'departments' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `departments` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'departments' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `departments` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'departments' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `departments` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- employees
SELECT 'employees' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'employee_number' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `employee_number` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'position_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `position_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'employees' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `employees` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- extracurricular_activities
SELECT 'extracurricular_activities' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_activities` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_activities' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_activities` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_activities' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_activities` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_activities' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_activities` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- extracurricular_enrollments
SELECT 'extracurricular_enrollments' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_enrollments' AS tabel, 'extracurricular_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `extracurricular_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_enrollments' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_enrollments' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_enrollments' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'extracurricular_enrollments' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `extracurricular_enrollments` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- facilities
SELECT 'facilities' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `facilities` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'facilities' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `facilities` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'facilities' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `facilities` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- foundation_regulations
SELECT 'foundation_regulations' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_regulations` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundation_regulations' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_regulations` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundation_regulations' AS tabel, 'regulation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_regulations` WHERE `regulation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundation_regulations' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_regulations` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- foundation_types
SELECT 'foundation_types' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_types` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundation_types' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_types` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundation_types' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundation_types` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- foundations
SELECT 'foundations' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundations` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundations' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundations` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'foundations' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `foundations` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- grades
SELECT 'grades' AS tabel, 'class_subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `class_subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'grades' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'grades' AS tabel, 'final_grade' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `final_grade` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'grades' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'grades' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'grades' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `grades` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- guardians
SELECT 'guardians' AS tabel, 'address' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `address` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'guardians' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `guardians` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- holidays
SELECT 'holidays' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `holidays` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'holidays' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `holidays` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'holidays' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `holidays` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'holidays' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `holidays` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- homeroom_teachers
SELECT 'homeroom_teachers' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `homeroom_teachers` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'homeroom_teachers' AS tabel, 'assigned_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `homeroom_teachers` WHERE `assigned_at` IS NULL OR CAST(`assigned_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'homeroom_teachers' AS tabel, 'classroom_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `homeroom_teachers` WHERE `classroom_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'homeroom_teachers' AS tabel, 'teacher_assignment_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `homeroom_teachers` WHERE `teacher_assignment_id` IS NULL HAVING COUNT(*) > 0;

-- invoices
SELECT 'invoices' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `invoices` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'invoices' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `invoices` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'invoices' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `invoices` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'invoices' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `invoices` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- levels
SELECT 'levels' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `levels` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'levels' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `levels` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'levels' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `levels` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'levels' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `levels` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- members
SELECT 'members' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `members` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- menu_permissions
SELECT 'menu_permissions' AS tabel, 'menu_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `menu_permissions` WHERE `menu_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menu_permissions' AS tabel, 'permission_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `menu_permissions` WHERE `permission_id` IS NULL HAVING COUNT(*) > 0;

-- menu_roles
SELECT 'menu_roles' AS tabel, 'menu_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `menu_roles` WHERE `menu_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menu_roles' AS tabel, 'role_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `menu_roles` WHERE `role_id` IS NULL HAVING COUNT(*) > 0;

-- menus
SELECT 'menus' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'key' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `key` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'label' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `label` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'sort_order' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `sort_order` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'menus' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `menus` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- notification_logs
SELECT 'notification_logs' AS tabel, 'channel' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `channel` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'message' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `message` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'provider' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `provider` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'recipient' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `recipient` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'status' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_logs' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_logs` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- notification_templates
SELECT 'notification_templates' AS tabel, 'body' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `body` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'channel' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `channel` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_templates' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_templates` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- notification_type_settings
SELECT 'notification_type_settings' AS tabel, 'channel' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_type_settings` WHERE `channel` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_type_settings' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_type_settings` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_type_settings' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_type_settings` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_type_settings' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_type_settings` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notification_type_settings' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notification_type_settings` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- notifications
SELECT 'notifications' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notifications` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'notifications' AS tabel, 'message' AS kolom, COUNT(*) AS baris_bermasalah FROM `notifications` WHERE `message` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notifications' AS tabel, 'title' AS kolom, COUNT(*) AS baris_bermasalah FROM `notifications` WHERE `title` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'notifications' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `notifications` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'notifications' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `notifications` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- payments
SELECT 'payments' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `payments` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'payments' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `payments` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'payments' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `payments` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'payments' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `payments` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- permissions
SELECT 'permissions' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `permissions` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'permissions' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `permissions` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'permissions' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `permissions` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'permissions' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `permissions` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'permissions' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `permissions` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- positions
SELECT 'positions' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `positions` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'positions' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `positions` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'positions' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `positions` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'positions' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `positions` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- publishers
SELECT 'publishers' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `publishers` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'publishers' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `publishers` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'publishers' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `publishers` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- registrations
SELECT 'registrations' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `registrations` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'registrations' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `registrations` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'registrations' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `registrations` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'registrations' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `registrations` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'registrations' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `registrations` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- regulations
SELECT 'regulations' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `regulations` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'regulations' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `regulations` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'regulations' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `regulations` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'regulations' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `regulations` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- report_cards
SELECT 'report_cards' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_cards' AS tabel, 'class_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `class_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_cards' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_cards' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_cards' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_cards' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_cards` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- report_widgets
SELECT 'report_widgets' AS tabel, 'chart_type' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `chart_type` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'key' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `key` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'sort_order' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `sort_order` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'title' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `title` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'report_widgets' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `report_widgets` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- role_permissions
SELECT 'role_permissions' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_permissions` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_permissions' AS tabel, 'permission_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_permissions` WHERE `permission_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_permissions' AS tabel, 'role_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_permissions` WHERE `role_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_permissions' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_permissions` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- role_users
SELECT 'role_users' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_users` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_users' AS tabel, 'role_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_users` WHERE `role_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_users' AS tabel, 'scope_level' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_users` WHERE `scope_level` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_users' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_users` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'role_users' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `role_users` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- roles
SELECT 'roles' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `roles` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'roles' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `roles` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'roles' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `roles` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'roles' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `roles` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'roles' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `roles` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- room_facilities
SELECT 'room_facilities' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_facilities` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'room_facilities' AS tabel, 'facility_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_facilities` WHERE `facility_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'room_facilities' AS tabel, 'room_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_facilities` WHERE `room_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'room_facilities' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_facilities` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- room_types
SELECT 'room_types' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_types` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'room_types' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `room_types` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- rooms
SELECT 'rooms' AS tabel, 'capacity' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `capacity` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'room_type_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `room_type_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'unit_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `unit_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'rooms' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `rooms` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- salary_grades
SELECT 'salary_grades' AS tabel, 'base_salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_grades` WHERE `base_salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_grades' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_grades` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_grades' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_grades` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_grades' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_grades` WHERE `name` IS NULL HAVING COUNT(*) > 0;

-- salary_payments
SELECT 'salary_payments' AS tabel, 'base_salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `base_salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_payments' AS tabel, 'gross_salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `gross_salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_payments' AS tabel, 'net_salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `net_salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_payments' AS tabel, 'payment_period_month' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `payment_period_month` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_payments' AS tabel, 'payment_period_year' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `payment_period_year` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'salary_payments' AS tabel, 'teacher_salary_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `salary_payments` WHERE `teacher_salary_id` IS NULL HAVING COUNT(*) > 0;

-- schedule_generation_logs
SELECT 'schedule_generation_logs' AS tabel, 'batch_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `schedule_generation_logs` WHERE `batch_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'schedule_generation_logs' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `schedule_generation_logs` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'schedule_generation_logs' AS tabel, 'semester_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `schedule_generation_logs` WHERE `semester_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'schedule_generation_logs' AS tabel, 'unit_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `schedule_generation_logs` WHERE `unit_id` IS NULL HAVING COUNT(*) > 0;

-- schools
SELECT 'schools' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `schools` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'schools' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `schools` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'schools' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `schools` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'schools' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `schools` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- scopes
SELECT 'scopes' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `scopes` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'scopes' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `scopes` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'scopes' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `scopes` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- semesters
SELECT 'semesters' AS tabel, 'academic_calendar_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `academic_calendar_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'end_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `end_date` IS NULL OR CAST(`end_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'semester_number' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `semester_number` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'start_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `start_date` IS NULL OR CAST(`start_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'unit_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `unit_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'semesters' AS tabel, 'year' AS kolom, COUNT(*) AS baris_bermasalah FROM `semesters` WHERE `year` IS NULL HAVING COUNT(*) > 0;

-- settings
SELECT 'settings' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'end_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `end_date` IS NULL OR CAST(`end_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'is_active' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `is_active` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'start_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `start_date` IS NULL OR CAST(`start_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'unit_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `unit_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'settings' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `settings` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- sports
SELECT 'sports' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `sports` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'sports' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `sports` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'sports' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `sports` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'sports' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `sports` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- student_enrollments
SELECT 'student_enrollments' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'student_enrollments' AS tabel, 'class_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `class_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'student_enrollments' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'student_enrollments' AS tabel, 'enrollment_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `enrollment_date` IS NULL OR CAST(`enrollment_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'student_enrollments' AS tabel, 'student_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `student_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'student_enrollments' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `student_enrollments` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- students
SELECT 'students' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'students' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'students' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'students' AS tabel, 'student_number' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `student_number` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'students' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'students' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `students` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- subject_preferences
SELECT 'subject_preferences' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_preferences` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'subject_preferences' AS tabel, 'subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_preferences` WHERE `subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'subject_preferences' AS tabel, 'time_slot_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_preferences` WHERE `time_slot_id` IS NULL HAVING COUNT(*) > 0;

-- subject_room_requirements
SELECT 'subject_room_requirements' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_room_requirements` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'subject_room_requirements' AS tabel, 'required_room_type' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_room_requirements` WHERE `required_room_type` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'subject_room_requirements' AS tabel, 'subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `subject_room_requirements` WHERE `subject_id` IS NULL HAVING COUNT(*) > 0;

-- subjects
SELECT 'subjects' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `subjects` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'subjects' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `subjects` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'subjects' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `subjects` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'subjects' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `subjects` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- teacher_assignments
SELECT 'teacher_assignments' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'assignment_start_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `assignment_start_date` IS NULL OR CAST(`assignment_start_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'employment_status' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `employment_status` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'employment_type' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `employment_type` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'position' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `position` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'teacher_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `teacher_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_assignments' AS tabel, 'unit_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_assignments` WHERE `unit_id` IS NULL HAVING COUNT(*) > 0;

-- teacher_availability
SELECT 'teacher_availability' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_availability` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_availability' AS tabel, 'teacher_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_availability` WHERE `teacher_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_availability' AS tabel, 'time_slot_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_availability` WHERE `time_slot_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_availability' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_availability` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- teacher_salaries
SELECT 'teacher_salaries' AS tabel, 'base_salary' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_salaries` WHERE `base_salary` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_salaries' AS tabel, 'effective_date' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_salaries` WHERE `effective_date` IS NULL OR CAST(`effective_date` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_salaries' AS tabel, 'salary_grade_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_salaries` WHERE `salary_grade_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_salaries' AS tabel, 'teacher_assignment_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_salaries` WHERE `teacher_assignment_id` IS NULL HAVING COUNT(*) > 0;

-- teacher_subjects
SELECT 'teacher_subjects' AS tabel, 'academic_year_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_subjects` WHERE `academic_year_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_subjects' AS tabel, 'assigned_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_subjects` WHERE `assigned_at` IS NULL OR CAST(`assigned_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_subjects' AS tabel, 'classroom_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_subjects` WHERE `classroom_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_subjects' AS tabel, 'subject_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_subjects` WHERE `subject_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teacher_subjects' AS tabel, 'teacher_assignment_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teacher_subjects` WHERE `teacher_assignment_id` IS NULL HAVING COUNT(*) > 0;

-- teachers
SELECT 'teachers' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teachers' AS tabel, 'employee_number' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `employee_number` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teachers' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teachers' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'teachers' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'teachers' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `teachers` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- time_slots
SELECT 'time_slots' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'day_of_week' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `day_of_week` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'end_time' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `end_time` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'order' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `order` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'start_time' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `start_time` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'time_slots' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `time_slots` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- unit_types
SELECT 'unit_types' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `unit_types` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'unit_types' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `unit_types` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'unit_types' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `unit_types` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'unit_types' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `unit_types` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- units
SELECT 'units' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'units' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'units' AS tabel, 'level_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `level_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'units' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'units' AS tabel, 'parent_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `parent_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'units' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `units` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- universities
SELECT 'universities' AS tabel, 'code' AS kolom, COUNT(*) AS baris_bermasalah FROM `universities` WHERE `code` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'universities' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `universities` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'universities' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `universities` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'universities' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `universities` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- user_permissions
SELECT 'user_permissions' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_permissions` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_permissions' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_permissions` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_permissions' AS tabel, 'permission_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_permissions` WHERE `permission_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_permissions' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_permissions` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- user_profiles
SELECT 'user_profiles' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_profiles` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_profiles' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_profiles` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_profiles' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_profiles` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'user_profiles' AS tabel, 'user_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `user_profiles` WHERE `user_id` IS NULL HAVING COUNT(*) > 0;

-- users
SELECT 'users' AS tabel, 'created_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `created_at` IS NULL OR CAST(`created_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0
UNION ALL
SELECT 'users' AS tabel, 'email' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `email` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'users' AS tabel, 'foundation_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `foundation_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'users' AS tabel, 'name' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `name` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'users' AS tabel, 'password' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `password` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'users' AS tabel, 'updated_at' AS kolom, COUNT(*) AS baris_bermasalah FROM `users` WHERE `updated_at` IS NULL OR CAST(`updated_at` AS CHAR) LIKE '0000%' HAVING COUNT(*) > 0;

-- widget_permissions
SELECT 'widget_permissions' AS tabel, 'permission_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `widget_permissions` WHERE `permission_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'widget_permissions' AS tabel, 'widget_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `widget_permissions` WHERE `widget_id` IS NULL HAVING COUNT(*) > 0;

-- widget_roles
SELECT 'widget_roles' AS tabel, 'role_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `widget_roles` WHERE `role_id` IS NULL HAVING COUNT(*) > 0
UNION ALL
SELECT 'widget_roles' AS tabel, 'widget_id' AS kolom, COUNT(*) AS baris_bermasalah FROM `widget_roles` WHERE `widget_id` IS NULL HAVING COUNT(*) > 0;
