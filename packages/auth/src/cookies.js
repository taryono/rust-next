// frontend/lib/cookies.js
import Cookies from 'js-cookie';

const TOKEN_KEY = 'access_token';
const REFRESH_TOKEN_KEY = 'refresh_token';
const USER_KEY = 'user';

export const cookies = {
    // Hanya access token yang disimpan JS. Refresh token kini cookie
    // httpOnly dari API (path /api/auth) — tidak bisa dibaca JavaScript,
    // sehingga XSS tidak bisa mencurinya. Argumen kedua dipertahankan
    // agar pemanggil lama tidak berubah, tapi tidak disimpan.
    setTokens: (accessToken) => {
        Cookies.set(TOKEN_KEY, accessToken, {
            path: '/',
            sameSite: 'strict',
            expires: 1 / 96 // 1/96 day = 15 minutes
        });
        // Bersihkan sisa cookie refresh lama yang terbaca JS.
        Cookies.remove(REFRESH_TOKEN_KEY, { path: '/' });
    },

    // Set user data
    setUser: (user) => {
        Cookies.set(USER_KEY, JSON.stringify(user), {
            expires: 7,
            path: '/',
            sameSite: 'strict',
        });
    },

    // Get tokens
    getAccessToken: () => {
        return Cookies.get(TOKEN_KEY);
    },

    getRefreshToken: () => {
        return Cookies.get(REFRESH_TOKEN_KEY);
    },

    // Get user
    getUser: () => {
        const userStr = Cookies.get(USER_KEY);
        try {
            return userStr ? JSON.parse(userStr) : null;
        } catch (e) {
            return null;
        }
    },

    // Remove all
    clearAll: () => {
        const cookieOptions = {
            path: '/',
        };

        Cookies.remove(TOKEN_KEY, cookieOptions);
        Cookies.remove(REFRESH_TOKEN_KEY, cookieOptions);
        Cookies.remove(USER_KEY, cookieOptions);

        // Fallback: clear dari semua possible paths
        Cookies.remove(TOKEN_KEY);
        Cookies.remove(REFRESH_TOKEN_KEY);
        Cookies.remove(USER_KEY);
    },

    // Check if authenticated
    isAuthenticated: () => {
        return !!Cookies.get(TOKEN_KEY) && !!Cookies.get(REFRESH_TOKEN_KEY);
    },
};