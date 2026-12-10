"use client";

// Halaman login onboarding (PMB) — memakai komponen LoginPage bersama
// dari @sekolah/auth (desain EduPulse), disambungkan ke API asli lewat
// auth store bersama. Setelah login berhasil user kembali ke beranda.

import { LoginPage, useAuthStore } from "@sekolah/auth";

export default function Page() {
  const login = useAuthStore((s) => s.login);

  async function handleLogin(email, password) {
    const result = await login(email, password);
    return result.success;
  }

  return <LoginPage onLogin={handleLogin} redirectTo="/" />;
}
