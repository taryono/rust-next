'use client';

import { useEffect, useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertSuccess } from '@/lib/alert';

export default function SendWhatsAppPage() {
  const [status, setStatus] = useState(null);
  const [form, setForm] = useState({ to: '', message: '', provider: '', template_name: '', template_params: '' });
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
      const payload = { to: form.to, message: form.message || undefined };
      if (form.provider) payload.provider = form.provider;
      if (form.template_name) {
        payload.template_name = form.template_name;
        payload.template_params = form.template_params
          ? form.template_params.split(',').map((p) => p.trim())
          : [];
      }
      const res = await api.sendWhatsApp(payload);
      const data = res?.data || res;
      if (data.status === 'sent') {
        alertSuccess(`WhatsApp terkirim ke ${data.recipient} via ${data.provider}`);
        setForm({ to: '', message: '', provider: form.provider, template_name: '', template_params: '' });
      } else {
        alertError('WhatsApp gagal dikirim, lihat Log Pengiriman untuk detail respons provider');
      }
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal mengirim WhatsApp');
    } finally {
      setSending(false);
    }
  };

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Notifikasi</div>
          <h2 className="page-title">Kirim WhatsApp</h2>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          {status && !status.whatsapp_configured && (
            <div className="alert alert-warning">
              WhatsApp belum dikonfigurasi. Isi kredensial Meta (<code>WHATSAPP_META_ACCESS_TOKEN</code>,{' '}
              <code>WHATSAPP_META_PHONE_NUMBER_ID</code>) atau MessageBird (<code>MESSAGEBIRD_ACCESS_KEY</code>,{' '}
              <code>MESSAGEBIRD_WORKSPACE_ID</code>, <code>MESSAGEBIRD_CHANNEL_ID</code>) di file{' '}
              <code>api/.env</code>, lalu restart API.
            </div>
          )}
          {status?.whatsapp_configured && (
            <div className="alert alert-success">
              WhatsApp terhubung, provider aktif: {status.whatsapp_provider}
              {status.whatsapp_meta_ready ? ' · Meta siap' : ''}
              {status.whatsapp_messagebird_ready ? ' · MessageBird siap' : ''}
            </div>
          )}
          <div className="card">
            <div className="card-body">
              <form onSubmit={handleSubmit}>
                <div className="row">
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Nomor WhatsApp Tujuan</label>
                    <input type="text" className="form-control" required value={form.to} onChange={set('to')} placeholder="081234567890 atau 6281234567890" />
                  </div>
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Provider</label>
                    <select className="form-select" value={form.provider} onChange={set('provider')}>
                      <option value="">Sesuai konfigurasi API</option>
                      <option value="meta">Meta Cloud API</option>
                      <option value="messagebird">MessageBird</option>
                    </select>
                  </div>
                </div>
                <div className="mb-3">
                  <label className="form-label">Pesan</label>
                  <textarea className="form-control" rows={5} value={form.message} onChange={set('message')} placeholder="Isi pesan teks (untuk Meta, hanya dalam jendela 24 jam setelah penerima membalas)" />
                </div>
                <div className="row">
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Nama Template (opsional)</label>
                    <input type="text" className="form-control" value={form.template_name} onChange={set('template_name')} placeholder="untuk pesan pertama di luar jendela 24 jam" />
                  </div>
                  <div className="col-md-6 mb-3">
                    <label className="form-label">Parameter Template</label>
                    <input type="text" className="form-control" value={form.template_params} onChange={set('template_params')} placeholder="pisahkan dengan koma" />
                  </div>
                </div>
                <button type="submit" className="btn btn-primary" disabled={sending}>
                  {sending ? 'Mengirim...' : 'Kirim WhatsApp'}
                </button>
              </form>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
