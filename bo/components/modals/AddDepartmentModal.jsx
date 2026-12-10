'use client';

import { useState, useEffect } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';

const FormInput = ({ label, error, children, required = false }) => (
  <div className="mb-3">
    <label className="form-label fw-semibold">
      Departemen {required && <span className="text-danger">*</span>}
    </label>
    {children}
    {error && <div className="invalid-feedback d-block">{error.message}</div>}
  </div>
);

export default function AddDepartmentModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const isEdit = !!data;
  const { register, handleSubmit, setValue, formState: { errors } } =
    useForm({ defaultValues: { name: '' }, mode: 'onBlur' });

  useEffect(() => {
    if (data?.name) setValue('name', data.name);
  }, [data, setValue]);

  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      // foundation_id diambil backend dari JWT.
      const payload = { name: formData.name };
      const response = isEdit
        ? await api.updateDepartment(data.id, payload)
        : await api.createDepartment(payload);
      alertSuccess(isEdit ? 'Departemen berhasil diperbarui' : 'Departemen berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} departemen`);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-building me-2"></i>
          {isEdit ? 'Edit Departemen' : 'Tambah Departemen Baru'}
        </Modal.Title>
      </Modal.Header>
      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Utama" icon="bi bi-info-circle">
            <FormInput label="Nama Departemen" error={errors.name} required>
              <input
                className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Contoh: Keuangan, Akademik"
                {...register('name', {
                  required: 'Nama departemen wajib diisi',
                  minLength: { value: 3, message: 'Minimal 3 karakter' },
                  maxLength: { value: 100, message: 'Maksimal 100 karakter' },
                })}
              />
            </FormInput>
          </FormSection>
        </Modal.Body>
        <Modal.Footer>
          <button type="button" className="btn btn-secondary" onClick={onClose} disabled={loading}>
            Batal
          </button>
          <button type="submit" className="btn btn-primary" disabled={loading}>
            {loading ? (isEdit ? 'Mengupdate...' : 'Menyimpan...') : (isEdit ? 'Update' : 'Simpan')}
          </button>
        </Modal.Footer>
      </form>
    </>
  );
}
