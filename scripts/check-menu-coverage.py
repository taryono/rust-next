#!/usr/bin/env python3
"""Periksa cakupan menu rust-next: halaman vs seed menu vs fallback.

Latar: guard AuthLayout melempar user ke /dashboard bila halaman yang
dibuka tidak ada di menu terfilter (menu DB per context portal). Kelas
bug ini sudah kejadian dua kali: halaman Tahun Ajaran/Jenjang Kelas
tidak punya entri seed menu (2026-12-13), lalu salinan seed tertanam
di api/schema.sql tertinggal dari file seed-nya (2026-12-14). Skrip ini
memeriksa ketiganya sekaligus, tanpa API/MySQL:

  1. Setiap halaman /dashboard/* di bo/portal/onboarding punya entri
     seed menu dengan menu_context aplikasi itu (atau 'global').
     Pengecualian: /dashboard dan /dashboard/profile selalu boleh
     menurut guard; segmen dinamis [param] tercakup prefix induknya.
  2. Setiap href di fallback config/tree_menu.js menunjuk halaman yang
     benar-benar ada di aplikasi itu (fallback tampil bila tabel menus
     kosong; href tanpa halaman = link mati di sidebar).
  3. Salinan tertanam di api/schema.sql sama dengan file seed-nya:
     menu (key/href/context), katalog permission, ikatan
     menu_permissions.

Pakai:  python3 scripts/check-menu-coverage.py
Keluar 0 bila bersih, 1 bila ada temuan (daftar temuan dicetak).
Hanya membaca file repo, tidak mengubah apa pun.
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APPS = ["bo", "portal", "onboarding"]
EXEMPT = {"/dashboard", "/dashboard/profile"}


def read(rel):
    with open(os.path.join(ROOT, rel), encoding="utf-8") as fh:
        return fh.read()


def dashboard_pages(app):
    base = os.path.join(ROOT, app, "app", "dashboard")
    pages = []
    for dirpath, _dirs, files in os.walk(base):
        if "page.js" in files or "page.jsx" in files:
            rel = os.path.relpath(dirpath, os.path.join(ROOT, app, "app"))
            pages.append("/" + rel.replace(os.sep, "/"))
    return sorted(pages)


def parse_seed_menus(sql):
    """{(key, href, context)} dari baris VALUES seed menu."""
    rows = set()
    pattern = re.compile(
        r"\(\s*\d+,\s*'([^']+)',\s*'[^']*',\s*\d+,\s*"
        r"(NULL|'([^']*)'),\s*'[^']*',\s*(?:NULL|\d+),\s*\d+,\s*'([^']+)'"
    )
    for key, _href_raw, href, context in pattern.findall(sql):
        rows.add((key, href or None, context))
    return rows


def parse_permission_codes(sql):
    return set(re.findall(r"\(\s*1,\s*'([a-z_]+\.[a-z]+)',", sql))


def parse_menu_bindings(sql):
    return set(
        re.findall(
            r"menu_permissions.*?m\.`key` = '([^']+)' AND p\.`code` = '([^']+)'",
            sql,
        )
    )


def tree_menu_hrefs(app):
    path = os.path.join(ROOT, app, "config", "tree_menu.js")
    if not os.path.exists(path):
        return []
    return sorted(set(re.findall(r"href:\s*'([^']*)'", read(f"{app}/config/tree_menu.js"))))


def page_exists(pages, href):
    """href cocok halaman persis, atau halaman dinamis di bawahnya
    (mis. /dashboard/employees/permanent -> /dashboard/employees/[status])."""
    if href in pages:
        return True
    for page in pages:
        parts = page.split("/")
        href_parts = href.split("/")
        if len(parts) != len(href_parts):
            continue
        if all(p == h or (p.startswith("[") and p.endswith("]"))
               for p, h in zip(parts, href_parts)):
            return True
    return False


def main():
    findings = []

    seed_menus = parse_seed_menus(read("api/seed_menus.sql"))
    schema = read("api/schema.sql")
    schema_menus = parse_seed_menus(schema)

    # 1+2: halaman dan fallback per aplikasi
    for app in APPS:
        pages = dashboard_pages(app)
        menu_hrefs = {
            href for _key, href, ctx in seed_menus
            if href and ctx in (app, "global")
        }
        for page in pages:
            if page in EXEMPT or "[" in page:
                continue
            if page not in menu_hrefs and not any(
                page.startswith(h + "/") for h in menu_hrefs if h != "/dashboard"
            ):
                findings.append(
                    f"[{app}] halaman {page} tidak punya entri seed menu "
                    f"context '{app}'/global -> guard melempar ke /dashboard"
                )
        for href in tree_menu_hrefs(app):
            if not page_exists(pages, href):
                findings.append(
                    f"[{app}] fallback tree_menu.js href {href} tidak ada "
                    f"halamannya di {app} -> link mati bila tabel menus kosong"
                )

    # 3: drift salinan tertanam schema.sql vs file seed
    if seed_menus != schema_menus:
        for row in sorted(seed_menus - schema_menus, key=str):
            findings.append(f"[schema.sql] menu seed belum tertanam: {row}")
        for row in sorted(schema_menus - seed_menus, key=str):
            findings.append(f"[schema.sql] menu tertanam tidak ada di seed: {row}")

    seed_perms = parse_permission_codes(read("api/seed_permissions.sql"))
    schema_perms = parse_permission_codes(schema)
    if seed_perms != schema_perms:
        findings.append(
            f"[schema.sql] katalog permission drift: seed {len(seed_perms)} "
            f"vs tertanam {len(schema_perms)}; hilang "
            f"{sorted(seed_perms - schema_perms)}, ekstra "
            f"{sorted(schema_perms - seed_perms)}"
        )

    seed_bindings = parse_menu_bindings(read("api/seed_permissions.sql"))
    schema_bindings = parse_menu_bindings(schema)
    if seed_bindings != schema_bindings:
        findings.append(
            f"[schema.sql] ikatan menu_permissions drift: seed "
            f"{len(seed_bindings)} vs tertanam {len(schema_bindings)}; hilang "
            f"{sorted(seed_bindings - schema_bindings)}, ekstra "
            f"{sorted(schema_bindings - seed_bindings)}"
        )

    if findings:
        print(f"{len(findings)} temuan cakupan menu:")
        for item in findings:
            print(" -", item)
        return 1
    print("Cakupan menu bersih: semua halaman terjangkau menu, fallback "
          "tanpa link mati, schema.sql sama dengan file seed.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
