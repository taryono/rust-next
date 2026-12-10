// frontend/store/authStore.js
import { create } from 'zustand';
import { api } from './api';
import { cookies } from './cookies';

/* ========================================================
   UTILITIES
======================================================== */

const normalizeUser = (user) => {
  if (!user || typeof user !== 'object') return null;

  return {
    id: user.id ?? null,
    name: user.name ?? '',
    foundation_id:user.foundation_id ?? '',
    email: user.email ?? '',
    roles: Array.isArray(user.roles) ? user.roles : [],
    permissions: Array.isArray(user.permissions) ? user.permissions : [],
    meta: user.meta ?? {},
  };
};

const initialState = {
  user: null,
  accessToken: null,
  refreshToken: null,
  isAuthenticated: false,
  isLoading: false,
  isInitialized: false,
  error: null,
  // Menu hasil filter backend berdasarkan role + permission user
  // (GET /api/menus/my-menus), disimpan setelah login berhasil.
  menus: [],
};

const MENUS_STORAGE_KEY = 'menus';

/* ========================================================
   STORE
======================================================== */

const useAuthStore = create((set, get) => ({
  ...initialState,

  /* ---------------------------------------------
     INITIALIZE (NON BLOCKING & SAFE)
  --------------------------------------------- */
  initialize: () => {
    try {
      const accessToken = cookies.getAccessToken();
      const refreshToken = cookies.getRefreshToken();
      const user = cookies.getUser();

      if (!accessToken || !refreshToken || !user) {
        set({ ...initialState, isInitialized: true });
        return false;
      }

      let storedMenus = [];
      try {
        storedMenus = JSON.parse(localStorage.getItem(MENUS_STORAGE_KEY) || '[]');
      } catch {
        storedMenus = [];
      }

      set({
        user: normalizeUser(user),
        accessToken,
        refreshToken,
        isAuthenticated: true,
        isInitialized: true,
        menus: Array.isArray(storedMenus) ? storedMenus : [],
      });

      // Segarkan menu dari API di latar belakang (izin bisa berubah).
      get().fetchMenus();

      return true;

    } catch (err) {
      console.warn('Auth initialize failed:', err);
      set({ ...initialState, isInitialized: true });
      return false;
    }
  },

  /* ---------------------------------------------
     LOGIN (DEFENSIVE & CLEAN)
  --------------------------------------------- */
  login: async (email, password) => {
    if (get().isLoading) return { success: false };

    set({ isLoading: true, error: null });

    try {
      const response = await api.login({ email, password });

      if (!response?.success || !response?.data) {
        throw new Error(response?.message || 'Login gagal');
      }

      const { access_token, refresh_token, user } = response.data;

      // Persist
      cookies.setTokens(access_token, refresh_token);
      cookies.setUser(user);

      set({
        user: normalizeUser(user),
        accessToken: access_token,
        refreshToken: refresh_token,
        isAuthenticated: true,

        isLoading: false,
        error: null,
      });

      // Ambil menu sesuai role + permission user, simpan untuk sidebar.
      // Kegagalan mengambil menu tidak menggagalkan login.
      await get().fetchMenus();

      return { success: true };

    } catch (error) {
      const message = parseAuthError(error);

      set({
        isLoading: false,
        error: message,
      });

      return { success: false, error: message };
    }
  },

  /* ---------------------------------------------
     FETCH MENUS (menu terfilter role + permission)
  --------------------------------------------- */
  fetchMenus: async () => {
    try {
      // Portal peminta menu: NEXT_PUBLIC_APP_CONTEXT di tiap app
      // (bo/portal/onboarding); default 'bo' untuk pengembangan lokal.
      const context = process.env.NEXT_PUBLIC_APP_CONTEXT || 'bo';
      const response = await api.getMyMenus(context);
      const menus = Array.isArray(response?.data) ? response.data : [];
      set({ menus });
      try {
        localStorage.setItem(MENUS_STORAGE_KEY, JSON.stringify(menus));
      } catch {
        // localStorage penuh/tidak tersedia: menu tetap ada di state.
      }
      return menus;
    } catch (err) {
      console.warn('Gagal mengambil menu user:', err);
      return get().menus;
    }
  },

  /* ---------------------------------------------
     REGISTER
  --------------------------------------------- */
  register: async (name, email, password) => {
    if (get().isLoading) return { success: false };

    set({ isLoading: true, error: null });

    try {
      const response = await api.register({ name, email, password });

      if (!response?.success || !response?.data) {
        throw new Error(response?.message || 'Register gagal');
      }

      // API register TIDAK menerbitkan token — responsnya hanya profil
      // user yang baru dibuat (201 + UserResponse). Menyimpan token di
      // sini akan mengisi cookie dengan undefined dan menandai sesi
      // sebagai login padahal belum. Login adalah langkah terpisah:
      // pemakai diarahkan ke halaman login setelah register berhasil.
      set({ isLoading: false, error: null });

      return { success: true, user: response.data };

    } catch (error) {
      const message = parseAuthError(error);

      set({
        isLoading: false,
        error: message,
      });

      return { success: false, error: message };
    }
  },

  /* ---------------------------------------------
     REFRESH TOKEN (OPTIONAL TAPI PENTING)
  --------------------------------------------- */
  refresh: async () => {
    try {
      const refreshToken = get().refreshToken;
      if (!refreshToken) throw new Error('No refresh token');

      const response = await api.refresh(refreshToken);

      if (!response?.success) throw new Error('Refresh gagal');

      const { access_token } = response.data;

      cookies.setTokens(access_token, refreshToken);

      set({
        accessToken: access_token,
        isAuthenticated: true,
      });

      return true;

    } catch {
      get().forceLogout();
      return false;
    }
  },

  /* ---------------------------------------------
     UPDATE USER PARTIAL
  --------------------------------------------- */
  updateUser: (updated) =>
    set((state) => ({
      user: normalizeUser({
        ...(state.user || {}),
        ...updated,
      }),
    })),

  /* ---------------------------------------------
     LOGOUT (SAFE)
  --------------------------------------------- */
  logout: () => {
    cookies.clearAll();
    try { localStorage.removeItem(MENUS_STORAGE_KEY); } catch {}

    set({
      ...initialState,
      isInitialized: true,
    });
  },

  /* ---------------------------------------------
     FORCE LOGOUT (TOKEN EXPIRED)
  --------------------------------------------- */
  forceLogout: () => {
    cookies.clearAll();
    try { localStorage.removeItem(MENUS_STORAGE_KEY); } catch {}

    set({
      ...initialState,
      isInitialized: true,
      error: 'Sesi telah berakhir, silakan login ulang.',
    });
  },

  clearError: () => set({ error: null }),
}));

/* ========================================================
   HELPER ERROR PARSER
======================================================== */

function parseAuthError(error) {
  // Network mati
  if (
    error.code === 'ERR_NETWORK' ||
    error.message?.includes('Network Error')
  ) {
    return 'Server sedang tidak tersedia. Silakan coba lagi nanti.';
  }

  // Timeout
  if (error.code === 'ECONNABORTED') {
    return 'Koneksi ke server timeout.';
  }

  // Backend message
  if (error.response?.data?.message) {
    return error.response.data.message;
  }

  return error.message || 'Terjadi kesalahan tidak dikenal';
}

export default useAuthStore;