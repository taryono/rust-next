// Menu statis portal (siswa & orang tua), dipakai sebagai fallback
// bila tabel menus kosong/belum di-seed. Isinya hanya halaman yang
// benar-benar ada di portal; salinan menu bo sebelumnya membuat
// sidebar fallback penuh link mati ke halaman yang tidak ada di sini.
// Menu utama tetap dari database (seed context 'portal'/'global').
// Periksa cakupan: python3 scripts/check-menu-coverage.py
const treeMenuConfig = [
  {
    key: 'dashboard',
    label: 'Dashboard',
    href: '/dashboard',
    icon: 'ti ti-dashboard',
    menuContext: 'global',
  },
  {
    key: 'academic_years_portal',
    label: 'Tahun Ajaran',
    icon: 'ti ti-calendar-stats',
    menuContext: 'global',
    href: '/dashboard/academic_years',
  },
];
export default treeMenuConfig;
