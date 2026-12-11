-- Widget grafik bawaan yayasan 1. Aman dijalankan ulang.
INSERT INTO `report_widgets` (`foundation_id`, `key`, `title`, `chart_type`, `sort_order`, `is_active`) VALUES
  (1, 'siswa_per_unit', 'Siswa per Unit', 'bar', 1, 1),
  (1, 'siswa_per_kelas', 'Siswa per Kelas', 'bar', 2, 1),
  (1, 'pendaftar_per_bulan', 'Pendaftar PMB per Bulan', 'line', 3, 1),
  (1, 'karyawan_per_unit', 'Karyawan per Unit', 'donut', 4, 1),
  (1, 'notifikasi_per_status', 'Notifikasi per Status', 'pie', 5, 1)
ON DUPLICATE KEY UPDATE `title` = VALUES(`title`), `chart_type` = VALUES(`chart_type`),
  `sort_order` = VALUES(`sort_order`), `is_active` = VALUES(`is_active`);

UPDATE `report_widgets` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `report_widgets` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
