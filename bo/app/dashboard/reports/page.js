'use client';

import { useEffect, useState } from 'react';
import dynamic from 'next/dynamic';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import Loader from '@/components/ui/Loader';

const Chart = dynamic(() => import('react-apexcharts'), { ssr: false });

function WidgetChart({ widget, range }) {
  const [data, setData] = useState(null);
  const [error, setError] = useState(null);

  useEffect(() => {
    const params = {};
    if (range?.from) params.from = range.from;
    if (range?.to) params.to = range.to;
    api.getReportData(widget.key, params)
      .then((res) => setData(res?.data || res))
      .catch((err) => setError(err.response?.data?.error || 'Gagal memuat data'));
  }, [widget.key, range]);

  if (error) return <div className="text-danger">{error}</div>;
  if (!data) return <div className="text-secondary">Memuat...</div>;
  if (!data.labels?.length) return <div className="text-secondary">Belum ada data</div>;

  const isPie = widget.chart_type === 'pie' || widget.chart_type === 'donut';
  const options = {
    chart: { type: widget.chart_type, toolbar: { show: false } },
    labels: data.labels,
    xaxis: isPie ? undefined : { categories: data.labels },
    legend: { position: 'bottom' },
  };
  const series = isPie
    ? data.datasets[0]?.data || []
    : data.datasets.map((d) => ({ name: d.label, data: d.data }));

  return <Chart options={options} series={series} type={widget.chart_type} height={300} />;
}

export default function ReportsPage() {
  const [widgets, setWidgets] = useState(null);
  const [from, setFrom] = useState('');
  const [to, setTo] = useState('');
  const [range, setRange] = useState({});

  useEffect(() => {
    api.getReportWidgets()
      .then((res) => setWidgets(res?.data || res || []))
      .catch(() => setWidgets([]));
  }, []);

  if (widgets === null) {
    return (
      <AuthLayout>
        <Loader title="Loading Reporting...." />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Overview</div>
          <h2 className="page-title">Reporting</h2>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          <div className="card mb-3">
            <div className="card-body">
              <div className="row g-2 align-items-end">
                <div className="col-auto">
                  <label className="form-label">Dari tanggal</label>
                  <input type="date" className="form-control" value={from} onChange={(e) => setFrom(e.target.value)} />
                </div>
                <div className="col-auto">
                  <label className="form-label">Sampai tanggal</label>
                  <input type="date" className="form-control" value={to} onChange={(e) => setTo(e.target.value)} />
                </div>
                <div className="col-auto">
                  <button type="button" className="btn btn-primary" onClick={() => setRange({ from, to })}>
                    Terapkan
                  </button>
                </div>
                <div className="col-auto">
                  <button type="button" className="btn btn-outline-secondary" onClick={() => { setFrom(''); setTo(''); setRange({}); }}>
                    Reset
                  </button>
                </div>
                <div className="col text-secondary small">
                  Filter berlaku per grafik: siswa per tanggal masuk, karyawan per tanggal masuk kerja,
                  pendaftar per tanggal daftar, notifikasi per tanggal kirim. Kosong = semua data
                  (pendaftar: 12 bulan terakhir).
                </div>
              </div>
            </div>
          </div>
          {widgets.length === 0 && (
            <div className="alert alert-info">
              Belum ada grafik yang ditampilkan untuk role Anda. Admin dapat mengaturnya
              di menu Kelola Grafik.
            </div>
          )}
          <div className="row">
            {widgets.map((widget) => (
              <div className="col-md-6 mb-3" key={widget.id}>
                <div className="card">
                  <div className="card-header">
                    <h3 className="card-title">{widget.title}</h3>
                  </div>
                  <div className="card-body">
                    <WidgetChart widget={widget} range={range} />
                  </div>
                </div>
              </div>
            ))}
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
