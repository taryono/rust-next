// frontend/config/menu.js
const treeMenuConfig = [
  {
    key: 'dashboard',
    label: 'Dashboard',
    href: '/dashboard',
    icon: 'ti ti-dashboard',
    menuContext: 'global',
  },

  // Manajemen semua yayasan (hanya system_owner)
  {
    key: 'foundations',
    label: 'Foundations',
    icon: 'ti ti-building',
    menuContext: 'system_owner',
    children: [
      { key: 'foundation_list', label: 'All Foundations', href: '/dashboard/foundations', icon: 'ti ti-list' },
      { key: 'units', label: 'Unit', href: '/dashboard/units', icon: 'ti ti-building-community' },
      { key: 'unit_types', label: 'Tipe Unit', href: '/dashboard/unit_types', icon: 'ti ti-building-community' },
    ]
  },

  // Auth & Access Control
  {
    key: 'auth',
    label: 'Authentications',
    icon: 'ti ti-users',
    menuContext: 'system_owner',
    children: [
      { key: 'user', label: 'User', href: '/dashboard/users', icon: 'ti ti-list' },
      { key: 'role', label: 'Role', href: '/dashboard/roles', icon: 'ti ti-shield' },
      { key: 'permission', label: 'Permission', href: '/dashboard/permissions', icon: 'ti ti-key' },
      { key: 'role_permission', label: 'Role Permissions', href: '/dashboard/role-permissions', icon: 'ti ti-link' },
      { key: 'menus', label: 'Kelola Menu', href: '/dashboard/menus', icon: 'ti ti-menu-2' },
    ]
  },

  // HR - dibedakan karyawan yayasan vs guru
  {
    key: 'hr',
    label: 'HR',
    icon: 'ti ti-package',
    menuContext: 'system_owner',
    children: [
      { key: 'position', label: 'Jabatan', href: '/dashboard/positions', icon: 'ti ti-list' },
      {
        key: 'foundation_employee',
        label: 'Karyawan Yayasan',
        icon: 'ti ti-users',
        children: [
          { key: 'permanent',icon: 'ti ti-package', label: 'Permanent', href: '/dashboard/employees/permanent' },
          { key: 'contract',icon: 'ti ti-package', label: 'Contract', href: '/dashboard/employees/contract' },
          { key: 'honorary',icon: 'ti ti-package', label: 'Honorer', href: '/dashboard/employees/honorary' },
        ]
      },
      {
        key: 'teacher',
        label: 'Guru (Per Unit)',
        icon: 'ti ti-school',
        children: [
          // ini idealnya dinamis dari API berdasarkan unit yang ada
          { key: 'teacher_list',icon: 'ti ti-package', label: 'All Teachers', href: '/dashboard/teachers' },
        ]
      }
    ]
  },

  {
    key: 'students',
    label: 'Siswa',
    icon: 'ti ti-users',
    menuContext: 'system_owner',
    href: '/dashboard/students',
  },
  {
    key: 'classes',
    label: 'Kelas',
    icon: 'ti ti-school',
    menuContext: 'system_owner',
    href: '/dashboard/classes',
  },
  {
    key: 'semesters',
    label: 'Semester',
    icon: 'ti ti-calendar',
    menuContext: 'system_owner',
    href: '/dashboard/semesters',
  },
  {
    key: 'employees',
    label: 'Karyawan',
    icon: 'ti ti-id-badge',
    menuContext: 'system_owner',
    href: '/dashboard/employees',
  },
  {
    key: 'departments',
    label: 'Departments',
    icon: 'ti ti-package',
    menuContext: 'system_owner',
    href: '/dashboard/departments',
  },
  {
    key: 'foundation_types',
    label: 'Tipe Yayasan',
    icon: 'ti ti-package',
    menuContext: 'system_owner',
    href: '/dashboard/foundation_types',
  },

  {
    key: 'setting',
    label: 'Settings',
    href: '/dashboard/settings',
    icon: 'ti ti-settings',
    menuContext: 'system_owner',
  },
  {
    key: 'notifications',
    label: 'Notifikasi',
    icon: 'ti ti-bell',
    menuContext: 'system_owner',
    children: [
      { key: 'send_email', label: 'Kirim Email', icon: 'ti ti-mail', href: '/dashboard/notifications/email' },
      { key: 'send_whatsapp', label: 'Kirim WhatsApp', icon: 'ti ti-brand-whatsapp', href: '/dashboard/notifications/whatsapp' },
      { key: 'notification_logs', label: 'Log Pengiriman', icon: 'ti ti-list-details', href: '/dashboard/notifications/logs' },
      { key: 'notification_templates', label: 'Template Notifikasi', icon: 'ti ti-template', href: '/dashboard/notifications/templates' },
      { key: 'notification_type_settings', label: 'Kelola Jenis Pengiriman', icon: 'ti ti-adjustments', href: '/dashboard/notifications/type-settings' },
    ],
  },
  {
    key: 'reports',
    label: 'Reporting',
    icon: 'ti ti-chart-bar',
    menuContext: 'system_owner',
    href: '/dashboard/reports',
  },
  {
    key: 'report_widgets',
    label: 'Kelola Grafik',
    icon: 'ti ti-adjustments-horizontal',
    menuContext: 'system_owner',
    href: '/dashboard/reports/widgets',
  },
  {
    key: 'calendar',
    label: 'Kalender Event',
    icon: 'ti ti-calendar-event',
    menuContext: 'system_owner',
    href: '/dashboard/calendar',
  }
,
  {
    key: 'academic_years',
    label: 'Tahun Ajaran',
    icon: 'ti ti-calendar-stats',
    menuContext: 'system_owner',
    href: '/dashboard/academic_years',
  },
  {
    key: 'class_levels',
    label: 'Jenjang Kelas',
    icon: 'ti ti-layers',
    menuContext: 'system_owner',
    href: '/dashboard/class_levels',
  }
];
export default treeMenuConfig;