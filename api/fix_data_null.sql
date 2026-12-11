-- ============================================================================
-- Perbaikan data NULL di tabel lama
-- ============================================================================
-- Entity Rust mewajibkan foundation_id dan created_at/updated_at terisi
-- (non-NULL). Tabel lama yang kolomnya nullable tanpa DEFAULT bisa punya
-- baris NULL, dan API membalas 500 "Missing value for column ...".
-- Jalankan sekali di database api; aman diulang.
--   mysql -u <user> -p <database> < api/fix_data_null.sql
-- ============================================================================

UPDATE `units` SET `foundation_id` = 1 WHERE `foundation_id` IS NULL;
UPDATE `units` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `units` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;

UPDATE `menus` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `menus` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
UPDATE `roles` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `roles` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
UPDATE `permissions` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `permissions` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
