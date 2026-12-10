'use client';

import { useState, useEffect } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';

const FORM_DEFAULTS = {
  name: '',
  user_id: '',
  employee_number: '',
  nik: '',
  position_id: '',
  department_id: '',
  unit_id: '',
  employment_type: 'permanent',
  hire_date: '',
};

const FormInput = ({ label, error, children, required = false }) => (
  <div className="mb-3">
    <label className="form-label fw-semibold">
      {label} {required && <span className="text-danger">*</span>}
    </label>
    {children}
    {error && <div className="invalid-feedback d-block">{error.message}</div>}
  </div>
);

const listOf = (res) => {
  const body = res?.data && !Array.isArray(res.data) ? res.data : res;
  return body?.data || (Array.isArray(body) ? body : []);
};

export default function AddEmployeeModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const [users, setUsers] = useState([]);
  const [positions, setPositions] = useState([]);
  const [departments, setDepartments] = useState([]);
  const [units, setUnits] = useState([]);
  const isEdit = !!data;
  const { register, handleSubmit, setValue, formState: { errors } } =
    useForm({ defaultValues: FORM_DEFAULTS, mode: 'onBlur' });

  useEffect(() => {
    api.getUsers('?page=1&per_page=100')
      .then((res) => setUsers(listOf(res))).catch(() => setUsers([]));
    api.getPositions('?page=1&per_page=100')
      .then((res) => setPositions(listOf(res))).catch(() => setPositions([]));
    api.getDepartments('?page=1&per_page=100')
      .then((res) => setDepartments(listOf(res))).catch(() => setDepartments([]));
    api.getUnits('?page=1&per_page=100')
      .then((res) => setUnits(listOf(res))).catch(() => setUnits([]));
  }, []);

  useEffect(() => {
    if (data) {
      Object.keys(FORM_DEFAULTS).forEach((key) => {
        if (data[key] !== undefined && data[key] !== null) {
          setValue(key, typeof data[key] === 'string' ? data[key].slice(0, 10) : data[key]);
        }
      });
    }
  }, [data, setValue]);

  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      const payload = {
        name: formData.name,
        employee_number: formData.employee_number,
        nik: formData.nik || null,
        position_id: Number(formData.position_id),
        department_id: formData.department_id ? Number(formData.department_id) : null,
        unit_id: formData.unit_id ? Number(formData.unit_id) : null,
        employment_type: formData.employment_type || null,
        hire_date: formData.hire_date || null,
      };
      if (!isEdit) payload.user_id = Number(formData.user_id);
      const response = isEdit
        ? await api.updateEmployee(data.id, payload)
        : await api.createEmployee(payload);
      alertSuccess(isEdit ? 'Karyawan berhasil diperbarui' : 'Karyawan berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} karyawan`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-id-badge me-2"></i>
          {isEdit ? 'Edit Karyawan' : 'Tambah Karyawan Baru'}
        </Modal.Title>
      </Modal.Header>
      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Karyawan" icon="bi bi-person-badge">
            <FormInput label="Nama Karyawan" error={errors.name} required>
              <input className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Nama lengkap karyawan"
                {...register('name', { required: 'Nama wajib diisi', minLength: { value: 3, message: 'Minimal 3 karakter' } })} />
            </FormInput>
            {!isEdit && (
              <FormInput label="Akun User" error={errors.user_id} required>
                <select className={`form-select ${errors.user_id ? 'is-invalid' : ''}`}
                  {...register('user_id', { required: 'User wajib dipilih' })}>
                  <option value="">Pilih user</option>
                  {users.map((u) => (
                    <option key={u.id} value={u.id}>{u.name} ({u.email})</option>
                  ))}
                </select>
              </FormInput>
            )}
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Nomor Karyawan" error={errors.employee_number} required>
                  <input className={`form-control ${errors.employee_number ? 'is-invalid' : ''}`}
                    placeholder="Contoh: EMP-001"
                    {...register('employee_number', { required: 'Nomor karyawan wajib diisi' })} />
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="NIK">
                  <input className="form-control" placeholder="Nomor induk kependudukan"
                    {...register('nik')} />
                </FormInput>
              </div>
            </div>
            <FormInput label="Jabatan" error={errors.position_id} required>
              <select className={`form-select ${errors.position_id ? 'is-invalid' : ''}`}
                {...register('position_id', { required: 'Jabatan wajib dipilih' })}>
                <option value="">Pilih jabatan</option>
                {positions.map((p) => (
                  <option key={p.id} value={p.id}>{p.name}</option>
                ))}
              </select>
            </FormInput>
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Departemen">
                  <select className="form-select" {...register('department_id')}>
                    <option value="">Pilih departemen</option>
                    {departments.map((d) => (
                      <option key={d.id} value={d.id}>{d.name}</option>
                    ))}
                  </select>
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Unit">
                  <select className="form-select" {...register('unit_id')}>
                    <option value="">Pilih unit</option>
                    {units.map((u) => (
                      <option key={u.id} value={u.id}>{u.name}</option>
                    ))}
                  </select>
                </FormInput>
              </div>
            </div>
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Jenis Kepegawaian">
                  <select className="form-select" {...register('employment_type')}>
                    <option value="permanent">Tetap</option>
                    <option value="contract">Kontrak</option>
                    <option value="daily">Harian</option>
                    <option value="freelance">Freelance</option>
                  </select>
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Tanggal Masuk">
                  <input type="date" className="form-control" {...register('hire_date')} />
                </FormInput>
              </div>
            </div>
          </FormSection>
        </Modal.Body>
        <Modal.Footer>
          <button type="button" className="btn btn-secondary" onClick={onClose} disabled={loading}>Batal</button>
          <button type="submit" className="btn btn-primary" disabled={loading}>
            {loading ? (isEdit ? 'Mengupdate...' : 'Menyimpan...') : (isEdit ? 'Update' : 'Simpan')}
          </button>
        </Modal.Footer>
      </form>
    </>
  );
}
