'use client';

import { useState, useEffect } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';
import useAuthStore from '@/store/authStore';

const FORM_DEFAULTS = {
  name: '',
  code: '',
};

const FormInput = ({ label, error, children, required = false, hint }) => (
  <div className="mb-3">
    <label className="form-label fw-semibold">
      {label} {required && <span className="text-danger">*</span>}
    </label>
    {children}
    {hint && <div className="form-text">{hint}</div>}
    {error && <div className="invalid-feedback d-block">{error.message}</div>}
  </div>
);

export default function AddPermissionModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const isEdit = !!data;
  const user = useAuthStore((state) => state.user);

  const {
    register,
    handleSubmit,
    setValue,
    watch,
    formState: { errors },
  } = useForm({ defaultValues: FORM_DEFAULTS, mode: 'onBlur' });

  useEffect(() => {
    if (data) {
      setValue('name', data.name || '');
      setValue('code', data.code || '');
    }
  }, [data, setValue]);

  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      // Multi-tenant: setiap CRUD wajib mengirim foundation_id.
      // Create memakai yayasan user yang login; update memakai
      // yayasan pemilik permission tersebut.
      const foundationId = data?.foundation_id ?? user?.foundation_id ?? 1;
      const response = isEdit
        ? await api.updatePermission(data.id, {
            foundation_id: foundationId,
            name: formData.name,
          })
        : await api.createPermission({
            foundation_id: foundationId,
            code: formData.code,
            name: formData.name,
          });

      alertSuccess(
        isEdit ? 'Permission berhasil diperbarui' : 'Permission berhasil ditambahkan'
      );
      onSuccess?.(response);
      onClose();
    } catch (err) {
      const errorMessage =
        err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} permission`;
      alertError(errorMessage);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-key me-2"></i>
          {isEdit ? 'Edit Permission' : 'Tambah Permission Baru'}
        </Modal.Title>
      </Modal.Header>

      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Permission" icon="bi bi-key">
            <FormInput label="Nama Permission" error={errors.name} required>
              <input
                className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Contoh: Lihat Siswa"
                {...register('name', {
                  required: 'Nama permission wajib diisi',
                  minLength: { value: 3, message: 'Minimal 3 karakter' },
                  maxLength: { value: 100, message: 'Maksimal 100 karakter' },
                  onChange: (e) => {
                    if (!isEdit && !watch('code')) {
                      setValue(
                        'code',
                        e.target.value
                          .toLowerCase()
                          .trim()
                          .replace(/[^a-z0-9]+/g, '_')
                          .replace(/^_+|_+$/g, '')
                      );
                    }
                  },
                })}
              />
            </FormInput>
            <FormInput
              label="Kode Permission"
              error={errors.code}
              required
              hint={
                isEdit
                  ? 'Kode tidak dapat diubah setelah dibuat.'
                  : 'Format modul.aksi, contoh: students.view'
              }
            >
              <input
                className={`form-control ${errors.code ? 'is-invalid' : ''}`}
                placeholder="students.view"
                disabled={isEdit}
                {...register('code', {
                  required: 'Kode permission wajib diisi',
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
            {loading ? (
              <>
                <span className="spinner-border spinner-border-sm me-2" role="status" aria-hidden="true" />
                {isEdit ? 'Mengupdate...' : 'Menyimpan...'}
              </>
            ) : isEdit ? (
              'Update'
            ) : (
              'Simpan'
            )}
          </button>
        </Modal.Footer>
      </form>
    </>
  );
}
