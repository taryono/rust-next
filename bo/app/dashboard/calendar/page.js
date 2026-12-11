'use client';

import { useEffect, useRef, useState } from 'react';
import FullCalendar from '@fullcalendar/react';
import dayGridPlugin from '@fullcalendar/react/daygrid';
import timeGridPlugin from '@fullcalendar/react/timegrid';
import listPlugin from '@fullcalendar/react/list';
import interactionPlugin from '@fullcalendar/react/interaction';
import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { alertError, alertConfirm, alertSuccess } from '@/lib/alert';

const EMPTY = {
  title: '', description: '', start_at: '', end_at: '',
  all_day: true, category: 'kegiatan',
};

export default function CalendarPage() {
  const calendarRef = useRef(null);
  const [form, setForm] = useState(null);
  const [mounted, setMounted] = useState(false);
  useEffect(() => setMounted(true), []);

  const set = (key) => (e) =>
    setForm((f) => ({ ...f, [key]: e.target.type === 'checkbox' ? e.target.checked : e.target.value }));

  const refetch = () => calendarRef.current?.getApi().refetchEvents();

  const fetchEvents = async (info, success, failure) => {
    try {
      const res = await api.getCalendarEvents(
        `?start=${encodeURIComponent(info.startStr)}&end=${encodeURIComponent(info.endStr)}`
      );
      success(Array.isArray(res) ? res : res?.data || []);
    } catch (err) {
      failure(err);
    }
  };

  const handleDateClick = (info) => {
    setForm({ ...EMPTY, start_at: info.dateStr.slice(0, 10) });
  };

  const handleEventClick = (info) => {
    const event = info.event;
    setForm({
      id: event.id,
      title: event.title,
      description: event.extendedProps.description || '',
      start_at: event.allDay ? event.startStr.slice(0, 10) : event.startStr.slice(0, 16),
      end_at: event.endStr ? event.endStr.slice(0, event.allDay ? 10 : 16) : '',
      all_day: event.allDay,
      category: event.extendedProps.category || 'kegiatan',
    });
  };

  const handleSave = async (e) => {
    e.preventDefault();
    try {
      const payload = { ...form, end_at: form.end_at || null };
      if (form.id) {
        await api.updateCalendarEvent(form.id, payload);
        alertSuccess('Event diperbarui');
      } else {
        await api.createCalendarEvent(payload);
        alertSuccess('Event dibuat');
      }
      setForm(null);
      refetch();
    } catch (err) {
      alertError(err.response?.data?.error || err.response?.data?.message || 'Gagal menyimpan event');
    }
  };

  const handleDelete = async () => {
    const confirmed = await alertConfirm(`Hapus event "${form.title}"?`, '');
    if (!confirmed) return;
    try {
      await api.deleteCalendarEvent(form.id);
      alertSuccess('Event dihapus');
      setForm(null);
      refetch();
    } catch (err) {
      alertError(err.response?.data?.error || 'Gagal menghapus event');
    }
  };

  return (
    <AuthLayout>
      <div className="page-header d-print-none">
        <div className="container-xl">
          <div className="page-pretitle">Overview</div>
          <h2 className="page-title">Kalender Event</h2>
          <div className="text-secondary">
            Jadwal kegiatan tahunan sekolah. Klik tanggal untuk tambah event, klik event untuk edit.
          </div>
        </div>
      </div>
      <div className="page-body">
        <div className="container-xl">
          {form && (
            <div className="card mb-3">
              <div className="card-body">
                <form onSubmit={handleSave}>
                  <div className="row">
                    <div className="col-md-6 mb-3">
                      <label className="form-label">Judul Event</label>
                      <input className="form-control" required value={form.title} onChange={set('title')} />
                    </div>
                    <div className="col-md-3 mb-3">
                      <label className="form-label">Kategori</label>
                      <select className="form-select" value={form.category} onChange={set('category')}>
                        <option value="kegiatan">Kegiatan</option>
                        <option value="libur">Libur</option>
                        <option value="ujian">Ujian</option>
                        <option value="rapat">Rapat</option>
                        <option value="lainnya">Lainnya</option>
                      </select>
                    </div>
                    <div className="col-md-3 mb-3">
                      <label className="form-label d-block">Sepanjang Hari</label>
                      <label className="form-check form-switch">
                        <input type="checkbox" className="form-check-input" checked={!!form.all_day} onChange={set('all_day')} />
                      </label>
                    </div>
                  </div>
                  <div className="row">
                    <div className="col-md-4 mb-3">
                      <label className="form-label">Mulai</label>
                      <input type={form.all_day ? 'date' : 'datetime-local'} className="form-control" required value={form.start_at} onChange={set('start_at')} />
                    </div>
                    <div className="col-md-4 mb-3">
                      <label className="form-label">Selesai</label>
                      <input type={form.all_day ? 'date' : 'datetime-local'} className="form-control" value={form.end_at || ''} onChange={set('end_at')} />
                    </div>
                    <div className="col-md-4 mb-3">
                      <label className="form-label">Deskripsi</label>
                      <input className="form-control" value={form.description || ''} onChange={set('description')} />
                    </div>
                  </div>
                  <div className="d-flex gap-2">
                    <button type="submit" className="btn btn-primary">Simpan Event</button>
                    {form.id && (
                      <button type="button" className="btn btn-outline-danger" onClick={handleDelete}>Hapus</button>
                    )}
                    <button type="button" className="btn" onClick={() => setForm(null)}>Batal</button>
                  </div>
                </form>
              </div>
            </div>
          )}
          <div className="card">
            <div className="card-body">
              {mounted && <FullCalendar
                ref={calendarRef}
                plugins={[dayGridPlugin, timeGridPlugin, listPlugin, interactionPlugin]}
                initialView="dayGridMonth"
                locale="id"
                headerToolbar={{
                  left: 'prev,next today',
                  center: 'title',
                  right: 'dayGridMonth,timeGridWeek,listYear',
                }}
                buttonText={{ today: 'Hari Ini', month: 'Bulan', week: 'Minggu', list: 'Daftar' }}
                events={fetchEvents}
                dateClick={handleDateClick}
                eventClick={handleEventClick}
                height="auto"
              />}
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
