'use client';

import { useState, useEffect, useCallback } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';
import useAuthStore from '@/store/authStore';

// =====================================================
// CONSTANTS
// =====================================================
const TEACHER_STATUS = [
  { value: 'honorer', label: 'Honorer' },
  { value: 'contract', label: 'Kontrak' },
  { value: 'permanent', label: 'Permanen' }, 
];

const PROVINCES = [
  'Aceh', 'Sumatera Utara', 'Sumatera Barat', 'Riau', 'Kepulauan Riau',
  'Jambi', 'Sumatera Selatan', 'Kepulauan Bangka Belitung', 'Bengkulu', 'Lampung',
  'DKI Jakarta', 'Jawa Barat', 'Banten', 'Jawa Tengah', 'DI Yogyakarta',
  'Jawa Timur', 'Bali', 'Nusa Tenggara Barat', 'Nusa Tenggara Timur',
  'Kalimantan Barat', 'Kalimantan Tengah', 'Kalimantan Selatan',
  'Kalimantan Timur', 'Kalimantan Utara',
  'Sulawesi Utara', 'Sulawesi Tengah', 'Sulawesi Selatan',
  'Sulawesi Tenggara', 'Gorontalo', 'Sulawesi Barat',
  'Maluku', 'Maluku Utara', 'Papua', 'Papua Barat',
];

const FORM_DEFAULTS = {
  name: '',
  code: '',
  teacher_type: '',
  unit_id: '',
  address: '',
  description: '',
  city: '',
  province: '',
  phone: '',
  email: '',
  is_active: '1',
};

// =====================================================
// SUB-COMPONENTS
// =====================================================
const FormInput = ({ label, error, children, required = false }) => (
  <div className="mb-3">
    <label className="form-label fw-semibold">
      {label} {required && <span className="text-danger">*</span>}
    </label>
    {children}
    {error && <div className="invalid-feedback d-block">{error.message}</div>}
  </div>
);

// =====================================================
// MAIN COMPONENT
// =====================================================
export default function AddTeacherModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const [unitOptions, setUnitOptions] = useState([]);
  const isEdit = !!data;
  const user = useAuthStore((state) => state.user);

  const {
    register,
    handleSubmit,
    setValue,
    formState: { errors },
  } = useForm({
    defaultValues: FORM_DEFAULTS,
    mode: 'onBlur',
  });

  // =====================================================
  // EFFECTS
  // =====================================================

  // Fetch parent teachers for dropdown
  useEffect(() => {
    const fetchUnits = async () => {
      try {
        const response = await api.getUnitOptions?.();
        if (response?.data) setUnitOptions(response.data);
      } catch (err) {
        console.error('Failed to fetch teachers:', err);
      }
    };
    fetchUnits();
  }, []);

  // Populate form in edit mode
  useEffect(() => {
    if (data) {
      Object.keys(FORM_DEFAULTS).forEach((key) => {
        if (data[key] !== undefined) {
          setValue(key, data[key] ?? FORM_DEFAULTS[key]);
        }
      });
    }
  }, [data, setValue]);

  // =====================================================
  // SUBMIT HANDLER
  // =====================================================
  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      const payload = preparePayload(formData);

      const response = isEdit
        ? await api.updateTeacher(data.id, payload)
        : await api.createTeacher(payload);

      alertSuccess(isEdit ? 'Teacher berhasil diperbarui' : 'Teacher berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      const errorMessage =
        err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} teacher`;
      alertError(errorMessage);
    } finally {
      setLoading(false);
    }
  };

  const preparePayload = (formData) => {
    const payload = { ...formData };

    // Multi-tenant: setiap CRUD wajib mengirim foundation_id.
    // Create memakai yayasan user yang login; update memakai
    // yayasan pemilik data tersebut.
    payload.foundation_id = data?.foundation_id ?? user?.foundation_id ?? 1;

    // Convert empty strings to null for optional fields
    const optionalFields = ['code', 'teacher_type', 'unit_id', 'address', 'description', 'city', 'province', 'phone', 'email'];
    optionalFields.forEach((key) => {
      if (payload[key] === '' || payload[key] === undefined) {
        payload[key] = null;
      }
    });

    // Convert is_active to number
    payload.is_active = payload.is_active !== '' ? Number(payload.is_active) : null;

    // Convert unit_id to number or null
    payload.unit_id = payload.unit_id ? Number(payload.unit_id) : null;

    return payload;
  };

  // =====================================================
  // RENDER
  // =====================================================
  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-building me-2"></i>
          {isEdit ? 'Edit Teacher' : 'Tambah Teacher Baru'}
        </Modal.Title>
      </Modal.Header>

      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>

          {/* ── Bagian 1: Informasi Utama ── */}
          <FormSection title="Informasi Utama" icon="bi bi-building">
            <div className="row">
              <div className="col-md-8">
                <FormInput label="Nama Teacher" error={errors.name} required>
                  <input
                    className={`form-control ${errors.name ? 'is-invalid' : ''}`}
                    placeholder="Contoh: Yayasan Pendidikan Nusantara"
                    {...register('name', {
                      required: 'Nama teacher wajib diisi',
                      minLength: { value: 3, message: 'Minimal 3 karakter' },
                    })}
                  />
                </FormInput>
              </div>

              <div className="col-md-4">
                <FormInput label="Kode" error={errors.code}>
                  <input
                    className={`form-control ${errors.code ? 'is-invalid' : ''}`}
                    placeholder="Contoh: YPN-001"
                    {...register('code', {
                      maxLength: { value: 50, message: 'Maksimal 50 karakter' },
                    })}
                  />
                </FormInput>
              </div>
            </div>

            <div className="row">
              <div className="col-md-6">
                <FormInput label="Tipe Teacher" error={errors.teacher_type}>
                  <select
                    className={`form-select ${errors.teacher_type ? 'is-invalid' : ''}`}
                    {...register('teacher_type')}
                  >
                    <option value="">-- Pilih Tipe --</option>
                    {TEACHER_STATUS.map((t) => (
                      <option key={t.value} value={t.value}>
                        {t.label}
                      </option>
                    ))}
                  </select>
                </FormInput>
              </div>

              <div className="col-md-6">
                <FormInput label="Unit" error={errors.unit_id}>
                  <select
                    className={`form-select ${errors.unit_id ? 'is-invalid' : ''}`}
                    {...register('unit_id')}
                  >
                    <option value="">-- Pilih Unit --</option>
                    {unitOptions.map((f) => (
                      <option key={f.id} value={f.id}>
                        {f.name}
                      </option>
                    ))}
                  </select>
                </FormInput>
              </div>
            </div>

            <FormInput label="Keterangan" error={errors.description}>
              <textarea
                className={`form-control ${errors.description ? 'is-invalid' : ''}`}
                placeholder="Keterangan singkat tentang teacher"
                rows="3"
                {...register('description', {
                  maxLength: { value: 1000, message: 'Maksimal 1000 karakter' },
                })}
              />
            </FormInput>
          </FormSection>

          <hr className="my-4" />

          {/* ── Bagian 2: Kontak ── */}
          <FormSection title="Informasi Kontak" icon="bi bi-telephone">
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Email" error={errors.email}>
                  <input
                    type="email"
                    className={`form-control ${errors.email ? 'is-invalid' : ''}`}
                    placeholder="email@teacher.org"
                    {...register('email', {
                      pattern: {
                        value: /^[^\s@]+@[^\s@]+\.[^\s@]+$/,
                        message: 'Format email tidak valid',
                      },
                    })}
                  />
                </FormInput>
              </div>

              <div className="col-md-6">
                <FormInput label="Nomor Telepon" error={errors.phone}>
                  <input
                    className={`form-control ${errors.phone ? 'is-invalid' : ''}`}
                    placeholder="02xxxxxxxxxx"
                    {...register('phone', {
                      pattern: {
                        value: /^[0-9]{8,15}$/,
                        message: 'Nomor telepon tidak valid (8-15 digit)',
                      },
                    })}
                  />
                </FormInput>
              </div>
            </div>
          </FormSection>

          <hr className="my-4" />

          {/* ── Bagian 3: Alamat ── */}
          <FormSection title="Informasi Alamat" icon="bi bi-geo-alt">
            <FormInput label="Alamat Lengkap" error={errors.address}>
              <textarea
                rows="2"
                className={`form-control ${errors.address ? 'is-invalid' : ''}`}
                placeholder="Jalan, Nomor, RT/RW, Kelurahan/Desa"
                {...register('address')}
              />
            </FormInput>

            <div className="row">
              <div className="col-md-6">
                <FormInput label="Kota/Kabupaten" error={errors.city}>
                  <input
                    className={`form-control ${errors.city ? 'is-invalid' : ''}`}
                    placeholder="Contoh: Bandung"
                    {...register('city')}
                  />
                </FormInput>
              </div>

              <div className="col-md-6">
                <FormInput label="Provinsi" error={errors.province}>
                  <select
                    className={`form-select ${errors.province ? 'is-invalid' : ''}`}
                    {...register('province')}
                  >
                    <option value="">-- Pilih Provinsi --</option>
                    {PROVINCES.map((prov) => (
                      <option key={prov} value={prov}>
                        {prov}
                      </option>
                    ))}
                  </select>
                </FormInput>
              </div>
            </div>
          </FormSection>

          <hr className="my-4" />

          {/* ── Bagian 4: Status ── */}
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
          <button
            type="button"
            className="btn btn-secondary"
            onClick={onClose}
            disabled={loading}
          >
            Batal
          </button>

          <button
            type="submit"
            className="btn btn-primary"
            disabled={loading}
          >
            {loading ? (
              <>
                <span
                  className="spinner-border spinner-border-sm me-2"
                  role="status"
                  aria-hidden="true"
                />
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