'use client';

import { useState, useEffect } from 'react';

/**
 * Baris filter per kolom di bawah header tabel.
 *
 * columns: [{ key, label, type: 'text'|'select'|'date', options?, loadOptions? }]
 *   - key        nama kolom database, dikirim sebagai f_<key>
 *   - select     dropdown; options statis atau loadOptions() -> [{id,name}]
 *   - date       input tanggal
 * onSearch(filters) hanya dipanggil saat tombol Cari diklik (atau Enter),
 * bukan live search, agar server tidak terbebani request per ketikan.
 */
export default function ColumnFilterRow({ columns, onSearch, leadingEmpty = 0, trailingEmpty = 0 }) {
  const [values, setValues] = useState({});
  const [optionsMap, setOptionsMap] = useState({});

  useEffect(() => {
    columns.forEach((col) => {
      if (col.type === 'select' && col.loadOptions) {
        col.loadOptions()
          .then((list) => setOptionsMap((prev) => ({ ...prev, [col.key]: list || [] })))
          .catch(() => setOptionsMap((prev) => ({ ...prev, [col.key]: [] })));
      }
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const setValue = (key, value) => setValues((prev) => ({ ...prev, [key]: value }));

  const handleSearch = () => {
    const filters = {};
    columns.forEach((col) => {
      filters[`f_${col.key}`] = values[col.key] || '';
    });
    onSearch(filters);
  };

  const handleReset = () => {
    setValues({});
    const filters = {};
    columns.forEach((col) => {
      filters[`f_${col.key}`] = '';
    });
    onSearch(filters);
  };

  const onKeyDown = (e) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      handleSearch();
    }
  };

  return (
    <tr className="column-filter-row">
      {Array.from({ length: leadingEmpty }).map((_, i) => (
        <th key={`empty-${i}`} className="py-1"></th>
      ))}
      {columns.map((col) => (
        <th key={col.key} className="py-1">
          {col.type === 'select' ? (
            <select
              className="form-select form-select-sm"
              value={values[col.key] || ''}
              onChange={(e) => setValue(col.key, e.target.value)}
              onKeyDown={onKeyDown}
              aria-label={`Filter ${col.label}`}
            >
              <option value="">Semua {col.label}</option>
              {(col.options || optionsMap[col.key] || []).map((opt) => (
                <option key={opt.id} value={opt.id}>
                  {opt.name}
                </option>
              ))}
            </select>
          ) : (
            <input
              type={col.type === 'date' ? 'date' : 'text'}
              className="form-control form-control-sm"
              placeholder={`Cari ${col.label}...`}
              value={values[col.key] || ''}
              onChange={(e) => setValue(col.key, e.target.value)}
              onKeyDown={onKeyDown}
              aria-label={`Filter ${col.label}`}
            />
          )}
        </th>
      ))}
      {Array.from({ length: trailingEmpty }).map((_, i) => (
        <th key={`trail-${i}`} className="py-1"></th>
      ))}
      <th className="py-1">
        <div className="btn-list flex-nowrap">
          <button type="button" className="btn btn-sm btn-primary" onClick={handleSearch}>
            <i className="ti ti-search me-1"></i>Cari
          </button>
          <button type="button" className="btn btn-sm btn-outline-secondary" onClick={handleReset}>
            Reset
          </button>
        </div>
      </th>
    </tr>
  );
}
