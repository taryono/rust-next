'use client';
// Halaman verifikasi email, lupa password, dan reset password
// bersama untuk bo/portal/onboarding. Tautan dari email membuka
// /verify-email?token=... dan /reset-password?token=...
import { useEffect, useState } from 'react';
import { api } from './api';

function Shell({ title, children }) {
    return (
        <div className="container py-5" style={{ maxWidth: 440 }}>
            <div className="card">
                <div className="card-body">
                    <h2 className="h4 mb-3">{title}</h2>
                    {children}
                </div>
            </div>
        </div>
    );
}

function tokenFromUrl() {
    if (typeof window === 'undefined') return '';
    return new URLSearchParams(window.location.search).get('token') || '';
}

export function VerifyEmailPage() {
    const [state, setState] = useState('proses');
    const [email, setEmail] = useState('');
    const [message, setMessage] = useState('');

    useEffect(() => {
        const token = tokenFromUrl();
        if (!token) { setState('gagal'); return; }
        api.verifyEmail(token)
            .then(() => setState('sukses'))
            .catch(() => setState('gagal'));
    }, []);

    const resend = async (e) => {
        e.preventDefault();
        try {
            const r = await api.resendVerification(email);
            setMessage(r?.data?.message || 'Permintaan diterima.');
        } catch {
            setMessage('Gagal mengirim, coba lagi.');
        }
    };

    return (
        <Shell title="Verifikasi Email">
            {state === 'proses' && <p>Memverifikasi email Anda…</p>}
            {state === 'sukses' && (
                <>
                    <p className="text-success">Email terverifikasi. Silakan login.</p>
                    <a className="btn btn-primary" href="/login">Ke halaman login</a>
                </>
            )}
            {state === 'gagal' && (
                <>
                    <p className="text-danger">Tautan tidak valid atau sudah kedaluwarsa.</p>
                    <form onSubmit={resend}>
                        <div className="mb-3">
                            <label className="form-label">Email</label>
                            <input type="email" className="form-control" required
                                value={email} onChange={(e) => setEmail(e.target.value)} />
                        </div>
                        <button className="btn btn-primary" type="submit">Kirim ulang verifikasi</button>
                    </form>
                    {message && <p className="mt-3">{message}</p>}
                </>
            )}
        </Shell>
    );
}

export function ForgotPasswordPage() {
    const [email, setEmail] = useState('');
    const [message, setMessage] = useState('');
    const submit = async (e) => {
        e.preventDefault();
        try {
            const r = await api.forgotPassword(email);
            setMessage(r?.data?.message || 'Permintaan diterima.');
        } catch {
            setMessage('Gagal mengirim, coba lagi.');
        }
    };
    return (
        <Shell title="Lupa Password">
            <form onSubmit={submit}>
                <div className="mb-3">
                    <label className="form-label">Email</label>
                    <input type="email" className="form-control" required
                        value={email} onChange={(e) => setEmail(e.target.value)} />
                </div>
                <button className="btn btn-primary" type="submit">Kirim tautan reset</button>
            </form>
            {message && <p className="mt-3">{message}</p>}
            <p className="mt-3"><a href="/login">Kembali ke login</a></p>
        </Shell>
    );
}

export function ResetPasswordPage() {
    const [password, setPassword] = useState('');
    const [confirm, setConfirm] = useState('');
    const [message, setMessage] = useState('');
    const [done, setDone] = useState(false);
    const submit = async (e) => {
        e.preventDefault();
        if (password.length < 10 || !/[A-Za-z]/.test(password) || !/[0-9]/.test(password)) {
            setMessage('Password minimal 10 karakter, mengandung huruf dan angka.');
            return;
        }
        if (password !== confirm) {
            setMessage('Konfirmasi password tidak sama.');
            return;
        }
        try {
            await api.resetPassword(tokenFromUrl(), password);
            setDone(true);
        } catch (err) {
            setMessage(err?.response?.data?.error || 'Gagal reset password.');
        }
    };
    return (
        <Shell title="Reset Password">
            {done ? (
                <>
                    <p className="text-success">Password berhasil diubah. Semua sesi lama dicabut, silakan login ulang.</p>
                    <a className="btn btn-primary" href="/login">Ke halaman login</a>
                </>
            ) : (
                <form onSubmit={submit}>
                    <div className="mb-3">
                        <label className="form-label">Password baru</label>
                        <input type="password" className="form-control" required
                            value={password} onChange={(e) => setPassword(e.target.value)} />
                        <div className="form-text">Minimal 10 karakter, mengandung huruf dan angka.</div>
                    </div>
                    <div className="mb-3">
                        <label className="form-label">Ulangi password</label>
                        <input type="password" className="form-control" required
                            value={confirm} onChange={(e) => setConfirm(e.target.value)} />
                    </div>
                    <button className="btn btn-primary" type="submit">Simpan password baru</button>
                    {message && <p className="mt-3 text-danger">{message}</p>}
                </form>
            )}
        </Shell>
    );
}
