'use client';

import AuthLayout from '@/components/layout/AuthLayout';
import { api } from '@/lib/api';
import { usePagination } from '@/hooks/usePagination';
import Pagination from '@/components/common/Pagination';
import Loader from '@/components/ui/Loader';
import CardHeader from '@/components/ui/CardHeader';
import TableFilters from '@/components/ui/TableFilters';
import ColumnFilterRow from '@/components/ui/ColumnFilterRow';

export default function NotificationLogsPage() {
  const {
    data: logs,
    loading,
    pagination,
    filters,
    goToPage,
    changePerPage,
    updateFilters,
  } = usePagination(api.getNotificationLogs);

  if (loading && logs.length === 0) {
    return (
      <AuthLayout>
        <Loader title="Loading Log Pengiriman...." />
      </AuthLayout>
    );
  }

  return (
    <AuthLayout>
      <div className="page">
        <div className="page-wrapper">
          <div className="page-header d-print-none">
            <div className="container-xl">
              <div className="page-pretitle">Notifikasi</div>
              <h2 className="page-title">Log Pengiriman</h2>
            </div>
          </div>
          <div className="page-body">
            <div className="container-xl">
              <div className="card">
                <CardHeader title="Riwayat Email & WhatsApp" />
                <TableFilters
                  perPage={pagination.perPage}
                  onPerPageChange={changePerPage}
                  searchValue={filters.search || ''}
                  onSearchChange={(value) => updateFilters({ search: value })}
                  searchPlaceholder="Search log..."
                />
                <div className="table-responsive">
                  <table className="table table-vcenter card-table table-striped">
                    <thead>
                      <tr>
                        <th className="w-1">No</th>
                        <th>Channel</th>
                        <th>Provider</th>
                        <th>Tujuan</th>
                        <th>Subjek / Pesan</th>
                        <th>Status</th>
                        <th>Waktu</th>
                      </tr>
                      <ColumnFilterRow
                        leadingEmpty={1}
                        columns={[
                          {
                            key: 'channel', label: 'Channel', type: 'select',
                            options: [
                              { id: 'email', name: 'Email' },
                              { id: 'whatsapp', name: 'WhatsApp' },
                            ],
                          },
                          {
                            key: 'provider', label: 'Provider', type: 'select',
                            options: [
                              { id: 'mandrill', name: 'Mandrill' },
                              { id: 'meta', name: 'Meta' },
                              { id: 'messagebird', name: 'MessageBird' },
                            ],
                          },
                          { key: 'recipient', label: 'Tujuan', type: 'text' },
                          { key: 'subject', label: 'Subjek', type: 'text' },
                          {
                            key: 'status', label: 'Status', type: 'select',
                            options: [
                              { id: 'sent', name: 'Terkirim' },
                              { id: 'failed', name: 'Gagal' },
                            ],
                          },
                          { key: 'created_at', label: 'Waktu', type: 'date' },
                        ]}
                        onSearch={(filters) => updateFilters(filters)} trailingEmpty={2}
                      />
                    </thead>
                    <tbody>
                      {logs.map((log, index) => (
                        <tr key={log.id}>
                          <td className="text-secondary">
                            {(pagination.page - 1) * pagination.perPage + index + 1}
                          </td>
                          <td>{log.channel === 'email' ? 'Email' : 'WhatsApp'}</td>
                          <td>{log.provider}</td>
                          <td>{log.recipient}</td>
                          <td>
                            <div className="font-weight-medium">{log.subject || '-'}</div>
                            <div className="text-secondary text-truncate" style={{ maxWidth: 320 }}>
                              {log.message}
                            </div>
                          </td>
                          <td>
                            <span className={`badge ${log.status === 'sent' ? 'bg-green-lt' : log.status === 'skipped' ? 'bg-yellow-lt' : 'bg-red-lt'}`}>
                              {log.status === 'sent' ? 'Terkirim' : log.status === 'skipped' ? 'Dilewati' : 'Gagal'}
                            </span>
                          </td>
                          <td>{new Date(log.created_at).toLocaleString('id-ID')}</td>
                        </tr>
                      ))}
                      {logs.length === 0 && (
                        <tr>
                          <td colSpan={7} className="text-center text-secondary">
                            Belum ada pengiriman
                          </td>
                        </tr>
                      )}
                    </tbody>
                  </table>
                </div>
                <Pagination
                  currentPage={pagination.page}
                  totalPages={pagination.totalPages}
                  onPageChange={goToPage}
                />
              </div>
            </div>
          </div>
        </div>
      </div>
    </AuthLayout>
  );
}
