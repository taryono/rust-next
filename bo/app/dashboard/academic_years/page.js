'use client';

import { useState } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination';
import useModalStore from '@/store/modalStore';
import CardHeader from '@/components/ui/CardHeader';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';
import Loader from '@/components/ui/Loader';

export default function AcademicYears() {
  const { openModal } = useModalStore();
  const {
    data: academicYears,
    loading,
    pagination,
    filters,
    goToPage,
    changePerPage,
    updateFilters,
    refresh,
  } = usePagination(api.getAcademicYears);

  const [viewMode, setViewMode] = useState('grid');

  const formatDate = (value) => {
    if (!value) return '-';
    const date = new Date(value);
    if (Number.isNaN(date.getTime())) return value;
    return date.toLocaleDateString('id-ID', {
      day: 'numeric',
      month: 'long',
      year: 'numeric',
    });
  };

  const handleDelete = async (academicYear) => {
    const result = await alertConfirm(
      'Hapus Tahun Ajaran?',
      `Tahun ajaran "${academicYear.name}" akan dihapus.`
    );
    if (!result.isConfirmed) return;

    try {
      await api.deleteAcademicYear(academicYear.id);
      alertSuccess('Berhasil', 'Tahun ajaran berhasil dihapus');
      refresh();
    } catch (err) {
      alertError(
        'Gagal',
        err.response?.data?.message || 'Gagal menghapus tahun ajaran'
      );
    }
  };

  if (loading && academicYears.length === 0) {
    return (
      <AuthLayout>
        <Loader title={'Loading Academic Years....'} />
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
                  <h2 className="page-title">Tahun Ajaran</h2>
                </div>

                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button
                      className="btn btn-primary d-none d-sm-inline-block"
                      onClick={() => openModal('add-academic-year', null, refresh)}
                    >
                      <svg xmlns="http://www.w3.org/2000/svg" className="icon" width="24" height="24" viewBox="0 0 24 24" strokeWidth="2" stroke="currentColor" fill="none" strokeLinecap="round" strokeLinejoin="round">
                        <path stroke="none" d="M0 0h24v24H0z" fill="none" />
                        <path d="M12 5l0 14" />
                        <path d="M5 12l14 0" />
                      </svg>
                      Tambah Tahun Ajaran
                    </button>
                  </div>
                </div>
              </div>
            </div>
          </div>

          {/* Body */}
          <div className="page-body">
            <div className="container-xl">
              <div className="card">
                <CardHeader title={'Tahun Ajaran'} viewMode={viewMode} onViewModeChange={setViewMode} />

                {/* Filters */}
                <div className="card-body border-bottom py-3">
                  <div className="d-flex">
                    <div className="text-secondary">
                      Show
                      <div className="mx-2 d-inline-block">
                        <select
                          className="form-select form-select-sm"
                          value={pagination.perPage}
                          onChange={(e) => changePerPage(Number(e.target.value))}
                        >
                          <option value="5">5</option>
                          <option value="10">10</option>
                          <option value="20">20</option>
                          <option value="50">50</option>
                        </select>
                      </div>
                      entries
                    </div>

                    <div className="ms-auto">
                      <input
                        type="text"
                        className="form-control form-control-sm"
                        placeholder="Cari tahun ajaran..."
                        value={filters.search}
                        onChange={(e) => updateFilters({ search: e.target.value })}
                      />
                    </div>
                  </div>
                </div>

                {viewMode === 'grid' && (
                  <div className="card-body">
                    <div className="row row-cards">
                      {academicYears.map((academicYear) => (
                        <div key={academicYear.id} className="col-md-6 col-lg-4">
                          <div className="card card-sm">
                            <div className="card-body">
                              <div className="d-flex align-items-center mb-3">
                                <span className="avatar avatar-lg rounded me-3 bg-blue-lt">
                                  <i className="ti ti-calendar"></i>
                                </span>
                                <div className="flex-fill">
                                  <div className="font-weight-medium">{academicYear.name}</div>
                                  <div className="text-secondary small">
                                    {formatDate(academicYear.start_date)} – {formatDate(academicYear.end_date)}
                                  </div>
                                </div>
                                {academicYear.is_active ? (
                                  <span className="badge bg-green-lt">Aktif</span>
                                ) : (
                                  <span className="badge bg-secondary-lt">Tidak Aktif</span>
                                )}
                              </div>
                              <div className="btn-list">
                                <button
                                  className="btn btn-sm btn-outline-primary"
                                  onClick={() => openModal('add-academic-year', academicYear, refresh)}
                                >
                                  Edit
                                </button>
                                <button
                                  className="btn btn-sm btn-outline-danger"
                                  onClick={() => handleDelete(academicYear)}
                                >
                                  Hapus
                                </button>
                              </div>
                            </div>
                          </div>
                        </div>
                      ))}
                      {academicYears.length === 0 && (
                        <div className="col-12 text-center text-secondary py-4">
                          Belum ada data tahun ajaran.
                        </div>
                      )}
                    </div>
                  </div>
                )}

                {viewMode === 'table' && (
                  <div className="table-responsive">
                    <table className="table table-vcenter card-table table-striped">
                      <thead>
                        <tr>
                          <th>Tahun Ajaran</th>
                          <th>Tanggal Mulai</th>
                          <th>Tanggal Selesai</th>
                          <th>Status</th>
                          <th className="w-1"></th>
                        </tr>
                            <ColumnFilterRow
                              columns={[
                                { key: 'name', label: 'Tahun Ajaran', type: 'text' },
                                { key: 'start_date', label: 'Tanggal Mulai', type: 'date' },
                                { key: 'end_date', label: 'Tanggal Selesai', type: 'date' },
                                { key: 'is_active', label: 'Status', type: 'select', options: [{ id: 1, name: 'Aktif' }, { id: 0, name: 'Tidak Aktif' }] },
                              ]}
                              onSearch={(filters) => updateFilters(filters)}
                            />
                      </thead>
                      <tbody>
                        {academicYears.map((academicYear) => (
                          <tr key={academicYear.id}>
                            <td>
                              <div className="font-weight-medium">{academicYear.name}</div>
                            </td>
                            <td className="text-secondary">{formatDate(academicYear.start_date)}</td>
                            <td className="text-secondary">{formatDate(academicYear.end_date)}</td>
                            <td>
                              {academicYear.is_active ? (
                                <span className="badge bg-green-lt">Aktif</span>
                              ) : (
                                <span className="badge bg-secondary-lt">Tidak Aktif</span>
                              )}
                            </td>
                            <td>
                              <div className="btn-list flex-nowrap">
                                <button
                                  className="btn btn-sm btn-outline-primary"
                                  onClick={() => openModal('add-academic-year', academicYear, refresh)}
                                >
                                  Edit
                                </button>
                                <button
                                  className="btn btn-sm btn-outline-danger"
                                  onClick={() => handleDelete(academicYear)}
                                >
                                  Hapus
                                </button>
                              </div>
                            </td>
                          </tr>
                        ))}
                        {academicYears.length === 0 && (
                          <tr>
                            <td colSpan="5" className="text-center text-secondary py-4">
                              Belum ada data tahun ajaran.
                            </td>
                          </tr>
                        )}
                      </tbody>
                    </table>
                  </div>
                )}

                {/* Pagination Component */}
                <Pagination pagination={pagination} onPageChange={goToPage} />
              </div>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
