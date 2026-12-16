'use client';

import { useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';

const TYPES = [
  'verifikasi_registrasi', 'reset_password', 'va_registrasi', 'va_uang_pangkal', 'va_spp',
  'pembayaran_sukses', 'reminder_pembayaran',
];
const EMPTY = {
  channel: 'email', type: 'va_spp', name: '', subject: '', body: '',
  provider_template_name: '', provider_template_language: 'id', is_active: true,
};

export default function NotificationTemplatesPage() {
  const { data: templates, loading, pagination, refresh, goToPage, updateFilters } =
    usePagination(api.getNotificationTemplates);
  const [form, setForm] = useState(null); // null = form tertutup
  const [testTo, setTestTo] = useState('');
  const [saving, setSaving] = useState(false);

  const set = (key) => (e) =>
    setForm((f) => ({ ...f, [key]: e.target.type === 'checkbox' ? e.target.checked : e.target.value }));

  const handleSave = async (e) => {
    e.preventDefault();
    setSaving(true);
    try {
      const payload = { ...form, subject: form.channel === 'email' ? form.subject : null };
      if (form.id) {
        await api.updateNotificationTemplate(form.id, payload);
        alertSuccess('Template diperbarui');
      } else {
        await api.createNotificationTemplate(payload);
        alertSuccess('Template dibuat untuk yayasan Anda');
      }
      setForm(null);
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menyimpan template');
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(
      `Hapus template "${item.name}"?`,
      'Yayasan akan kembali memakai template bawaan yayasan 1.'
    );
    if (!confirmed) return;
    try {
      await api.deleteNotificationTemplate(item.id);
      alertSuccess('Template dihapus');
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || 'Gagal menghapus template');
    }
  };

  const handleTest = async (item) => {
    if (!testTo) {
      alertError('Isi dulu tujuan uji coba (email/nomor WhatsApp Anda)');
      return;
    }
    const variables = Object.fromEntries((item.variables || []).map((v) => [v, `[${v}]`]));
    try {
      const res = await api.sendNotificationTemplate({
        channel: item.channel, type: item.type, to: testTo, variables,
      });
      const data = res?.data || res;
      if (data.status === 'sent') alertSuccess(`Uji coba terkirim ke ${data.recipient}`);
      else alertError('Uji coba gagal, lihat Log Pengiriman');
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal kirim uji coba');
    }
  };

  if (loading && templates.length === 0) {
    return (
      <AuthLayout>
        <Loader title="Loading Template...." />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Notifikasi</div>
          <h2 className="page-title">Template Notifikasi</h2>
          <div className="text-secondary">
            Template milik yayasan yang sedang aktif. Yayasan tanpa template sendiri
            otomatis memakai template bawaan yayasan 1. Variabel ditulis {'{{nama}}'},
            {' {{va_number}}'}, {'{{nominal}}'}, {'{{jatuh_tempo}}'}, dan seterusnya.
          </div>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          <div className="d-flex gap-2 mb-3">
            <button className="btn btn-primary" onClick={() => setForm({ ...EMPTY })}>
              Tambah Template
            </button>
            <input
              className="form-control" style={{ maxWidth: 320 }}
              placeholder="Tujuan uji coba (email / nomor WA)"
              value={testTo} onChange={(e) => setTestTo(e.target.value)}
            />
          </div>

          {form && (
            <div className="card mb-3">
              <div className="card-body">
                <form onSubmit={handleSave}>
                  <div className="row">
                    <div className="col-md-3 mb-3">
                      <label className="form-label">Channel</label>
                      <select className="form-select" value={form.channel} onChange={set('channel')}>
                        <option value="email">Email</option>
                        <option value="whatsapp">WhatsApp</option>
                      </select>
                    </div>
                    <div className="col-md-3 mb-3">
                      <label className="form-label">Jenis Pesan</label>
                      <input className="form-control" list="template-types" required value={form.type} onChange={set('type')} />
                      <datalist id="template-types">
                        {TYPES.map((t) => <option key={t} value={t} />)}
                      </datalist>
                    </div>
                    <div className="col-md-6 mb-3">
                      <label className="form-label">Nama Template</label>
                      <input className="form-control" required value={form.name} onChange={set('name')} />
                    </div>
                  </div>
                  {form.channel === 'email' && (
                    <div className="mb-3">
                      <label className="form-label">Subjek</label>
                      <input className="form-control" value={form.subject || ''} onChange={set('subject')} />
                    </div>
                  )}
                  <div className="mb-3">
                    <label className="form-label">Isi Template</label>
                    <textarea className="form-control" rows={6} required value={form.body} onChange={set('body')}
                      placeholder={'Halo {{nama}}, VA SPP Anda {{va_number}} sebesar {{nominal}} jatuh tempo {{jatuh_tempo}}.'} />
                  </div>
                  {form.channel === 'whatsapp' && (
                    <div className="row">
                      <div className="col-md-6 mb-3">
                        <label className="form-label">Nama Template di Meta/MessageBird</label>
                        <input className="form-control" value={form.provider_template_name || ''} onChange={set('provider_template_name')}
                          placeholder="kosongkan bila hanya pesan teks 24 jam" />
                      </div>
                      <div className="col-md-3 mb-3">
                        <label className="form-label">Bahasa Template</label>
                        <input className="form-control" value={form.provider_template_language || 'id'} onChange={set('provider_template_language')} />
                      </div>
                    </div>
                  )}
                  <label className="form-check mb-3">
                    <input type="checkbox" className="form-check-input" checked={!!form.is_active} onChange={set('is_active')} />
                    <span className="form-check-label">Aktif</span>
                  </label>
                  <div className="d-flex gap-2">
                    <button type="submit" className="btn btn-primary" disabled={saving}>
                      {saving ? 'Menyimpan...' : 'Simpan Template'}
                    </button>
                    <button type="button" className="btn" onClick={() => setForm(null)}>Batal</button>
                  </div>
                </form>
              </div>
            </div>
          )}

          <div className="card">
            <CardHeader title="Template Yayasan Ini" />
            <div className="table-responsive">
              <table className="table table-vcenter card-table table-striped">
                <thead>
                  <tr>
                    <th className="w-1">No</th>
                    <th>Channel</th>
                    <th>Jenis</th>
                    <th>Nama</th>
                    <th>Variabel</th>
                    <th>Status</th>
                    <th className="w-1"></th>
                  </tr>
                  <ColumnFilterRow
                    leadingEmpty={1}
                    columns={[
                      {
                        key: 'channel', label: 'Channel', type: 'select',
                        options: [{ id: 'email', name: 'Email' }, { id: 'whatsapp', name: 'WhatsApp' }],
                      },
                      { key: 'type', label: 'Jenis', type: 'text' },
                      { key: 'name', label: 'Nama', type: 'text' },
                      { key: 'body', label: 'Isi', type: 'text' },
                      {
                        key: 'is_active', label: 'Status', type: 'select',
                        options: [{ id: '1', name: 'Aktif' }, { id: '0', name: 'Nonaktif' }],
                      },
                    ]}
                    onSearch={(filters) => updateFilters(filters)} trailingEmpty={2}
                  />
                </thead>
                <tbody>
                  {templates.map((item, index) => (
                    <tr key={item.id}>
                      <td className="text-secondary">{(pagination.page - 1) * pagination.perPage + index + 1}</td>
                      <td>{item.channel === 'email' ? 'Email' : 'WhatsApp'}</td>
                      <td><code>{item.type}</code></td>
                      <td>{item.name}</td>
                      <td className="text-secondary">{(item.variables || []).join(', ')}</td>
                      <td>
                        <span className={`badge ${item.is_active ? 'bg-green-lt' : 'bg-secondary-lt'}`}>
                          {item.is_active ? 'Aktif' : 'Nonaktif'}
                        </span>
                      </td>
                      <td>
                        <div className="d-flex gap-1">
                          <button className="btn btn-sm" onClick={() => handleTest(item)}>Uji Kirim</button>
                          <button className="btn btn-sm" onClick={() => setForm({ ...item })}>Edit</button>
                          <button className="btn btn-sm btn-outline-danger" onClick={() => handleDelete(item)}>Hapus</button>
                        </div>
                      </td>
                    </tr>
                  ))}
                  {templates.length === 0 && (
                    <tr>
                      <td colSpan={7} className="text-center text-secondary">
                        Belum ada template untuk yayasan ini — pengiriman memakai template bawaan yayasan 1.
                      </td>
                    </tr>
                  )}
                </tbody>
              </table>
            </div>
            <Pagination currentPage={pagination.page} totalPages={pagination.totalPages} onPageChange={goToPage} />
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
