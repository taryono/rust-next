'use client';

import { useState, useEffect, useCallback } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination';
import CardHeader from '@/components/ui/CardHeader';
import Loader from '@/components/ui/Loader';
import TableFilters from '@/components/ui/TableFilters';

// Halaman setting Role Permissions: pilih role, centang permission yang
// dimiliki role tersebut, lalu simpan. Layout mengikuti halaman Permissions.
export default function RolePermissions() {
  const {
    data: permissions,
    loading,
    pagination,
    filters,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getPermissions);

  const [viewMode, setViewMode] = useState('grid');
  const [roles, setRoles] = useState([]);
  const [selectedRoleId, setSelectedRoleId] = useState('');
  const [selectedIds, setSelectedIds] = useState(new Set());
  const [loadingRole, setLoadingRole] = useState(false);
  const [saving, setSaving] = useState(false);
  const [dirty, setDirty] = useState(false);

  // Daftar role untuk dropdown
  useEffect(() => {
    const fetchRoles = async () => {
      try {
        const response = await api.getRoles('?page=1&per_page=100');
        const list = response?.data?.data || response?.data || [];
        setRoles(Array.isArray(list) ? list : []);
        if (Array.isArray(list) && list.length > 0) {
          setSelectedRoleId(String(list[0].id));
        }
      } catch (err) {
        console.error('Error:', err);
        alertError('Gagal memuat daftar role');
      }
    };
    fetchRoles();
  }, []);

  // Permission yang dimiliki role terpilih
  const fetchRolePermissions = useCallback(async (roleId) => {
    if (!roleId) return;
    setLoadingRole(true);
    try {
      const response = await api.getRolePermissions(roleId);
      const ids = response?.data?.permission_ids || response?.permission_ids || [];
      setSelectedIds(new Set(ids));
      setDirty(false);
    } catch (err) {
      console.error('Error:', err);
      alertError('Gagal memuat permission role');
    } finally {
      setLoadingRole(false);
    }
  }, []);

  useEffect(() => {
    fetchRolePermissions(selectedRoleId);
  }, [selectedRoleId, fetchRolePermissions]);

  const togglePermission = (id) => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
    setDirty(true);
  };

  const selectVisible = () => {
    setSelectedIds((prev) => {
      const next = new Set(prev);
      permissions.forEach((p) => next.add(p.id));
      return next;
    });
    setDirty(true);
  };

  const clearAll = () => {
    setSelectedIds(new Set());
    setDirty(true);
  };

  const handleSave = async () => {
    if (!selectedRoleId) return;
    setSaving(true);
    try {
      await api.updateRolePermissions(selectedRoleId, Array.from(selectedIds));
      setDirty(false);
      alertSuccess('Permission role berhasil disimpan');
    } catch (err) {
      console.error('Error:', err);
      alertError(err.response?.data?.message || 'Gagal menyimpan permission role');
    } finally {
      setSaving(false);
    }
  };

  const getAvatarColor = (index) => {
    const colors = ['bg-blue-lt', 'bg-azure-lt', 'bg-indigo-lt', 'bg-purple-lt',
                   'bg-pink-lt', 'bg-red-lt', 'bg-orange-lt', 'bg-yellow-lt'];
    return colors[index % colors.length];
  };

  const getInitials = (name) => {
    return name?.split(/[\s._-]+/).filter(Boolean).map(n => n[0]).join('').toUpperCase().slice(0, 2) || '??';
  };

  const selectedRole = roles.find((r) => String(r.id) === String(selectedRoleId));

  if (loading && permissions.length === 0) {
    return (
      <AuthLayout>
        <Loader title={"Loading Role Permissions...."} />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page">
        <div className="page-wrapper">
          {/* Page header */}
          <div className="page-header d-print-none">
            <div className="container-xl">
              <div className="row g-2 align-items-center">
                <div className="col">
                  <div className="page-pretitle">Overview</div>
                  <h2 className="page-title">Role Permissions</h2>
                </div>
                <div className="col-auto ms-auto d-print-none">
                  <button
                    className="btn btn-primary"
                    onClick={handleSave}
                    disabled={!selectedRoleId || saving || loadingRole}
                  >
                    <i className="ti ti-device-floppy me-2"></i>
                    {saving ? 'Menyimpan...' : 'Simpan Perubahan'}
                    {dirty && !saving ? ' *' : ''}
                  </button>
                </div>
              </div>
            </div>
          </div>

          {/* Body */}
          <div className="page-body">
            <div className="container-xl">
              <div className="card">
                <CardHeader title={"Atur Permission per Role"} viewMode={viewMode} onViewModeChange={setViewMode} />

                {/* Pilih role */}
                <div className="card-body border-bottom">
                  <div className="row g-3 align-items-end">
                    <div className="col-md-4">
                      <label className="form-label">Role</label>
                      <select
                        className="form-select"
                        value={selectedRoleId}
                        onChange={(e) => setSelectedRoleId(e.target.value)}
                        disabled={loadingRole}
                      >
                        {roles.length === 0 && <option value="">Belum ada role</option>}
                        {roles.map((role) => (
                          <option key={role.id} value={role.id}>
                            {role.name}
                          </option>
                        ))}
                      </select>
                    </div>
                    <div className="col-md-4">
                      <span className="badge bg-primary-lt">
                        {selectedIds.size} permission dipilih
                        {selectedRole ? ` untuk role ${selectedRole.name}` : ''}
                      </span>
                      {loadingRole && (
                        <span className="text-secondary ms-2">Memuat permission role...</span>
                      )}
                    </div>
                    <div className="col-md-4 text-md-end">
                      <div className="btn-list">
                        <button className="btn btn-outline-primary" onClick={selectVisible} disabled={!selectedRoleId}>
                          Pilih semua di halaman ini
                        </button>
                        <button className="btn btn-outline-secondary" onClick={clearAll} disabled={!selectedRoleId}>
                          Kosongkan
                        </button>
                      </div>
                    </div>
                  </div>
                </div>

                {/* Filters */}
                <TableFilters
                  perPage={pagination.perPage}
                  onPerPageChange={changePerPage}
                  searchValue={filters.search || ''}
                  onSearchChange={(value) => updateFilters({ search: value })}
                  searchPlaceholder="Search permissions..."
                />

                {permissions.length === 0 && !loading && (
                  <div className="card-body">
                    <div className="empty">
                      <p className="empty-title">Belum ada permission</p>
                      <p className="empty-subtitle text-secondary">
                        Tambahkan permission dulu di halaman Permissions.
                      </p>
                    </div>
                  </div>
                )}

                {viewMode === 'grid' && permissions.length > 0 && (
                  <div className="card-body">
                    <div className="row row-cards">
                      {permissions.map((permission, index) => {
                        const checked = selectedIds.has(permission.id);
                        return (
                          <div key={permission.id} className="col-md-6 col-lg-4">
                            <div
                              className={`card card-sm ${checked ? 'border-primary' : ''}`}
                              role="button"
                              onClick={() => togglePermission(permission.id)}
                            >
                              <div className="card-body">
                                <div className="d-flex align-items-center mb-3">
                                  <span className={`avatar avatar-lg rounded me-3 ${getAvatarColor(index)}`}>
                                    {getInitials(permission.code || permission.name)}
                                  </span>
                                  <div className="flex-fill">
                                    <div className="font-weight-medium">{permission.name}</div>
                                    <div className="text-secondary small">{permission.code}</div>
                                  </div>
                                  <input
                                    type="checkbox"
                                    className="form-check-input"
                                    checked={checked}
                                    onChange={() => togglePermission(permission.id)}
                                    onClick={(e) => e.stopPropagation()}
                                  />
                                </div>
                                <div className="mb-2">
                                  {checked ? (
                                    <span className="badge bg-success-lt">Dimiliki role</span>
                                  ) : (
                                    <span className="badge bg-secondary-lt">Tidak dimiliki</span>
                                  )}
                                </div>
                              </div>
                            </div>
                          </div>
                        );
                      })}
                    </div>
                  </div>
                )}

                {viewMode === 'table' && permissions.length > 0 && (
                  <div className="table-responsive">
                    <table className="table table-vcenter card-table table-striped">
                      <thead>
                        <tr>
                          <th className="w-1"></th>
                          <th>Permission</th>
                          <th>Kode</th>
                          <th>Status</th>
                        </tr>
                      </thead>
                      <tbody>
                        {permissions.map((permission, index) => {
                          const checked = selectedIds.has(permission.id);
                          return (
                            <tr key={permission.id}>
                              <td>
                                <input
                                  type="checkbox"
                                  className="form-check-input"
                                  checked={checked}
                                  onChange={() => togglePermission(permission.id)}
                                />
                              </td>
                              <td>
                                <div className="d-flex py-1 align-items-center">
                                  <span className={`avatar avatar-sm me-2 ${getAvatarColor(index)}`}>
                                    {getInitials(permission.code || permission.name)}
                                  </span>
                                  <div className="flex-fill">
                                    <div className="font-weight-medium">{permission.name}</div>
                                  </div>
                                </div>
                              </td>
                              <td className="text-secondary">{permission.code}</td>
                              <td>
                                {checked ? (
                                  <span className="badge bg-success-lt">Dimiliki role</span>
                                ) : (
                                  <span className="badge bg-secondary-lt">Tidak dimiliki</span>
                                )}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                )}

                {/* Pagination Component */}
                <Pagination
                  pagination={pagination}
                  onPageChange={goToPage}
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
