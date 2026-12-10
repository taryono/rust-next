"use client";

// @sekolah/dashboard — TopNav
// Bar atas dashboard bersama: judul app di kiri, slot kanan bebas diisi app
// pemakai (children), mis. tombol profil / logout. Styling Bootstrap 5.

export default function TopNav({ title = "Dashboard", children }) {
  return (
    <nav className="navbar navbar-expand bg-body-tertiary border-bottom px-3 topnav-dashboard">
      <span className="navbar-brand mb-0 h1 fs-6">{title}</span>
      <div className="ms-auto d-flex align-items-center gap-2">{children}</div>
    </nav>
  );
}
