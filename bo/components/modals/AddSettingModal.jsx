'use client';

import { useState, useEffect } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';

const FORM_DEFAULTS = {
  name: '',
  academic_year_id: '',
  unit_id: '',
  start_date: '',
  end_date: '',
  is_active: false,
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

export default function AddSettingModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const [academicYears, setAcademicYears] = useState([]);
  const [units, setUnits] = useState([]);
  const isEdit = !!data;
  const { register, handleSubmit, setValue, formState: { errors } } =
    useForm({ defaultValues: FORM_DEFAULTS, mode: 'onBlur' });

  useEffect(() => {
    api.getAcademicYears('?page=1&per_page=100')
      .then((res) => setAcademicYears(listOf(res))).catch(() => setAcademicYears([]));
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
        academic_year_id: Number(formData.academic_year_id),
        unit_id: Number(formData.unit_id),
        start_date: formData.start_date,
        end_date: formData.end_date,
        is_active: !!formData.is_active,
      };
      const response = isEdit
        ? await api.updateSetting(data.id, payload)
        : await api.createSetting(payload);
      alertSuccess(isEdit ? 'Pengaturan berhasil diperbarui' : 'Pengaturan berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} pengaturan`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-settings me-2"></i>
          {isEdit ? 'Edit Pengaturan' : 'Tambah Pengaturan Baru'}
        </Modal.Title>
      </Modal.Header>
      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Pengaturan" icon="bi bi-gear">
            <FormInput label="Nama Pengaturan" error={errors.name} required>
              <input className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Contoh: Pengaturan Tahun Ajaran 2026/2027"
                {...register('name', { required: 'Nama pengaturan wajib diisi', minLength: { value: 3, message: 'Minimal 3 karakter' } })} />
            </FormInput>
            <FormInput label="Tahun Ajaran" error={errors.academic_year_id} required>
              <select className={`form-select ${errors.academic_year_id ? 'is-invalid' : ''}`}
                {...register('academic_year_id', { required: 'Tahun ajaran wajib dipilih' })}>
                <option value="">Pilih tahun ajaran</option>
                {academicYears.map((ay) => (
                  <option key={ay.id} value={ay.id}>{ay.name}</option>
                ))}
              </select>
            </FormInput>
            <FormInput label="Unit" error={errors.unit_id} required>
              <select className={`form-select ${errors.unit_id ? 'is-invalid' : ''}`}
                {...register('unit_id', { required: 'Unit wajib dipilih' })}>
                <option value="">Pilih unit</option>
                {units.map((u) => (
                  <option key={u.id} value={u.id}>{u.name}</option>
                ))}
              </select>
            </FormInput>
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Tanggal Mulai" error={errors.start_date} required>
                  <input type="date" className="form-control"
                    {...register('start_date', { required: 'Wajib diisi' })} />
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Tanggal Selesai" error={errors.end_date} required>
                  <input type="date" className="form-control"
                    {...register('end_date', { required: 'Wajib diisi' })} />
                </FormInput>
              </div>
            </div>
            <div className="form-check form-switch">
              <input type="checkbox" className="form-check-input" id="setting-active"
                {...register('is_active')} />
              <label className="form-check-label" htmlFor="setting-active">Aktif</label>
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
