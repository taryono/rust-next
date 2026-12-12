'use client';

import { useState, useEffect } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError,alertConfirm,alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination'; 
import useModalStore from '@/store/modalStore';
import CardHeader from '@/components/ui/CardHeader';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';

export default function Semesters() {
  const { openModal } = useModalStore();
  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(
      `Hapus semester "${item.name || item.id}"?`,
      'Data yang dihapus tidak dapat dikembalikan.'
    );
    if (!confirmed) return;
    try {
      await api.deleteSemester(item.id);
      alertSuccess('Semester berhasil dihapus');
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menghapus semester');
    }
  };

  const {
    data: semesters,
    loading,
    error,
    pagination,
    filters,
    refresh,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getSemesters);
 
  const [searchQuery, setSearchQuery] = useState('');
  const [filterRole, setFilterRole] = useState('all');
  const [viewMode, setViewMode] = useState('grid');
  
  // Pagination states
  const [currentPage, setCurrentPage] = useState(1);
  const [perPage, setPerPage] = useState(10);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0); 

  useEffect(() => {
    fetchSemesters();
  }, [currentPage, perPage, searchQuery, filterRole]);

  const fetchSemesters = async () => {
    try {
       
      const params = new URLSearchParams({
        page: currentPage.toString(),
        per_page: perPage.toString(),
      });
      
      if (searchQuery) params.append('search', searchQuery);
      if (filterRole !== 'all') params.append('role', filterRole);
      
      const response = await api.getSemesters(`?${params.toString()}`);
      const data = response.data || response; 
      setTotal(data.total || 0);
      setTotalPages(data.total_pages || 1);
      
    } catch (err) {
      console.error('Error:', err);
      alertError('Failed to fetch semesters');
    } finally { 
    }
  };

  // Debounce search
  useEffect(() => {
    const timer = setTimeout(() => {
      setCurrentPage(1); // Reset to page 1 on search
    }, 500);
    
    return () => clearTimeout(timer);
  }, [searchQuery]);

  // Helper functions
  const getRoleBadgeColor = (role) => {
    const colors = {
      'Admin': 'bg-red',
      'Editor': 'bg-blue',
      'Viewer': 'bg-green',
      'default': 'bg-gray'
    };
    return colors[role] || colors.default;
  };

  const getAvatarColor = (index) => {
    const colors = ['bg-blue-lt', 'bg-azure-lt', 'bg-indigo-lt', 'bg-purple-lt', 
                   'bg-pink-lt', 'bg-red-lt', 'bg-orange-lt', 'bg-yellow-lt'];
    return colors[index % colors.length];
  };

  const getInitials = (name) => {
    return name?.split(' ').map(n => n[0]).join('').toUpperCase() || '??';
  };  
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
                  <h2 className="page-title">Semesters Management</h2>
                </div>
                
                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button className="btn btn-primary d-none d-sm-inline-block" onClick={()=> openModal('add-semester', null, refresh)}>
                      <svg xmlns="http://www.w3.org/2000/svg" className="icon" width="24" height="24" viewBox="0 0 24 24" strokeWidth="2" stroke="currentColor" fill="none" strokeLinecap="round" strokeLinejoin="round">
                        <path stroke="none" d="M0 0h24v24H0z" fill="none"/>
                        <path d="M12 5l0 14" />
                        <path d="M5 12l14 0" />
                      </svg>
                      Add new semester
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
                <CardHeader title={"USer List"} viewMode={viewMode} onViewModeChange={setViewMode} />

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
                          placeholder="Search semesters..."
                          value={filters.search}
                          onChange={(e) => updateFilters({ search: e.target.value })}
                        />
                      </div>
                    </div>
                  </div>

                  {viewMode === 'grid' && (
                      <div className="card-body">
                        <div className="row row-cards">
                          {semesters.map((semester, index) => (
                            <div key={semester.id} className="col-md-6 col-lg-4">
                              <div className="card card-sm">
                                <div className="card-body">
                                  <div className="d-flex align-items-center mb-3">
                                    <span className={`avatar avatar-lg rounded me-3 ${getAvatarColor(index)}`}>
                                      {getInitials(semester.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{semester.name}</div>
                                      <div className="text-secondary small">{semester.email}</div>
                                    </div>
                                  </div> 
                                </div>
                              </div>
                            </div>
                          ))}
                        </div>
                      </div>
                    )}
                      
                    {viewMode === 'table' && (
                      <div className="table-responsive">
                        <table className="table table-vcenter card-table table-striped">
                          <thead>
                            <tr>
                              <th>Nama Semester</th>
                              <th>Tahun</th>
                              <th>Tanggal Mulai</th>
                              <th>Tanggal Selesai</th>
                              <th>Status</th>
                              <th className="w-1"></th>
                            </tr>
                            <ColumnFilterRow
                              columns={[
                                { key: 'name', label: 'Nama Semester', type: 'text' },
                                { key: 'year', label: 'Tahun', type: 'text' },
                                { key: 'start_date', label: 'Tanggal Mulai', type: 'date' },
                                { key: 'end_date', label: 'Tanggal Selesai', type: 'date' },
                                { key: 'is_active', label: 'Status', type: 'select', options: [{ id: 1, name: 'Aktif' }, { id: 0, name: 'Tidak Aktif' }] },
                              ]}
                              onSearch={(filters) => updateFilters(filters)}
                            />
                          </thead>
                          <tbody>
                            {semesters.map((semester, index) => (
                              <tr key={semester.id}>
                                <td>
                                  <div className="d-flex py-1 align-items-center">
                                    <span className={`avatar avatar-sm me-2 ${getAvatarColor(index)}`}>
                                      {getInitials(semester.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{semester.name}</div>
                                    </div>
                                  </div>
                                </td>
                                <td className="text-secondary">{semester.year ?? '-'}</td>
                                <td className="text-secondary">{semester.start_date || '-'}</td>
                                <td className="text-secondary">{semester.end_date || '-'}</td>
                                <td>{semester.is_active ? <span className="badge bg-green-lt">Aktif</span> : <span className="badge bg-secondary-lt">Tidak Aktif</span>}</td>
                                <td>
                                  <div className="btn-list flex-nowrap">
                                    <button className="btn btn-sm btn-icon btn-ghost-primary" onClick={() => openModal('add-semester', semester, refresh)}>
                                      Edit
                                    </button>
                                    <button className="btn btn-sm btn-icon btn-ghost-danger" onClick={() => handleDelete(semester)}>
                                      Hapus
                                    </button>
                                  </div>
                                </td>
                              </tr>
                            ))}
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