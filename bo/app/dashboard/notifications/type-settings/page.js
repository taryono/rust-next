'use client';

import { useEffect, useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertSuccess } from '@/lib/alert';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';

const TYPE_LABELS = {
  '*': 'Semua Jenis',
  verifikasi_registrasi: 'Verifikasi Registrasi',
  reset_password: 'Reset Password',
  va_registrasi: 'VA Registrasi',
  va_uang_pangkal: 'VA Uang Pangkal',
  va_spp: 'VA SPP',
  pembayaran_sukses: 'Pembayaran Sukses',
  reminder_pembayaran: 'Reminder Pembayaran',
};

export default function NotificationTypeSettingsPage() {
  const [rows, setRows] = useState([]);
  const [loading, setLoading] = useState(true);
  const [reasons, setReasons] = useState({});

  const load = () => {
    setLoading(true);
    api.getNotificationTypeSettings()
      .then((res) => setRows(res?.data || res || []))
      .catch(() => alertError('Gagal memuat pengaturan jenis pengiriman'))
      .finally(() => setLoading(false));
  };

  useEffect(load, []);

  const keyOf = (row) => `${row.channel}:${row.type}`;

  const toggle = async (row) => {
    const nextActive = !row.is_active;
    const reason = (reasons[keyOf(row)] ?? row.reason ?? '').trim();
    if (!nextActive && !reason) {
      alertError('Isi alasan dulu sebelum menonaktifkan (mis. alasan keuangan / kebijakan yayasan)');
      return;
    }
    try {
      await api.saveNotificationTypeSetting({
        channel: row.channel,
        type: row.type,
        is_active: nextActive,
        reason: nextActive ? null : reason,
      });
      alertSuccess(
        nextActive
          ? `${TYPE_LABELS[row.type] || row.type} via ${row.channel} diaktifkan`
          : `${TYPE_LABELS[row.type] || row.type} via ${row.channel} dinonaktifkan`
      );
      load();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menyimpan pengaturan');
    }
  };

  if (loading && rows.length === 0) {
    return (
      <AuthLayout>
        <Loader title="Loading Jenis Pengiriman...." />
      </AuthLayout>
    );
  }

  const renderChannel = (channel, title, hint) => (
    <div className="card mb-3">
      <CardHeader title={title} />
      <div className="card-body border-bottom py-2 text-secondary">{hint}</div>
      <div className="table-responsive">
        <table className="table table-vcenter card-table table-striped">
          <thead>
            <tr>
              <th>Jenis Pengiriman</th>
              <th>Status</th>
              <th>Alasan (wajib bila nonaktif)</th>
              <th className="w-1"></th>
            </tr>
          </thead>
          <tbody>
            {rows.filter((r) => r.channel === channel).map((row) => (
              <tr key={keyOf(row)} className={row.is_global ? 'fw-bold' : ''}>
                <td>
                  {TYPE_LABELS[row.type] || row.type}
                  {!row.is_global && <div className="text-secondary"><code>{row.type}</code></div>}
                </td>
                <td>
                  <span className={`badge ${row.is_active ? 'bg-green-lt' : 'bg-red-lt'}`}>
                    {row.is_active ? 'Aktif' : 'Nonaktif'}
                  </span>
                </td>
                <td>
                  <input
                    className="form-control"
                    placeholder="mis. yayasan menolak email / alasan keuangan"
                    value={reasons[keyOf(row)] ?? row.reason ?? ''}
                    onChange={(e) => setReasons((s) => ({ ...s, [keyOf(row)]: e.target.value }))}
                  />
                </td>
                <td>
                  <button
                    className={`btn btn-sm ${row.is_active ? 'btn-outline-danger' : 'btn-outline-success'}`}
                    onClick={() => toggle(row)}
                  >
                    {row.is_active ? 'Nonaktifkan' : 'Aktifkan'}
                  </button>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Notifikasi</div>
          <h2 className="page-title">Kelola Jenis Pengiriman</h2>
          <div className="text-secondary">
            Pengaturan berlaku untuk yayasan yang sedang aktif. Jenis yang dinonaktifkan
            tidak dikirim dan tercatat di Log Pengiriman sebagai <em>dilewati</em> beserta alasannya.
            Pengaturan per jenis menang atas pengaturan Semua Jenis — misalnya semua email
            dimatikan, tetapi reminder WhatsApp tetap jalan.
          </div>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          {renderChannel('email', 'Email (Mandrill)',
            'Matikan "Semua Jenis" bila yayasan menolak layanan email sama sekali.')}
          {renderChannel('whatsapp', 'WhatsApp (Meta / MessageBird)',
            'Reminder pembayaran dikirim ke nomor wali murid yang diisi saat pengiriman.')}
        </div>
      </div>
    </AuthLayout>
  );
}
