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

export default function AddClassLevelModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const isEdit = !!data;
  const user = useAuthStore((state) => state.user);

  const {
    register,
    handleSubmit,
    setValue,
    formState: { errors },
  } = useForm({ defaultValues: FORM_DEFAULTS, mode: 'onBlur' });

  // Populate form saat edit
  useEffect(() => {
    if (data) {
      Object.keys(FORM_DEFAULTS).forEach((key) => {
        if (data[key] !== undefined) {
          setValue(key, data[key] ?? FORM_DEFAULTS[key]);
        }
      });
    }
  }, [data, setValue]);

  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      // Create maupun update sama-sama mewajibkan foundation_id di backend.
      const payload = {
        name: formData.name,
        foundation_id: user?.foundation_id ?? data?.foundation_id ?? 1,
      };

      const response = isEdit
        ? await api.updateClassLevel(data.id, payload)
        : await api.createClassLevel(payload);

      alertSuccess(isEdit ? 'Jenjang kelas berhasil diperbarui' : 'Jenjang kelas berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      const errorMessage =
        err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} jenjang kelas`;
      alertError(errorMessage);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-stack-2 me-2"></i>
          {isEdit ? 'Edit Jenjang Kelas' : 'Tambah Jenjang Kelas Baru'}
        </Modal.Title>
      </Modal.Header>

      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Utama" icon="bi bi-stack">
            <FormInput label="Nama Jenjang Kelas" error={errors.name} required>
              <input
                className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Contoh: SD, SMP, SMA"
                {...register('name', {
                  required: 'Nama jenjang kelas wajib diisi',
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
            ) : (
              isEdit ? 'Update' : 'Simpan'
            )}
          </button>
        </Modal.Footer>
      </form>
    </>
  );
}
