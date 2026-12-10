import dynamic from 'next/dynamic';

const modalRegistry = {
    'edit-profile': dynamic(() => import('./EditProfileModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'delete-confirm': dynamic(() => import('./DeleteConfirmModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-member': dynamic(() => import('./AddMemberModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'update-password': dynamic(() => import('./UpdatePasswordModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-role': dynamic(() => import('./AddRoleModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-permission': dynamic(() => import('./AddPermissionModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-foundation': dynamic(() => import('./AddFoundationModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-foundation-type': dynamic(() => import('./AddFoundationTypeModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-teacher': dynamic(() => import('./AddTeacherModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-unit': dynamic(() => import('./AddUnitModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-unit-type': dynamic(() => import('./AddUnitTypeModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-academic-year': dynamic(() => import('./AddAcademicYearModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-class-level': dynamic(() => import('./AddClassLevelModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-menu': dynamic(() => import('./AddMenuModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-class': dynamic(() => import('./AddClassModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-department': dynamic(() => import('./AddDepartmentModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-position': dynamic(() => import('./AddPositionModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-semester': dynamic(() => import('./AddSemesterModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-setting': dynamic(() => import('./AddSettingModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
    'add-employee': dynamic(() => import('./AddEmployeeModal'), {
        ssr: false,
        loading: () => <div className="p-4 text-center">Loading...</div>,
    }),
};

export default modalRegistry;
