'use client';

import { useEffect, useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertSuccess } from '@/lib/alert';

export default function SendEmailPage() {
  const [status, setStatus] = useState(null);
  const [form, setForm] = useState({ to: '', to_name: '', subject: '', text: '' });
  const [sending, setSending] = useState(false);

  useEffect(() => {
    api.getNotificationStatus()
      .then((res) => setStatus(res?.data || res))
      .catch(() => setStatus(null));
  }, []);

  const set = (key) => (e) => setForm((f) => ({ ...f, [key]: e.target.value }));

  const handleSubmit = async (e) => {
    e.preventDefault();
    setSending(true);
    try {
      const res = await api.sendEmail(form);
      const data = res?.data || res;
      if (data.status === 'sent') {
        alertSuccess(`Email terkirim ke ${data.recipient} via Mandrill`);
        setForm({ to: '', to_name: '', subject: '', text: '' });
      } else {
        alertError('Email gagal dikirim, lihat Log Pengiriman untuk detail respons Mandrill');
      }
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal mengirim email');
    } finally {
      setSending(false);
    }
  };

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Notifikasi</div>
          <h2 className="page-title">Kirim Email</h2>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          {status && !status.email_configured && (
            <div className="alert alert-warning">
              Email belum dikonfigurasi. Isi <code>MANDRILL_API_KEY</code> dan{' '}
              <code>MAIL_FROM_EMAIL</code> di file <code>api/.env</code>, lalu restart API.
            </div>
          )}
          {status?.email_configured && (
            <div className="alert alert-success">
              Mandrill terhubung, pengirim: {status.email_from}
            </div>
          )}
          <div className="card">
            <div className="card-body">
              <form onSubmit={handleSubmit}>
                <div className="row">
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Email Tujuan</label>
                    <input type="email" className="form-control" required value={form.to} onChange={set('to')} placeholder="orangtua@email.com" />
                  </div>
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Nama Penerima</label>
                    <input type="text" className="form-control" value={form.to_name} onChange={set('to_name')} />
                  </div>
                </div>
                <div className="mb-3">
                  <label className="form-label">Subjek</label>
                  <input type="text" className="form-control" required value={form.subject} onChange={set('subject')} />
                </div>
                <div className="mb-3">
                  <label className="form-label">Isi Email</label>
                  <textarea className="form-control" rows={8} required value={form.text} onChange={set('text')} />
                </div>
                <button type="submit" className="btn btn-primary" disabled={sending}>
                  {sending ? 'Mengirim...' : 'Kirim Email'}
                </button>
              </form>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
