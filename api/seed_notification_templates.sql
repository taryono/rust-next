-- Template bawaan yayasan 1 (dipakai yayasan lain yang belum punya
-- template sendiri). Aman dijalankan ulang.
-- Variabel: {{nama}} {{yayasan}} {{link_verifikasi}} {{link_reset}} {{va_number}}
-- {{nominal}} {{jatuh_tempo}} {{jenis_pembayaran}} {{tanggal_bayar}}
INSERT INTO `notification_templates`
  (`foundation_id`, `channel`, `type`, `name`, `subject`, `body`, `is_active`)
VALUES
  (1, 'email', 'verifikasi_registrasi', 'Email Verifikasi Registrasi',
   'Verifikasi Registrasi {{yayasan}}',
   'Halo {{nama}},\n\nTerima kasih sudah mendaftar di {{yayasan}}. Klik tautan berikut untuk verifikasi akun Anda:\n{{link_verifikasi}}\n\nTautan berlaku 24 jam.', 1),
  (1, 'whatsapp', 'verifikasi_registrasi', 'WA Verifikasi Registrasi', NULL,
   'Halo {{nama}}, terima kasih sudah mendaftar di {{yayasan}}. Verifikasi akun Anda di sini: {{link_verifikasi}}', 1),
  (1, 'email', 'reset_password', 'Email Reset Password',
   'Reset Password {{yayasan}}',
   'Halo {{nama}},\n\nKlik tautan berikut untuk mengatur ulang password Anda:\n{{link_reset}}\n\nTautan berlaku 1 jam. Abaikan email ini bila Anda tidak memintanya.', 1),
  (1, 'email', 'va_registrasi', 'Email VA Registrasi',
   'Nomor Virtual Account Registrasi {{yayasan}}',
   'Halo {{nama}},\n\nPembayaran registrasi Anda sebesar {{nominal}} dapat dilakukan melalui Virtual Account:\n{{va_number}}\n\nBatas pembayaran: {{jatuh_tempo}}.', 1),
  (1, 'whatsapp', 'va_registrasi', 'WA VA Registrasi', NULL,
   'Halo {{nama}}, VA pembayaran registrasi {{yayasan}}: {{va_number}} sebesar {{nominal}}, batas {{jatuh_tempo}}.', 1),
  (1, 'email', 'va_uang_pangkal', 'Email VA Uang Pangkal',
   'Nomor Virtual Account Uang Pangkal {{yayasan}}',
   'Halo {{nama}},\n\nPembayaran uang pangkal sebesar {{nominal}} dapat dilakukan melalui Virtual Account:\n{{va_number}}\n\nBatas pembayaran: {{jatuh_tempo}}.', 1),
  (1, 'whatsapp', 'va_uang_pangkal', 'WA VA Uang Pangkal', NULL,
   'Halo {{nama}}, VA uang pangkal {{yayasan}}: {{va_number}} sebesar {{nominal}}, batas {{jatuh_tempo}}.', 1),
  (1, 'email', 'va_spp', 'Email VA SPP',
   'Nomor Virtual Account SPP {{yayasan}}',
   'Halo {{nama}},\n\nPembayaran SPP sebesar {{nominal}} dapat dilakukan melalui Virtual Account:\n{{va_number}}\n\nBatas pembayaran: {{jatuh_tempo}}.', 1),
  (1, 'whatsapp', 'va_spp', 'WA VA SPP', NULL,
   'Halo {{nama}}, VA SPP {{yayasan}}: {{va_number}} sebesar {{nominal}}, batas {{jatuh_tempo}}.', 1),
  (1, 'email', 'pembayaran_sukses', 'Email Pembayaran Sukses',
   'Pembayaran {{jenis_pembayaran}} Berhasil - {{yayasan}}',
   'Halo {{nama}},\n\nPembayaran {{jenis_pembayaran}} sebesar {{nominal}} pada {{tanggal_bayar}} telah kami terima. Terima kasih.', 1),
  (1, 'whatsapp', 'pembayaran_sukses', 'WA Pembayaran Sukses', NULL,
   'Halo {{nama}}, pembayaran {{jenis_pembayaran}} sebesar {{nominal}} pada {{tanggal_bayar}} berhasil diterima. Terima kasih.', 1),
  (1, 'email', 'reminder_pembayaran', 'Email Reminder Pembayaran',
   'Pengingat Pembayaran {{jenis_pembayaran}} - {{yayasan}}',
   'Halo {{nama}},\n\nMengingatkan pembayaran {{jenis_pembayaran}} sebesar {{nominal}} melalui VA {{va_number}} jatuh tempo {{jatuh_tempo}}. Mohon segera dibayarkan.', 1),
  (1, 'whatsapp', 'reminder_pembayaran', 'WA Reminder Pembayaran', NULL,
   'Halo {{nama}}, pengingat pembayaran {{jenis_pembayaran}} {{yayasan}} sebesar {{nominal}} via VA {{va_number}}, jatuh tempo {{jatuh_tempo}}.', 1)
ON DUPLICATE KEY UPDATE
  `name` = VALUES(`name`),
  `subject` = VALUES(`subject`),
  `body` = VALUES(`body`),
  `is_active` = VALUES(`is_active`);

UPDATE `notification_templates` SET `created_at` = NOW() WHERE `created_at` IS NULL;
UPDATE `notification_templates` SET `updated_at` = NOW() WHERE `updated_at` IS NULL;
