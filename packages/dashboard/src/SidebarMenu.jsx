"use client";

// @sekolah/dashboard — SidebarMenu
// Menu multilevel yang digenerate dari data (data-driven), sesuai catatan
// desain di dashboard-edu-pulse/note-dashboard.md: struktur menu hidup di
// file data milik tiap app, komponen ini hanya men-render.
//
// Contoh data:
//   const menu = [
//     { label: "Dashboard", icon: "bi bi-speedometer2", href: "/dashboard" },
//     {
//       label: "Akademik",
//       icon: "bi bi-mortarboard",
//       children: [
//         { label: "Kelas", href: "/kelas" },
//         { label: "Jadwal", href: "/jadwal" },
//       ],
//     },
//   ];
//   <SidebarMenu menu={menu} />
//
// Item aktif ditandai bila prop activePath sama dengan href item.

import { useState } from "react";
import Link from "next/link";

function MenuItem({ item, activePath, depth = 0 }) {
  const hasChildren = Array.isArray(item.children) && item.children.length > 0;
  const childActive = hasChildren && item.children.some((c) => c.href === activePath);
  const [open, setOpen] = useState(childActive);

  if (!hasChildren) {
    const active = item.href === activePath;
    return (
      <li className="nav-item">
        <Link
          href={item.href || "#"}
          className={`nav-link d-flex align-items-center gap-2 ${active ? "active" : ""}`}
          style={depth > 0 ? { paddingLeft: "2.25rem" } : undefined}
          aria-current={active ? "page" : undefined}
        >
          {item.icon && <i className={item.icon} aria-hidden="true" />}
          <span>{item.label}</span>
          {item.badge != null && (
            <span className="badge bg-primary ms-auto">{item.badge}</span>
          )}
        </Link>
      </li>
    );
  }

  return (
    <li className="nav-item">
      <button
        type="button"
        className="nav-link d-flex align-items-center gap-2 w-100 text-start border-0 bg-transparent"
        onClick={() => setOpen((v) => !v)}
        aria-expanded={open}
      >
        {item.icon && <i className={item.icon} aria-hidden="true" />}
        <span>{item.label}</span>
        <i
          className={`bi bi-chevron-${open ? "down" : "right"} ms-auto`}
          aria-hidden="true"
        />
      </button>
      {open && (
        <ul className="nav flex-column">
          {item.children.map((child) => (
            <MenuItem
              key={child.href || child.label}
              item={child}
              activePath={activePath}
              depth={depth + 1}
            />
          ))}
        </ul>
      )}
    </li>
  );
}

export default function SidebarMenu({ menu = [], activePath = "" }) {
  return (
    <ul className="nav flex-column sidebar-menu">
      {menu.map((item) => (
        <MenuItem key={item.href || item.label} item={item} activePath={activePath} />
      ))}
    </ul>
  );
}
