'use client';

import { useState, useEffect } from 'react';
import { Modal } from 'react-bootstrap';
import { useForm } from 'react-hook-form';
import { api } from '@/lib/api';
import { alertSuccess, alertError } from '@/lib/alert';
import FormSection from '@/components/ui/FormSection';

const FORM_DEFAULTS = {
  label: '',
  key: '',
  href: '',
  icon: 'ti ti-package',
  parent_id: '',
  sort_order: 0,
  menu_context: 'bo',
  is_active: true,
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

// Respons list backend ada yang envelope {success,data:{data,pagination}}
// dan ada yang PaginatedResponse polos {data,pagination}.
const extractList = (response) => {
  const body = response?.data && !Array.isArray(response.data) ? response.data : response;
  return Array.isArray(body?.data) ? body.data : [];
};

const slugify = (text) =>
  text.toLowerCase().trim().replace(/[^a-z0-9]+/g, '_').replace(/^_+|_+$/g, '');

export default function AddMenuModal({ data, onClose, onSuccess }) {
  const [loading, setLoading] = useState(false);
  const [parentOptions, setParentOptions] = useState([]);
  const [roles, setRoles] = useState([]);
  const [permissions, setPermissions] = useState([]);
  const [selectedRoles, setSelectedRoles] = useState([]);
  const [selectedPermissions, setSelectedPermissions] = useState([]);
  const isEdit = !!data;

  const {
    register,
    handleSubmit,
    setValue,
    watch,
    formState: { errors },
  } = useForm({ defaultValues: FORM_DEFAULTS, mode: 'onBlur' });

  // Opsi induk, role, dan permission untuk pembatasan tampil.
  useEffect(() => {
    (async () => {
      try {
        const [menusRes, rolesRes, permsRes] = await Promise.all([
          api.getMenus('?page=1&per_page=100'),
          api.getRoles('?page=1&per_page=100'),
          api.getPermissions('?page=1&per_page=100'),
        ]);
        setParentOptions(extractList(menusRes).filter((m) => m.id !== data?.id));
        setRoles(extractList(rolesRes));
        setPermissions(extractList(permsRes));
      } catch (err) {
        console.warn('Gagal memuat opsi menu/role/permission:', err);
      }
    })();
  }, [data?.id]);

  // Populate form saat edit (data = detail menu + role_ids/permission_ids).
  useEffect(() => {
    if (data) {
      Object.keys(FORM_DEFAULTS).forEach((key) => {
        if (data[key] !== undefined && data[key] !== null) {
          setValue(key, data[key]);
        }
      });
      setValue('parent_id', data.parent_id ?? '');
      setValue('href', data.href ?? '');
      setValue('icon', data.icon ?? '');
      setSelectedRoles(data.role_ids || []);
      setSelectedPermissions(data.permission_ids || []);
    }
  }, [data, setValue]);

  const toggleId = (list, setList, id) =>
    setList(list.includes(id) ? list.filter((x) => x !== id) : [...list, id]);

  const onSubmit = async (formData) => {
    setLoading(true);
    try {
      const payload = {
        label: formData.label,
        key: formData.key || slugify(formData.label),
        href: formData.href || '',
        icon: formData.icon || '',
        parent_id: formData.parent_id === '' ? null : Number(formData.parent_id),
        sort_order: Number(formData.sort_order) || 0,
        menu_context: formData.menu_context,
        is_active: !!formData.is_active,
        role_ids: selectedRoles,
        permission_ids: selectedPermissions,
      };

      const response = isEdit
        ? await api.updateMenu(data.id, payload)
        : await api.createMenu(payload);

      alertSuccess(isEdit ? 'Menu berhasil diperbarui' : 'Menu berhasil ditambahkan');
      onSuccess?.(response);
      onClose();
    } catch (err) {
      const errorMessage =
        err.response?.data?.message ||
        `Gagal ${isEdit ? 'mengupdate' : 'menambahkan'} menu`;
      alertError(errorMessage);
    } finally {
      setLoading(false);
    }
  };

  return (
    <>
      <Modal.Header closeButton>
        <Modal.Title>
          <i className="ti ti-menu-2 me-2"></i>
          {isEdit ? 'Edit Menu' : 'Tambah Menu Baru'}
        </Modal.Title>
      </Modal.Header>

      <form onSubmit={handleSubmit(onSubmit)}>
        <Modal.Body style={{ maxHeight: '70vh', overflowY: 'auto' }}>
          <FormSection title="Informasi Menu" icon="bi bi-menu-button-wide">
            <FormInput label="Label" error={errors.label} required>
              <input
                className={`form-control ${errors.label ? 'is-invalid' : ''}`}
                placeholder="Contoh: Data Siswa"
                {...register('label', {
                  required: 'Label wajib diisi',
                  onChange: (e) => {
                    if (!isEdit && !watch('key')) setValue('key', slugify(e.target.value));
                  },
                })}
              />
            </FormInput>
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Key" error={errors.key} required hint="Unik, huruf kecil dan underscore.">
                  <input
                    className={`form-control ${errors.key ? 'is-invalid' : ''}`}
                    placeholder="data_siswa"
                    {...register('key', { required: 'Key wajib diisi' })}
                  />
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Href" hint="Kosongkan untuk menu grup (punya submenu).">
                  <input
                    className="form-control"
                    placeholder="/dashboard/students"
                    {...register('href')}
                  />
                </FormInput>
              </div>
            </div>
            <div className="row">
              <div className="col-md-6">
                <FormInput label="Icon" hint="Class Tabler, contoh: ti ti-users">
                  <input className="form-control" placeholder="ti ti-package" {...register('icon')} />
                </FormInput>
              </div>
              <div className="col-md-6">
                <FormInput label="Menu Induk">
                  <select className="form-select" {...register('parent_id')}>
                    <option value="">— Menu utama (root) —</option>
                    {parentOptions.map((m) => (
                      <option key={m.id} value={m.id}>
                        {m.label}
                      </option>
                    ))}
                  </select>
                </FormInput>
              </div>
            </div>
            <div className="row">
              <div className="col-md-4">
                <FormInput label="Urutan">
                  <input type="number" className="form-control" {...register('sort_order')} />
                </FormInput>
              </div>
              <div className="col-md-4">
                <FormInput label="Portal Tujuan">
                  <select className="form-select" {...register('menu_context')}>
                    <option value="global">Semua portal (global)</option>
                    <option value="bo">Back Office (bo)</option>
                    <option value="portal">Portal Siswa/Ortu</option>
                    <option value="onboarding">Onboarding/PMB</option>
                  </select>
                </FormInput>
              </div>
              <div className="col-md-4 d-flex align-items-end pb-3">
                <div className="form-check form-switch">
                  <input
                    className="form-check-input"
                    type="checkbox"
                    id="menu-is-active"
                    {...register('is_active')}
                  />
                  <label className="form-check-label fw-semibold" htmlFor="menu-is-active">
                    Aktif (tampil)
                  </label>
                </div>
              </div>
            </div>
          </FormSection>

          <FormSection title="Siapa yang Boleh Melihat Menu Ini" icon="bi bi-shield-lock">
            <p className="text-muted small">
              Kosongkan keduanya agar menu tampil untuk semua user login. Bila role
              dipilih, hanya role itu yang melihatnya. Bila permission dipilih, user
              harus punya salah satu permission tersebut.
            </p>
            <div className="row">
              <div className="col-md-6">
                <label className="form-label fw-semibold">Role</label>
                <div className="border rounded p-2" style={{ maxHeight: 180, overflowY: 'auto' }}>
                  {roles.length === 0 && <div className="text-muted small">Tidak ada role</div>}
                  {roles.map((role) => (
                    <div className="form-check" key={role.id}>
                      <input
                        className="form-check-input"
                        type="checkbox"
                        id={`menu-role-${role.id}`}
                        checked={selectedRoles.includes(role.id)}
                        onChange={() => toggleId(selectedRoles, setSelectedRoles, role.id)}
                      />
                      <label className="form-check-label" htmlFor={`menu-role-${role.id}`}>
                        {role.name}
                      </label>
                    </div>
                  ))}
                </div>
              </div>
              <div className="col-md-6">
                <label className="form-label fw-semibold">Permission</label>
                <div className="border rounded p-2" style={{ maxHeight: 180, overflowY: 'auto' }}>
                  {permissions.length === 0 && (
                    <div className="text-muted small">Tidak ada permission</div>
                  )}
                  {permissions.map((perm) => (
                    <div className="form-check" key={perm.id}>
                      <input
                        className="form-check-input"
                        type="checkbox"
                        id={`menu-perm-${perm.id}`}
                        checked={selectedPermissions.includes(perm.id)}
                        onChange={() =>
                          toggleId(selectedPermissions, setSelectedPermissions, perm.id)
                        }
                      />
                      <label className="form-check-label" htmlFor={`menu-perm-${perm.id}`}>
                        {perm.name} <code className="small">{perm.code}</code>
                      </label>
                    </div>
                  ))}
                </div>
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
