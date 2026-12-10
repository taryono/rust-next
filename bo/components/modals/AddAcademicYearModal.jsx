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
  start_date: '',
  end_date: '',
  is_active: '1',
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

export default function AddAcademicYearModal({ data, onClose, onSuccess }) {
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
      const payload = {
        name: formData.name,
        start_date: formData.start_date,
        end_date: formData.end_date,
        is_active: Number(formData.is_active),
      };

      const response = isEdit
        ? await api.updateAcademicYear(data.id, payload)
        : await api.createAcademicYear({
            ...payload,
            foundation_id: user?.foundation_id ?? 1,
          });

      alertSuccess(isEdit ? 'Tahun ajaran berhasil diperbarui' : 'Tahun ajaran berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      const errorMessage =
        err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} tahun ajaran`;
      alertError(errorMessage);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-calendar me-2"></i>
          {isEdit ? 'Edit Tahun Ajaran' : 'Tambah Tahun Ajaran Baru'}
        </Modal.Title>
      </Modal.Header>

      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Utama" icon="bi bi-calendar3">
            <FormInput label="Nama Tahun Ajaran" error={errors.name} required>
              <input
                className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                placeholder="Contoh: 2026/2027"
                {...register('name', {
                  required: 'Nama tahun ajaran wajib diisi',
                  minLength: { value: 3, message: 'Minimal 3 karakter' },
                  maxLength: { value: 100, message: 'Maksimal 100 karakter' },
                })}
              />
            </FormInput>

            <div className="row">
              <div className="col-md-6">
                <FormInput label="Tanggal Mulai" error={errors.start_date} required>
                  <input
                    type="date"
                    className={`form-control ${errors.start_date ? 'is-invalid' : ''}`}
                    {...register('start_date', {
                      required: 'Tanggal mulai wajib diisi',
                    })}
                  />
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Tanggal Selesai" error={errors.end_date} required>
                  <input
                    type="date"
                    className={`form-control ${errors.end_date ? 'is-invalid' : ''}`}
                    {...register('end_date', {
                      required: 'Tanggal selesai wajib diisi',
                    })}
                  />
                </FormInput>
              </div>
            </div>
          </FormSection>

          <hr className="my-4" />

          <FormSection title="Status" icon="bi bi-toggles">
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Status Aktif" error={errors.is_active}>
                  <select
                    className={`form-select ${errors.is_active ? 'is-invalid' : ''}`}
                    {...register('is_active')}
                  >
                    <option value="1">Aktif</option>
                    <option value="0">Tidak Aktif</option>
                  </select>
                </FormInput>
              </div>
            </div>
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
