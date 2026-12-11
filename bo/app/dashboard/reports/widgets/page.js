'use client';

import { useEffect, useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';

const KEYS = [
  'siswa_per_unit', 'siswa_per_kelas', 'pendaftar_per_bulan',
  'karyawan_per_unit', 'notifikasi_per_status',
];
const EMPTY = {
  key: 'siswa_per_unit', title: '', chart_type: 'bar', sort_order: 0,
  is_active: true, role_ids: [], permission_ids: [],
};
const listOf = (res) => {
  const body = res?.data && !Array.isArray(res.data) ? res.data : res;
  return body?.data || (Array.isArray(body) ? body : []);
};

export default function ReportWidgetsPage() {
  const [widgets, setWidgets] = useState([]);
  const [roles, setRoles] = useState([]);
  const [permissions, setPermissions] = useState([]);
  const [form, setForm] = useState(null);
  const [loading, setLoading] = useState(true);

  const load = () => {
    setLoading(true);
    api.getReportWidgetsManage()
      .then((res) => setWidgets(res?.data || res || []))
      .catch(() => alertError('Gagal memuat widget'))
      .finally(() => setLoading(false));
  };

  useEffect(() => {
    load();
    api.getRoles('?page=1&per_page=100').then((res) => setRoles(listOf(res))).catch(() => {});
    api.getPermissions('?page=1&per_page=100').then((res) => setPermissions(listOf(res))).catch(() => {});
  }, []);

  const set = (key) => (e) =>
    setForm((f) => ({ ...f, [key]: e.target.type === 'checkbox' ? e.target.checked : e.target.value }));

  const toggleId = (field, id) => (e) =>
    setForm((f) => ({
      ...f,
      [field]: e.target.checked
        ? [...(f[field] || []), id]
        : (f[field] || []).filter((x) => x !== id),
    }));

  const handleSave = async (e) => {
    e.preventDefault();
    try {
      const payload = { ...form, sort_order: Number(form.sort_order) || 0 };
      if (form.id) {
        await api.updateReportWidget(form.id, payload);
        alertSuccess('Widget diperbarui');
      } else {
        await api.createReportWidget(payload);
        alertSuccess('Widget dibuat');
      }
      setForm(null);
      load();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menyimpan widget');
    }
  };

  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(`Hapus widget "${item.title}"?`, '');
    if (!confirmed) return;
    try {
      await api.deleteReportWidget(item.id);
      alertSuccess('Widget dihapus');
      load();
    } catch (err) {
      alertError(err.response?.data?.error || 'Gagal menghapus widget');
    }
  };

  if (loading && widgets.length === 0) {
    return (
      <AuthLayout>
        <Loader title="Loading Kelola Grafik...." />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Reporting</div>
          <h2 className="page-title">Kelola Grafik</h2>
          <div className="text-secondary">
            Atur grafik apa saja yang tampil di halaman Reporting dan role/permission
            mana yang boleh melihatnya. Role & permission dikosongkan = tampil untuk semua.
          </div>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          <button className="btn btn-primary mb-3" onClick={() => setForm({ ...EMPTY })}>
            Tambah Grafik
          </button>

          {form && (
            <div className="card mb-3">
              <div className="card-body">
                <form onSubmit={handleSave}>
                  <div className="row">
                    <div className="col-md-4 mb-3">
                      <label className="form-label">Sumber Data (key)</label>
                      <input className="form-control" list="widget-keys" required value={form.key} onChange={set('key')} />
                      <datalist id="widget-keys">
                        {KEYS.map((k) => <option key={k} value={k} />)}
                      </datalist>
                    </div>
                    <div className="col-md-4 mb-3">
                      <label className="form-label">Judul</label>
                      <input className="form-control" required value={form.title} onChange={set('title')} />
                    </div>
                    <div className="col-md-2 mb-3">
                      <label className="form-label">Tipe Grafik</label>
                      <select className="form-select" value={form.chart_type} onChange={set('chart_type')}>
                        <option value="bar">Bar</option>
                        <option value="line">Line</option>
                        <option value="pie">Pie</option>
                        <option value="donut">Donut</option>
                      </select>
                    </div>
                    <div className="col-md-2 mb-3">
                      <label className="form-label">Urutan</label>
                      <input type="number" className="form-control" value={form.sort_order} onChange={set('sort_order')} />
                    </div>
                  </div>
                  <div className="row">
                    <div className="col-md-6 mb-3">
                      <label className="form-label">Role yang Boleh Melihat</label>
                      <div className="border rounded p-2" style={{ maxHeight: 160, overflowY: 'auto' }}>
                        {roles.map((role) => (
                          <label className="form-check" key={role.id}>
                            <input type="checkbox" className="form-check-input"
                              checked={(form.role_ids || []).includes(role.id)}
                              onChange={toggleId('role_ids', role.id)} />
                            <span className="form-check-label">{role.name}</span>
                          </label>
                        ))}
                      </div>
                    </div>
                    <div className="col-md-6 mb-3">
                      <label className="form-label">Permission yang Boleh Melihat</label>
                      <div className="border rounded p-2" style={{ maxHeight: 160, overflowY: 'auto' }}>
                        {permissions.map((perm) => (
                          <label className="form-check" key={perm.id}>
                            <input type="checkbox" className="form-check-input"
                              checked={(form.permission_ids || []).includes(perm.id)}
                              onChange={toggleId('permission_ids', perm.id)} />
                            <span className="form-check-label">{perm.code || perm.name}</span>
                          </label>
                        ))}
                      </div>
                    </div>
                  </div>
                  <label className="form-check mb-3">
                    <input type="checkbox" className="form-check-input" checked={!!form.is_active} onChange={set('is_active')} />
                    <span className="form-check-label">Aktif</span>
                  </label>
                  <div className="d-flex gap-2">
                    <button type="submit" className="btn btn-primary">Simpan</button>
                    <button type="button" className="btn" onClick={() => setForm(null)}>Batal</button>
                  </div>
                </form>
              </div>
            </div>
          )}

          <div className="card">
            <CardHeader title="Widget Grafik Yayasan Ini" />
            <div className="table-responsive">
              <table className="table table-vcenter card-table table-striped">
                <thead>
                  <tr>
                    <th>Judul</th><th>Key</th><th>Tipe</th><th>Pembatasan</th><th>Status</th><th className="w-1"></th>
                  </tr>
                </thead>
                <tbody>
                  {widgets.map((item) => (
                    <tr key={item.id}>
                      <td>{item.title}</td>
                      <td><code>{item.key}</code></td>
                      <td>{item.chart_type}</td>
                      <td className="text-secondary">
                        {item.role_ids?.length || item.permission_ids?.length
                          ? `${item.role_ids?.length || 0} role, ${item.permission_ids?.length || 0} permission`
                          : 'Semua user'}
                      </td>
                      <td>
                        <span className={`badge ${item.is_active ? 'bg-green-lt' : 'bg-secondary-lt'}`}>
                          {item.is_active ? 'Aktif' : 'Nonaktif'}
                        </span>
                      </td>
                      <td>
                        <div className="d-flex gap-1">
                          <button className="btn btn-sm" onClick={() => setForm({ ...item })}>Edit</button>
                          <button className="btn btn-sm btn-outline-danger" onClick={() => handleDelete(item)}>Hapus</button>
                        </div>
                      </td>
                    </tr>
                  ))}
                  {widgets.length === 0 && (
                    <tr><td colSpan={6} className="text-center text-secondary">Belum ada widget</td></tr>
                  )}
                </tbody>
              </table>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
