'use client';

import { useState, useEffect, useCallback } from 'react';
import { api } from '@/lib/api';
import { alertError } from '@/lib/alert';
import useAuthStore from '@/store/authStore';

const extractList = (response) => {
  const body =
    response?.data && !Array.isArray(response.data) ? response.data : response;
  return Array.isArray(body?.data) ? body.data : [];
};

// Nama yayasan efektif selalu ditampilkan agar user tahu sedang berada
// di yayasan mana. Khusus system_owner / user yayasan 1 (can_cross):
// dropdown yayasan (termasuk Semua Yayasan) + dropdown login-as role
// di yayasan terpilih. Perpindahan konteks meminta token baru ke
// POST /api/auth/login-as; foundation_id efektif dibawa JWT.
export default function FoundationSwitcher() {
  const session = useAuthStore((state) => state.session);
  const loginAs = useAuthStore((state) => state.loginAs);
  const [foundations, setFoundations] = useState([]);
  const [roles, setRoles] = useState([]);
  const [busy, setBusy] = useState(false);

  const canCross = !!session?.can_cross_foundation;
  const effectiveId = session?.foundation_id;
  const isImpersonating =
    session?.as_foundation_id !== null && session?.as_foundation_id !== undefined;

  const loadRoles = useCallback(async () => {
    try {
      const response = await api.getRoles('?page=1&per_page=100');
      setRoles(extractList(response));
    } catch {
      setRoles([]);
    }
  }, []);

  useEffect(() => {
    if (!canCross) return;
    (async () => {
      try {
        const response = await api.getFoundations('?page=1&per_page=100');
        setFoundations(extractList(response));
      } catch {
        setFoundations([]);
      }
    })();
  }, [canCross]);

  // Role login-as mengikuti yayasan efektif saat ini.
  useEffect(() => {
    if (canCross && effectiveId) loadRoles();
  }, [canCross, effectiveId, loadRoles]);

  if (!session) return null;

  const switchContext = async (foundationId, roleId = null) => {
    setBusy(true);
    try {
      const result = await loginAs(foundationId, roleId);
      if (!result.success) {
        alertError(result.error || 'Gagal berpindah yayasan');
        return;
      }
      // Muat ulang agar seluruh halaman memakai konteks yayasan baru.
      window.location.reload();
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="d-flex align-items-center gap-2 me-3">
      <span
        className={`badge ${isImpersonating ? 'bg-orange-lt' : 'bg-blue-lt'} fs-6`}
        title={
          isImpersonating
            ? 'Sedang login-as di yayasan ini'
            : 'Yayasan Anda saat ini'
        }
      >
        <i className="ti ti-building me-1"></i>
        {session.foundation_name || `Yayasan #${effectiveId ?? '-'}`}
        {session.as_role && (
          <span className="ms-1">· sebagai {session.as_role}</span>
        )}
      </span>

      {canCross && (
        <>
          <select
            className="form-select form-select-sm"
            style={{ width: 190 }}
            disabled={busy}
            value={isImpersonating ? String(session.as_foundation_id) : 'home'}
            onChange={(e) => {
              const value = e.target.value;
              if (value === 'home') switchContext(null);
              else switchContext(Number(value));
            }}
            aria-label="Pilih yayasan (as_foundation_id)"
          >
            <option value="home">Yayasan saya</option>
            <option value="0">Semua Yayasan</option>
            {foundations.map((f) => (
              <option key={f.id} value={f.id}>
                {f.name}
              </option>
            ))}
          </select>

          {effectiveId > 0 && (
            <select
              className="form-select form-select-sm"
              style={{ width: 170 }}
              disabled={busy}
              value={session.as_role_id ? String(session.as_role_id) : ''}
              onChange={(e) => {
                const roleId = e.target.value ? Number(e.target.value) : null;
                switchContext(effectiveId, roleId);
              }}
              aria-label="Login as role"
            >
              <option value="">Login as: role saya</option>
              {roles.map((role) => (
                <option key={role.id} value={role.id}>
                  Login as: {role.name}
                </option>
              ))}
            </select>
          )}

          {isImpersonating && (
            <button
              className="btn btn-sm btn-outline-secondary"
              disabled={busy}
              onClick={() => switchContext(null)}
            >
              Kembali
            </button>
          )}
        </>
      )}
    </div>
  );
}
