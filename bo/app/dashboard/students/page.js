'use client';

import { useState, useEffect } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';
import TableFilters from '@/components/ui/TableFilters';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';

const listOf = (res) => {
  const body = res?.data && !Array.isArray(res.data) ? res.data : res;
  return body?.data || (Array.isArray(body) ? body : []);
};

export default function Students() {
  const {
    data: students,
    loading,
    pagination,
    filters,
    refresh,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getStudents);

  const [classNames, setClassNames] = useState({});
  const [unitNames, setUnitNames] = useState({});

  useEffect(() => {
    api.getClasses('?page=1&per_page=100')
      .then((res) => setClassNames(Object.fromEntries(listOf(res).map((c) => [c.id, c.name]))))
      .catch(() => {});
    api.getUnits('?page=1&per_page=100')
      .then((res) => setUnitNames(Object.fromEntries(listOf(res).map((u) => [u.id, u.name]))))
      .catch(() => {});
  }, []);

  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(
      `Hapus siswa "${item.name || item.id}"?`,
      'Data yang dihapus tidak dapat dikembalikan.'
    );
    if (!confirmed) return;
    try {
      await api.deleteStudent(item.id);
      alertSuccess('Siswa berhasil dihapus');
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menghapus siswa');
    }
  };

  if (loading && students.length === 0) {
    return (
      <AuthLayout>
        <Loader title="Loading Students...." />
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
                  <h2 className="page-title">Siswa</h2>
                </div>
              </div>
            </div>
          </div>
          <div className="page-body">
            <div className="container-xl">
              <div className="card">
                <CardHeader title="Daftar Siswa" />
                <TableFilters
                  perPage={pagination.perPage}
                  onPerPageChange={changePerPage}
                  searchValue={filters.search || ''}
                  onSearchChange={(value) => updateFilters({ search: value })}
                  searchPlaceholder="Search students..."
                />
                <div className="table-responsive">
                  <table className="table table-vcenter card-table table-striped">
                    <thead>
                      <tr>
                        <th className="w-1">No</th>
                        <th>Nama</th>
                        <th>No. Siswa</th>
                        <th>Kelas</th>
                        <th>Unit</th>
                        <th>Tanggal Masuk</th>
                        <th>Orang Tua</th>
                        <th className="w-1"></th>
                      </tr>
                      <ColumnFilterRow
                        leadingEmpty={1}
                        columns={[
                          { key: 'name', label: 'Nama', type: 'text' },
                          { key: 'student_number', label: 'No. Siswa', type: 'text' },
                          {
                            key: 'class_id', label: 'Kelas', type: 'select',
                            loadOptions: () => api.getClasses('?page=1&per_page=100').then(listOf),
                          },
                          {
                            key: 'unit_id', label: 'Unit', type: 'select',
                            loadOptions: () => api.getUnits('?page=1&per_page=100').then(listOf),
                          },
                          { key: 'enrollment_date', label: 'Tanggal Masuk', type: 'date' },
                          { key: 'parent_name', label: 'Orang Tua', type: 'text' },
                        ]}
                        onSearch={(filters) => updateFilters(filters)} trailingEmpty={2}
                      />
                    </thead>
                    <tbody>
                      {students.map((student, index) => (
                        <tr key={student.id}>
                          <td className="text-secondary">
                            {(pagination.page - 1) * pagination.perPage + index + 1}
                          </td>
                          <td>
                            <div className="font-weight-medium">{student.name}</div>
                          </td>
                          <td className="text-secondary">{student.student_number}</td>
                          <td className="text-secondary">
                            {student.class_id ? classNames[student.class_id] || student.class_id : '-'}
                          </td>
                          <td className="text-secondary">
                            {student.unit_id ? unitNames[student.unit_id] || student.unit_id : '-'}
                          </td>
                          <td className="text-secondary">
                            {student.enrollment_date ? student.enrollment_date.slice(0, 10) : '-'}
                          </td>
                          <td className="text-secondary">{student.parent_name || '-'}</td>
                          <td>
                            <div className="btn-list flex-nowrap">
                              <button
                                className="btn btn-sm btn-icon btn-ghost-danger"
                                onClick={() => handleDelete(student)}
                              >
                                Hapus
                              </button>
                            </div>
                          </td>
                        </tr>
                      ))}
                      {students.length === 0 && (
                        <tr>
                          <td colSpan="8" className="text-center text-secondary py-4">
                            Tidak ada data siswa
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
                <Pagination pagination={pagination} onPageChange={goToPage} />
              </div>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
