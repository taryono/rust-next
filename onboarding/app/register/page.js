"use client";

// Halaman pendaftaran akun onboarding (PMB) — membuat akun lewat
// @sekolah/auth (POST /api/auth/register). Register di API tidak
// menerbitkan token, jadi setelah berhasil user diarahkan ke /login
// untuk masuk dengan akun barunya.

import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useAuthStore } from "@sekolah/auth";

export default function Page() {
  const router = useRouter();
  const register = useAuthStore((s) => s.register);
  const isLoading = useAuthStore((s) => s.isLoading);

  const [name, setName] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [error, setError] = useState("");
  const [done, setDone] = useState(false);

  async function handleSubmit(e) {
    e.preventDefault();
    setError("");

    if (password !== confirm) {
      setError("Konfirmasi kata sandi tidak sama.");
      return;
    }

    const result = await register(name.trim(), email.trim(), password);
    if (result.success) {
      setDone(true);
      router.push("/login");
    } else {
      setError(result.error || "Pendaftaran gagal, silakan coba lagi.");
    }
  }

  return (
    <div
      className="d-flex align-items-center justify-content-center"
      style={{ minHeight: "100vh", background: "#F4F6FA", padding: "24px 16px" }}
    >
      <div className="card shadow-sm" style={{ width: "100%", maxWidth: 420 }}>
        <div className="card-body p-4">
          <div className="text-center mb-4">
            <div
              className="d-inline-flex align-items-center justify-content-center text-white mb-2"
              style={{ width: 44, height: 44, background: "#1565C0", borderRadius: 12, fontSize: "1.3rem" }}
            >
              <i className="bi bi-mortarboard-fill" />
            </div>
            <h1 className="h5 mb-1">Daftar Akun PMB</h1>
            <p className="text-muted small mb-0">
              Buat akun untuk memulai pendaftaran siswa baru.
            </p>
          </div>

          {error && (
            <div className="alert alert-danger py-2" role="alert">
              {error}
            </div>
          )}
          {done && (
            <div className="alert alert-success py-2" role="alert">
              Akun berhasil dibuat. Mengalihkan ke halaman login…
            </div>
          )}

          <form onSubmit={handleSubmit} noValidate>
            <div className="mb-3">
              <label htmlFor="name" className="form-label">Nama lengkap</label>
              <input
                id="name"
                type="text"
                className="form-control"
                value={name}
                onChange={(e) => setName(e.target.value)}
                required
                minLength={3}
                autoComplete="name"
              />
            </div>
            <div className="mb-3">
              <label htmlFor="email" className="form-label">Email</label>
              <input
                id="email"
                type="email"
                className="form-control"
                value={email}
                onChange={(e) => setEmail(e.target.value)}
                required
                autoComplete="email"
              />
            </div>
            <div className="mb-3">
              <label htmlFor="password" className="form-label">Kata sandi</label>
              <input
                id="password"
                type="password"
                className="form-control"
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
                minLength={6}
                autoComplete="new-password"
              />
              <div className="form-text">Minimal 6 karakter.</div>
            </div>
            <div className="mb-4">
              <label htmlFor="confirm" className="form-label">Konfirmasi kata sandi</label>
              <input
                id="confirm"
                type="password"
                className="form-control"
                value={confirm}
                onChange={(e) => setConfirm(e.target.value)}
                required
                autoComplete="new-password"
              />
            </div>
            <button type="submit" className="btn btn-primary w-100" disabled={isLoading}>
              {isLoading ? "Memproses…" : "Daftar"}
            </button>
          </form>

          <p className="text-center small text-muted mt-3 mb-0">
            Sudah punya akun? <Link href="/login">Masuk di sini</Link>
          </p>
        </div>
      </div>
    </div>
  );
}
