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
  // Sesi yayasan efektif dari JWT: { foundation_id, foundation_name,
  // home_foundation_id, can_cross_foundation, as_foundation_id, as_role }
  session: null,
};

const MENUS_STORAGE_KEY = 'menus';
const SESSION_STORAGE_KEY = 'session';

const extractSession = (data) => ({
  foundation_id: data.foundation_id ?? data.user?.foundation_id ?? null,
  foundation_name: data.foundation_name ?? '',
  home_foundation_id: data.home_foundation_id ?? data.user?.foundation_id ?? null,
  can_cross_foundation: !!data.can_cross_foundation,
  as_foundation_id: data.as_foundation_id ?? null,
  as_role: data.as_role ?? null,
  as_role_id: data.as_role_id ?? null,
});

const persistSession = (session) => {
  try {
    if (session) localStorage.setItem(SESSION_STORAGE_KEY, JSON.stringify(session));
    else localStorage.removeItem(SESSION_STORAGE_KEY);
  } catch {}
};

/* ========================================================
   STORE
======================================================== */

const useAuthStore = create((set, get) => ({
  ...initialState,

  /* ---------------------------------------------
     INITIALIZE (NON BLOCKING & SAFE)
  --------------------------------------------- */
  initialize: () => {
    // Idempoten: initialize dipanggil dari RootLayout, AuthProvider,
    // dan withAuth. Tanpa guard ini, panggilan susulan membaca cookie
    // dan bisa menimpa state login yang baru saja terbentuk (race
    // yang membuat redirect login/logout kadang tidak terjadi).
    if (get().isInitialized && get().isAuthenticated) {
      return true;
    }
    try {
      const accessToken = cookies.getAccessToken();
      const refreshToken = cookies.getRefreshToken();
      const user = cookies.getUser();

      if (!accessToken || !refreshToken || !user) {
        set({ ...initialState, isInitialized: true });
        return false;
      }

      let storedSession = null;
      try {
        storedSession = JSON.parse(localStorage.getItem(SESSION_STORAGE_KEY) || 'null');
      } catch {
        storedSession = null;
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
        session: storedSession,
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
      const session = extractSession(response.data);

      // Persist
      cookies.setTokens(access_token, refresh_token);
      cookies.setUser(user);
      persistSession(session);

      set({
        user: normalizeUser(user),
        accessToken: access_token,
        refreshToken: refresh_token,
        isAuthenticated: true,
        session,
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
     LOGIN-AS (lintas yayasan, system_owner / yayasan 1)
     foundationId: null = yayasan asal, 0 = semua yayasan,
     >0 = yayasan tujuan. roleId membatasi akses sebagai role itu.
  --------------------------------------------- */
  loginAs: async (foundationId, roleId = null) => {
    try {
      const response = await api.loginAs({
        foundation_id: foundationId,
        role_id: roleId,
      });
      if (!response?.success || !response?.data) {
        throw new Error(response?.message || 'Login-as gagal');
      }
      const { access_token, refresh_token, user } = response.data;
      const session = extractSession(response.data);
      cookies.setTokens(access_token, refresh_token);
      cookies.setUser(user);
      persistSession(session);
      set({
        user: normalizeUser(user),
        accessToken: access_token,
        refreshToken: refresh_token,
        session,
        error: null,
      });
      await get().fetchMenus();
      return { success: true, session };
    } catch (error) {
      return { success: false, error: parseAuthError(error) };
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
      console.warn('Gagal mengambil menu user:', err.message);
      let menus = get().menus;
      if (!menus?.length) {
        try {
          menus = JSON.parse(localStorage.getItem(MENUS_STORAGE_KEY)) || [];
        } catch {
          menus = [];
        }
        set({ menus });
      }
      return menus;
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
    persistSession(null);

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
    persistSession(null);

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