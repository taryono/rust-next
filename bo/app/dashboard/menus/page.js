'use client';

import { useState, useEffect, useCallback } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';
import useModalStore from '@/store/modalStore';
import useAuthStore from '@/store/authStore';
import CardHeader from '@/components/ui/CardHeader';
import Loader from '@/components/ui/Loader';

// Halaman Kelola Menu (admin): mengatur menu apa saja yang tampil di
// sidebar tiap portal. Menu disimpan di tabel menus; menu tanpa
// pembatasan role/permission tampil untuk semua user login.
// Bila tabel kosong, sidebar jatuh ke config statis tree_menu.js.
export default function Menus() {
  const { openModal } = useModalStore();
  const fetchMenus = useAuthStore((state) => state.fetchMenus);
  const [menus, setMenus] = useState([]);
  const [loading, setLoading] = useState(true);
  const [search, setSearch] = useState('');
  // Menu grup yang sedang dilipat (id -> true). Kosong = semua terbuka.
  const [collapsed, setCollapsed] = useState({});

  const loadMenus = useCallback(async () => {
    try {
      const response = await api.getMenus('?page=1&per_page=100');
      const body =
        response?.data && !Array.isArray(response.data) ? response.data : response;
      setMenus(Array.isArray(body?.data) ? body.data : []);
    } catch (err) {
      console.error('Error:', err);
      alertError('Gagal memuat daftar menu');
    } finally {
      setLoading(false);
    }
  }, []);

  useEffect(() => {
    loadMenus();
  }, [loadMenus]);

  // Setelah menu berubah, segarkan daftar + sidebar user saat ini.
  const refreshAll = useCallback(() => {
    loadMenus();
    fetchMenus?.();
  }, [loadMenus, fetchMenus]);

  const handleEdit = async (menu) => {
    try {
      const response = await api.getMenuById(menu.id);
      const detail = response?.data || response;
      openModal('add-menu', detail, refreshAll);
    } catch (err) {
      alertError(err.response?.data?.message || 'Gagal memuat detail menu');
    }
  };

  const handleDelete = async (menu) => {
    const result = await alertConfirm(
      'Hapus Menu?',
      `Menu "${menu.label}" akan dihapus dari sidebar.`
    );
    if (!result.isConfirmed) return;

    try {
      await api.deleteMenu(menu.id);
      alertSuccess('Berhasil', 'Menu berhasil dihapus');
      refreshAll();
    } catch (err) {
      alertError('Gagal', err.response?.data?.message || 'Gagal menghapus menu');
    }
  };

  // Susun baris tabel mengikuti struktur pohon dari parent_id:
  // induk dulu, lalu anak-anaknya menjorok ke dalam (depth).
  // Contoh: Honorer (parent_id 114) tampil di bawah grup 114.
  const buildRows = (items) => {
    const rows = [];
    const byParent = new Map();
    items.forEach((item) => {
      const key = item.parent_id ?? null;
      if (!byParent.has(key)) byParent.set(key, []);
      byParent.get(key).push(item);
    });
    byParent.forEach((list) =>
      list.sort((a, b) => (a.sort_order || 0) - (b.sort_order || 0) || a.id - b.id)
    );
    const walk = (parentId, depth) => {
      (byParent.get(parentId) || []).forEach((item) => {
        const children = byParent.get(item.id) || [];
        rows.push({ ...item, depth, childCount: children.length });
        // Anak grup yang dilipat disembunyikan, kecuali saat mencari
        // (hasil pencarian harus tetap kelihatan).
        if (!collapsed[item.id] || search) {
          walk(item.id, depth + 1);
        }
      });
    };
    walk(null, 0);
    // Menu yatim (induknya tidak ada di daftar) tetap ditampilkan.
    const shown = new Set(rows.map((r) => r.id));
    items
      .filter((item) => !shown.has(item.id))
      .forEach((item) => rows.push({ ...item, depth: 0, childCount: 0 }));
    return rows;
  };

  const rows = buildRows(menus).filter(
    (menu) =>
      !search ||
      menu.label.toLowerCase().includes(search.toLowerCase()) ||
      (menu.href || '').toLowerCase().includes(search.toLowerCase())
  );

  const toggleCollapse = (id) =>
    setCollapsed((prev) => ({ ...prev, [id]: !prev[id] }));

  const contextBadge = (context) => {
    const map = {
      global: ['bg-blue-lt', 'Semua portal'],
      bo: ['bg-purple-lt', 'Back Office'],
      portal: ['bg-green-lt', 'Portal Siswa/Ortu'],
      onboarding: ['bg-orange-lt', 'Onboarding/PMB'],
    };
    const [cls, label] = map[context] || ['bg-secondary-lt', context || 'Semua portal'];
    return <span className={`badge ${cls}`}>{label}</span>;
  };

  if (loading && menus.length === 0) {
    return (
      <AuthLayout>
        <Loader title={'Loading Menus....'} />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page">
        <div className="page-wrapper">
          <div className="page-header d-print-none">
            <div className="container-xl">
              <div className="row g-2 align-items-center">
                <div className="col">
                  <div className="page-pretitle">Overview</div>
                  <h2 className="page-title">Kelola Menu</h2>
                </div>
                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button
                      className="btn btn-primary d-none d-sm-inline-block"
                      onClick={() => openModal('add-menu', null, refreshAll)}
                    >
                      <i className="ti ti-plus me-1"></i>
                      Tambah Menu
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <div className="page-body">
            <div className="container-xl">
              <div className="card">
                <CardHeader title="Menu Sidebar" />
                <div className="card-body border-bottom py-3">
                  <div className="d-flex">
                    <div className="text-muted">
                      {menus.length} menu terdaftar. Menu tanpa pembatasan
                      role/permission tampil untuk semua user login.
                    </div>
                    <div className="ms-auto text-muted">
                      <input
                        className="form-control form-control-sm"
                        placeholder="Cari menu..."
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                      />
                    </div>
                  </div>
                </div>
                <div className="table-responsive">
                  <table className="table card-table table-vcenter text-nowrap">
                    <thead>
                      <tr>
                        <th>Menu</th>
                        <th>Href</th>
                        <th>Portal</th>
                        <th>Urutan</th>
                        <th>Status</th>
                        <th className="w-1"></th>
                      </tr>
                    </thead>
                    <tbody>
                      {rows.map((menu) => (
                        <tr key={menu.id}>
                          <td>
                            <span style={{ paddingLeft: menu.depth * 24 }}>
                              {menu.childCount > 0 ? (
                                <button
                                  type="button"
                                  className="btn btn-sm btn-ghost-secondary btn-icon me-1"
                                  onClick={() => toggleCollapse(menu.id)}
                                  title={collapsed[menu.id] ? 'Buka submenu' : 'Lipat submenu'}
                                >
                                  <i
                                    className={
                                      collapsed[menu.id] && !search
                                        ? 'ti ti-chevron-right'
                                        : 'ti ti-chevron-down'
                                    }
                                  ></i>
                                </button>
                              ) : menu.depth > 0 ? (
                                <i className="ti ti-corner-down-right text-muted me-1"></i>
                              ) : (
                                <span className="me-4"></span>
                              )}
                              <i className={`${menu.icon || 'ti ti-package'} me-2`}></i>
                              <span className="fw-semibold">{menu.label}</span>{' '}
                              <code className="small text-muted">{menu.key}</code>
                              {menu.childCount > 0 && (
                                <span className="badge bg-secondary-lt ms-2">
                                  {menu.childCount} submenu
                                </span>
                              )}
                            </span>
                          </td>
                          <td className="text-muted">{menu.href || '— grup —'}</td>
                          <td>{contextBadge(menu.menu_context)}</td>
                          <td>{menu.sort_order}</td>
                          <td>
                            {menu.is_active ? (
                              <span className="badge bg-green-lt">Aktif</span>
                            ) : (
                              <span className="badge bg-red-lt">Nonaktif</span>
                            )}
                          </td>
                          <td>
                            <div className="btn-list flex-nowrap">
                              <button
                                className="btn btn-sm btn-outline-primary"
                                onClick={() => handleEdit(menu)}
                              >
                                Edit
                              </button>
                              <button
                                className="btn btn-sm btn-outline-danger"
                                onClick={() => handleDelete(menu)}
                              >
                                Hapus
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                      {rows.length === 0 && (
                        <tr>
                          <td colSpan={6} className="text-center text-muted py-4">
                            Belum ada menu di database. Sidebar memakai config
                            statis tree_menu.js. Jalankan api/seed_menus.sql
                            atau tambah menu pertama lewat tombol Tambah Menu.
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
