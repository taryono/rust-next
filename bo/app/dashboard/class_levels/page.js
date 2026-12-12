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

export default function ClassLevels() {
  const { openModal } = useModalStore();
  const {
    data: classLevels,
    loading,
    pagination,
    filters,
    goToPage,
    changePerPage,
    updateFilters,
    refresh,
  } = usePagination(api.getClassLevels);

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

  const handleDelete = async (classLevel) => {
    const result = await alertConfirm(
      'Hapus Jenjang Kelas?',
      `Jenjang kelas "${classLevel.name}" akan dihapus.`
    );
    if (!result.isConfirmed) return;

    try {
      await api.deleteClassLevel(classLevel.id);
      alertSuccess('Berhasil', 'Jenjang kelas berhasil dihapus');
      refresh();
    } catch (err) {
      alertError(
        'Gagal',
        err.response?.data?.message || 'Gagal menghapus jenjang kelas'
      );
    }
  };

  if (loading && classLevels.length === 0) {
    return (
      <AuthLayout>
        <Loader title={'Loading Class Levels....'} />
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
                  <h2 className="page-title">Jenjang Kelas</h2>
                </div>

                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button
                      className="btn btn-primary d-none d-sm-inline-block"
                      onClick={() => openModal('add-class-level', null, refresh)}
                    >
                      <svg xmlns="http://www.w3.org/2000/svg" className="icon" width="24" height="24" viewBox="0 0 24 24" strokeWidth="2" stroke="currentColor" fill="none" strokeLinecap="round" strokeLinejoin="round">
                        <path stroke="none" d="M0 0h24v24H0z" fill="none" />
                        <path d="M12 5l0 14" />
                        <path d="M5 12l14 0" />
                      </svg>
                      Tambah Jenjang Kelas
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
                <CardHeader title={'Jenjang Kelas'} viewMode={viewMode} onViewModeChange={setViewMode} />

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
                        placeholder="Cari jenjang kelas..."
                        value={filters.search}
                        onChange={(e) => updateFilters({ search: e.target.value })}
                      />
                    </div>
                  </div>
                </div>

                {viewMode === 'grid' && (
                  <div className="card-body">
                    <div className="row row-cards">
                      {classLevels.map((classLevel) => (
                        <div key={classLevel.id} className="col-md-6 col-lg-4">
                          <div className="card card-sm">
                            <div className="card-body">
                              <div className="d-flex align-items-center mb-3">
                                <span className="avatar avatar-lg rounded me-3 bg-azure-lt">
                                  <i className="ti ti-stack-2"></i>
                                </span>
                                <div className="flex-fill">
                                  <div className="font-weight-medium">{classLevel.name}</div>
                                  <div className="text-secondary small">
                                    Dibuat {formatDate(classLevel.created_at)}
                                  </div>
                                </div>
                              </div>
                              <div className="btn-list">
                                <button
                                  className="btn btn-sm btn-outline-primary"
                                  onClick={() => openModal('add-class-level', classLevel, refresh)}
                                >
                                  Edit
                                </button>
                                <button
                                  className="btn btn-sm btn-outline-danger"
                                  onClick={() => handleDelete(classLevel)}
                                >
                                  Hapus
                                </button>
                              </div>
                            </div>
                          </div>
                        </div>
                      ))}
                      {classLevels.length === 0 && (
                        <div className="col-12 text-center text-secondary py-4">
                          Belum ada data jenjang kelas.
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
                          <th>Jenjang Kelas</th>
                          <th>Dibuat</th>
                          <th>Diperbarui</th>
                          <th className="w-1"></th>
                        </tr>
                            <ColumnFilterRow
                              columns={[
                                { key: 'name', label: 'Jenjang Kelas', type: 'text' },
                                { key: 'created_at', label: 'Dibuat', type: 'date' },
                              ]}
                              onSearch={(filters) => updateFilters(filters)} trailingEmpty={1}
                            />
                      </thead>
                      <tbody>
                        {classLevels.map((classLevel) => (
                          <tr key={classLevel.id}>
                            <td>
                              <div className="font-weight-medium">{classLevel.name}</div>
                            </td>
                              <td className="text-secondary">{formatDate(classLevel.created_at)}</td>
                            <td className="text-secondary">{formatDate(classLevel.updated_at)}</td>
                            <td>
                              <div className="btn-list flex-nowrap">
                                <button
                                  className="btn btn-sm btn-outline-primary"
                                  onClick={() => openModal('add-class-level', classLevel, refresh)}
                                >
                                  Edit
                                </button>
                                <button
                                  className="btn btn-sm btn-outline-danger"
                                  onClick={() => handleDelete(classLevel)}
                                >
                                  Hapus
                                </button>
                              </div>
                            </td>
                          </tr>
                        ))}
                        {classLevels.length === 0 && (
                          <tr>
                            <td colSpan="4" className="text-center text-secondary py-4">
                              Belum ada data jenjang kelas.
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
