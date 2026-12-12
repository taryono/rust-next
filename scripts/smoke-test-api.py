#!/usr/bin/env python3
"""Smoke test rust-next: GET semua endpoint list, laporkan yang bukan 200.

Pakai (API harus jalan, mis. cargo run di terminal lain):
    python3 smoke-test-api.py
Email/password ditanya saat jalan (password tidak ditampilkan/disimpan),
atau lewat env: API_EMAIL=... API_PASSWORD=... python3 smoke-test-api.py
Base URL bisa diganti: API_BASE=http://localhost:8080 (default).
Hanya GET, tidak mengubah data. Jeda 0,15 detik antar-request agar
tidak kena rate limit governor.
"""
import getpass
import json
import os
import sys
import time
import urllib.error
import urllib.request

BASE = os.environ.get("API_BASE", "http://localhost:8080").rstrip("/")

ENDPOINTS = [
    "/api/academic_years", "/api/applicants", "/api/attendances",
    "/api/authors", "/api/boarding_schools", "/api/book_categories",
    "/api/book_copies", "/api/books", "/api/borrowings",
    "/api/class_levels", "/api/classes", "/api/courses",
    "/api/departments", "/api/employees", "/api/foundation-regulations",
    "/api/foundation_types", "/api/foundations", "/api/guardians",
    "/api/invoices", "/api/menus", "/api/payments", "/api/permissions",
    "/api/positions", "/api/publishers", "/api/registrations",
    "/api/regulations", "/api/roles", "/api/rooms", "/api/schools",
    "/api/semesters", "/api/settings", "/api/sports", "/api/students",
    "/api/subjects", "/api/teachers", "/api/unit-types", "/api/units",
    "/api/universities", "/api/user_profiles", "/api/users",
    "/api/menus/my-menus?context=bo", "/api/units/options",
    "/api/users/me", "/api/calendar/events", "/api/reports/widgets",
    "/api/notifications/status", "/api/notifications/logs",
    "/api/notifications/templates", "/api/notifications/type-settings",
    "/api/uploads/status",
]


def request(method, path, token=None, payload=None):
    data = json.dumps(payload).encode() if payload is not None else None
    req = urllib.request.Request(BASE + path, data=data, method=method)
    req.add_header("Content-Type", "application/json")
    if token:
        req.add_header("Authorization", "Bearer " + token)
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            return resp.status, resp.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode("utf-8", "replace")


def main():
    email = os.environ.get("API_EMAIL") or input("Email login: ").strip()
    password = os.environ.get("API_PASSWORD") or getpass.getpass("Password: ")
    try:
        status, body = request("POST", "/api/auth/login",
                               payload={"email": email, "password": password})
    except OSError as e:
        print(f"Tidak bisa terhubung ke {BASE}: {e}")
        print("Pastikan API jalan (cargo run) lalu coba lagi.")
        return 2
    if status != 200:
        print(f"Login gagal ({status}): {body[:300]}")
        return 2
    parsed = json.loads(body)
    token = (parsed.get("data") or parsed).get("access_token")
    if not token:
        print("Login 200 tapi access_token tidak ditemukan di respons.")
        return 2

    gagal = []
    for path in ENDPOINTS:
        sep = "&" if "?" in path else "?"
        url = path if path.endswith(("/me", "/status", "/options")) or "my-menus" in path \
            else f"{path}{sep}page=1&per_page=5"
        try:
            status, body = request("GET", url, token=token)
        except OSError as e:
            status, body = 0, str(e)
        tanda = "OK " if status == 200 else "GAGAL"
        print(f"[{tanda}] {status} {path}")
        if status != 200:
            gagal.append((path, status, body[:300]))
        time.sleep(0.15)

    print(f"\n{len(ENDPOINTS) - len(gagal)}/{len(ENDPOINTS)} endpoint OK.")
    if gagal:
        print("\nYang gagal (kirim daftar ini ke Muse untuk dibetulkan):")
        for path, status, body in gagal:
            print(f"- {status} {path}\n  {body}")
        return 1
    print("Semua endpoint list sehat.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
