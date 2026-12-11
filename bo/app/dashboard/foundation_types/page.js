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
import Loader from '@/components/ui/Loader';

export default function Foundations() {
  const { openModal } = useModalStore();
  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(
      `Hapus tipe yayasan "${item.name || item.id}"?`,
      'Data yang dihapus tidak dapat dikembalikan.'
    );
    if (!confirmed) return;
    try {
      await api.deleteFoundationType(item.id);
      alertSuccess('Tipe yayasan berhasil dihapus');
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menghapus tipe yayasan');
    }
  };

  const {
    data: foundation_types,
    loading,
    error,
    pagination,
    filters,
    refresh,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getFoundationTypes);
 
  const [searchQuery, setSearchQuery] = useState('');
  const [filterRole, setFilterRole] = useState('all');
  const [viewMode, setViewMode] = useState('grid');
  
  // Pagination states
  const [currentPage, setCurrentPage] = useState(1);
  const [perPage, setPerPage] = useState(10);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0); 

  useEffect(() => {
    fetchFoundations();
  }, [currentPage, perPage, searchQuery, filterRole]);

  const fetchFoundations = async () => {
    try {
       
      const params = new URLSearchParams({
        page: currentPage.toString(),
        per_page: perPage.toString(),
      });
      
      if (searchQuery) params.append('search', searchQuery);
      if (filterRole !== 'all') params.append('role', filterRole);
      
      const response = await api.getFoundationTypes(`?${params.toString()}`);
      const data = response.data || response; 
      setTotal(data.total || 0);
      setTotalPages(data.total_pages || 1);
      
    } catch (err) {
      console.error('Error:', err);
      alertError('Failed to fetch foundation_types');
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

  if (loading && foundation_types.length === 0) {
    return (
      <AuthLayout>
        <Loader title={"Loading Foundation types...."} /> 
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
                  <h2 className="page-title">Foundation Types Management</h2>
                </div>
                
                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button className="btn btn-primary d-none d-sm-inline-block" onClick={()=> openModal('add-foundation-type',null)}>
                      <svg xmlns="http://www.w3.org/2000/svg" className="icon" width="24" height="24" viewBox="0 0 24 24" strokeWidth="2" stroke="currentColor" fill="none" strokeLinecap="round" strokeLinejoin="round">
                        <path stroke="none" d="M0 0h24v24H0z" fill="none"/>
                        <path d="M12 5l0 14" />
                        <path d="M5 12l14 0" />
                      </svg>
                      Add new foundation type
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
                <CardHeader title={"Foundation Type List"} viewMode={viewMode} onViewModeChange={setViewMode} />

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
                          placeholder="Search foundation_types..."
                          value={filters.search}
                          onChange={(e) => updateFilters({ search: e.target.value })}
                        />
                      </div>
                    </div>
                  </div>

                  {viewMode === 'grid' && (
                      <div className="card-body">
                        <div className="row row-cards">
                          {foundation_types.map((foundation_type, index) => (
                            <div key={foundation_type.id} className="col-md-6 col-lg-4">
                              <div className="card card-sm">
                                <div className="card-body">
                                  <div className="d-flex align-items-center mb-3">
                                    <span className={`avatar avatar-lg rounded me-3 ${getAvatarColor(index)}`}>
                                      {getInitials(foundation_type.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{foundation_type.name}</div> 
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
                              <th>Name</th> 
                              <th className="w-1"></th>
                            </tr>
                            <ColumnFilterRow
                              columns={[
                                { key: 'name', label: 'Nama Tipe Yayasan', type: 'text' },
                              ]}
                              onSearch={(filters) => updateFilters(filters)}
                            />
                          </thead>
                          <tbody>
                            {foundation_types.map((foundation, index) => (
                              <tr key={foundation_type.id}>
                                <td>
                                  <div className="d-flex py-1 align-items-center">
                                    <span className={`avatar avatar-sm me-2 ${getAvatarColor(index)}`}>
                                      {getInitials(foundation_type.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{foundation_type.name}</div>
                                    </div>
                                  </div>
                                </td>
                                 
                                <td>
                                  <div className="btn-list flex-nowrap">
                                    <button className="btn btn-sm btn-icon btn-ghost-primary" onClick={() => openModal('add-foundation-type', foundation, refresh)}>
                                      Edit
                                    </button>
                                    <button className="btn btn-sm btn-icon btn-ghost-danger" onClick={() => handleDelete(foundation)}>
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