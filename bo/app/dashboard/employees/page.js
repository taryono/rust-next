'use client';

import { useState, useEffect } from 'react';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError,alertConfirm,alertSuccess } from '@/lib/alert';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination'; 
import useModalStore from '@/store/modalStore';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';

export default function Employees() {
  const { openModal } = useModalStore();
  const handleDelete = async (item) => {
    const confirmed = await alertConfirm(
      `Hapus karyawan "${item.name || item.id}"?`,
      'Data yang dihapus tidak dapat dikembalikan.'
    );
    if (!confirmed) return;
    try {
      await api.deleteEmployee(item.id);
      alertSuccess('Karyawan berhasil dihapus');
      refresh?.();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menghapus karyawan');
    }
  };

  const {
    data: employees,
    loading,
    error,
    pagination,
    filters,
    refresh,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getEmployees);
 
  const [searchQuery, setSearchQuery] = useState('');
  const [filterRole, setFilterRole] = useState('all');
  const [viewMode, setViewMode] = useState('grid');
  
  // Pagination states
  const [currentPage, setCurrentPage] = useState(1);
  const [perPage, setPerPage] = useState(10);
  const [totalPages, setTotalPages] = useState(1);
  const [total, setTotal] = useState(0); 

  useEffect(() => {
    fetchEmployees();
  }, [currentPage, perPage, searchQuery, filterRole]);

  const fetchEmployees = async () => {
    try {
       
      const params = new URLSearchParams({
        page: currentPage.toString(),
        per_page: perPage.toString(),
      });
      
      if (searchQuery) params.append('search', searchQuery);
      if (filterRole !== 'all') params.append('role', filterRole);
      
      const response = await api.getEmployees(`?${params.toString()}`);
      const data = response.data || response; 
      setTotal(data.total || 0);
      setTotalPages(data.total_pages || 1);
      
    } catch (err) {
      console.error('Error:', err);
      alertError('Failed to fetch employees');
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

  if (loading && employees.length === 0) {
    return (
      <AuthLayout>
        <Loader title={"Loading Employees...."} /> 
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
                  <h2 className="page-title">Employees Management</h2>
                </div>
                
                <div className="col-auto ms-auto d-print-none">
                  <div className="btn-list">
                    <button className="btn btn-primary d-none d-sm-inline-block" onClick={()=> openModal('add-employee', null, refresh)}>
                      <svg xmlns="http://www.w3.org/2000/svg" className="icon" width="24" height="24" viewBox="0 0 24 24" strokeWidth="2" stroke="currentColor" fill="none" strokeLinecap="round" strokeLinejoin="round">
                        <path stroke="none" d="M0 0h24v24H0z" fill="none"/>
                        <path d="M12 5l0 14" />
                        <path d="M5 12l14 0" />
                      </svg>
                      Add new employee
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
                          placeholder="Search employees..."
                          value={filters.search}
                          onChange={(e) => updateFilters({ search: e.target.value })}
                        />
                      </div>
                    </div>
                  </div>

                  {viewMode === 'grid' && (
                      <div className="card-body">
                        <div className="row row-cards">
                          {employees.map((employee, index) => (
                            <div key={employee.id} className="col-md-6 col-lg-4">
                              <div className="card card-sm">
                                <div className="card-body">
                                  <div className="d-flex align-items-center mb-3">
                                    <span className={`avatar avatar-lg rounded me-3 ${getAvatarColor(index)}`}>
                                      {getInitials(employee.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{employee.name}</div>
                                      <div className="text-secondary small">{employee.email}</div>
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
                              <th>Nama Karyawan</th>
                              <th>No. Karyawan</th>
                              <th>Jabatan</th>
                              <th>Departemen</th>
                              <th>Tgl Masuk</th>
                              <th className="w-1"></th>
                            </tr>
                            <ColumnFilterRow
                              columns={[
                                { key: 'name', label: 'Nama Karyawan', type: 'text' },
                                { key: 'employee_number', label: 'No. Karyawan', type: 'text' },
                                { key: 'position_id', label: 'Jabatan', type: 'select', loadOptions: () => api.getPositions('?page=1&per_page=100').then((r) => (r?.data?.data || r?.data || [])) },
                                { key: 'department_id', label: 'Departemen', type: 'select', loadOptions: () => api.getDepartments('?page=1&per_page=100').then((r) => (r?.data?.data || r?.data || [])) },
                                { key: 'hire_date', label: 'Tgl Masuk', type: 'date' },
                              ]}
                              onSearch={(filters) => updateFilters(filters)}
                            />
                          </thead>
                          <tbody>
                            {employees.map((employee, index) => (
                              <tr key={employee.id}>
                                <td>
                                  <div className="d-flex py-1 align-items-center">
                                    <span className={`avatar avatar-sm me-2 ${getAvatarColor(index)}`}>
                                      {getInitials(employee.name)}
                                    </span>
                                    <div className="flex-fill">
                                      <div className="font-weight-medium">{employee.name}</div>
                                    </div>
                                  </div>
                                </td>
                                <td className="text-secondary">{employee.employee_number || '-'}</td>
                                <td className="text-secondary">{employee.position_id ?? '-'}</td>
                                <td className="text-secondary">{employee.department_id ?? '-'}</td>
                                <td className="text-secondary">{employee.hire_date || '-'}</td>
                                <td>
                                  <div className="btn-list flex-nowrap">
                                    <button className="btn btn-sm btn-icon btn-ghost-primary" onClick={() => openModal('add-employee', employee, refresh)}>
                                      Edit
                                    </button>
                                    <button className="btn btn-sm btn-icon btn-ghost-danger" onClick={() => handleDelete(employee)}>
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