// frontend/lib/api.js
import axios from 'axios';
import { cookies } from './cookies'; 

const API_URL = process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8080';

let isRefreshing = false;
let failedQueue = [];

// Store handleUnauthorized callback
let unauthorizedHandler = null;

export const setUnauthorizedHandler = (handler) => {
    unauthorizedHandler = handler;
};

const processQueue = (error, token = null) => {
    failedQueue.forEach(prom => {
        if (error) {
            prom.reject(error);
        } else {
            prom.resolve(token);
        }
    });
    failedQueue = [];
};

// Create axios instance
const axiosInstance = axios.create({
    baseURL: API_URL,
    withCredentials: true, // cookie refresh httpOnly ke /api/auth
    headers: {
        'Content-Type': 'application/json', // ← INI yang masalah
    },
});

// Request interceptor - add token to headers
// ini dimatiin karena Axios instance ini default set Content-Type: application/json untuk semua request. Jadi waktu createMultipart kirim FormData, axios malah override Content-Type-nya jadi application/json — bukan multipart/form-data. Itu yang bikin Actix nggak nemuin Content-Type yang bener.
// Fix-nya di request interceptor — kalau data-nya FormData, hapus Content-Type dan biarkan axios yang auto-set: 
// axiosInstance.interceptors.request.use(
//     (config) => {
//         const token = cookies.getAccessToken();
//         if (token) {
//             config.headers.Authorization = `Bearer ${token}`;
//         }
//         return config;
//     },
//     (error) => {
//         return Promise.reject(error);
//     }
// );

// Request interceptor - add token to headers
axiosInstance.interceptors.request.use(
    (config) => {
        const token = cookies.getAccessToken();
        if (token) {
            config.headers.Authorization = `Bearer ${token}`;
        }

        // Kalau data-nya FormData, hapus Content-Type
        // dan biarkan axios auto-set multipart/form-data + boundary
        if (config.data instanceof FormData) {
            delete config.headers['Content-Type'];
        }

        return config;
    },
    (error) => {
        return Promise.reject(error);
    }
);

// Response interceptor - handle token refresh
axiosInstance.interceptors.response.use(
    (response) => response.data,
    async (error) => {
        const originalRequest = error.config;

        // If error is 401 and we haven't tried to refresh yet
        if (error.response?.status === 401 && !originalRequest._retry) {
            
            // Check if this is a refresh token request that failed
            if (originalRequest.url?.includes('/auth/refresh')) {
                console.log('🚫 Refresh token expired - logging out...');
                
                // Clear tokens
                cookies.clearAll();
                
                // Call unauthorized handler
                if (unauthorizedHandler) {
                    unauthorizedHandler();
                } else if (typeof window !== 'undefined') {
                    window.location.href = '/login';
                }
                
                return Promise.reject(error);
            }

            if (isRefreshing) {
                // If already refreshing, queue this request
                return new Promise((resolve, reject) => {
                    failedQueue.push({ resolve, reject });
                })
                .then(token => {
                    originalRequest.headers.Authorization = `Bearer ${token}`;
                    return axiosInstance(originalRequest);
                })
                .catch(err => {
                    return Promise.reject(err);
                });
            }

            originalRequest._retry = true;
            isRefreshing = true;

            try {
                console.log('🔄 Refreshing token...');
                
                // Call refresh endpoint
                // Refresh token dari cookie httpOnly, bukan body.
                const response = await axios.post(
                    `${API_URL}/api/auth/refresh`,
                    {},
                    { withCredentials: true }
                );

                if (response.data.success && response.data.data) {
                    const { access_token } = response.data.data;

                    console.log('✅ Token refreshed successfully');

                    // Save new tokens
                    cookies.setTokens(access_token);

                    // Update authorization header
                    axiosInstance.defaults.headers.common['Authorization'] = `Bearer ${access_token}`;
                    originalRequest.headers.Authorization = `Bearer ${access_token}`;

                    // Process queued requests
                    processQueue(null, access_token);

                    // Retry original request
                    return axiosInstance(originalRequest);
                } else {
                    throw new Error('Invalid refresh response');
                }
            } catch (refreshError) {
                console.log('❌ Refresh token failed:', refreshError);
                
                processQueue(refreshError, null);

                // Refresh failed, clear tokens and redirect
                cookies.clearAll();
                
                if (unauthorizedHandler) {
                    unauthorizedHandler();
                } else if (typeof window !== 'undefined') {
                    window.location.href = '/login';
                }

                return Promise.reject(refreshError);
            } finally {
                isRefreshing = false;
            }
        }

        return Promise.reject(error);
    }
);


// Ambil SEMUA baris dari endpoint list berhalaman. Backend membatasi
// per_page maks 100 (utils/pagination.rs clamp 1..100), jadi satu request
// per_page=100 memotong data di atas 100 baris — katalog permission saja
// 176 kode. fetchPage menerima query string "?page=N&per_page=100".
// Menangani dua bentuk respons: envelope {data:{data,pagination}} dan
// PaginatedResponse polos {data,pagination}.
export const fetchAllPages = async (fetchPage) => {
    const all = [];
    let page = 1;
    for (;;) {
        const response = await fetchPage(`?page=${page}&per_page=100`);
        const body = response?.data && !Array.isArray(response.data) ? response.data : response;
        const rows = Array.isArray(body?.data) ? body.data : [];
        all.push(...rows);
        const totalPages = body?.pagination?.totalPages ?? body?.pagination?.total_pages;
        if (totalPages ? page >= totalPages : rows.length < 100) break;
        page += 1;
    }
    return all;
};

// API methods
export const api = {
    // Auth
    isOnline: () => axiosInstance.get('/health'),
    login: (data) => axiosInstance.post('/api/auth/login', data),
    register: (data) => axiosInstance.post('/api/auth/register', data),
    refresh: () => axiosInstance.post('/api/auth/refresh', {}),
    verifyEmail: (token) => axiosInstance.post('/api/auth/verify-email', { token }),
    resendVerification: (email) => axiosInstance.post('/api/auth/resend-verification', { email }),
    forgotPassword: (email) => axiosInstance.post('/api/auth/forgot-password', { email }),
    resetPassword: (token, password) => axiosInstance.post('/api/auth/reset-password', { token, password }),
    logout: () => axiosInstance.post('/api/auth/logout', {}),
    logoutAll: () => axiosInstance.post('/api/auth/logout-all', {}),
    getSessions: () => axiosInstance.get('/api/auth/sessions'),
    revokeSession: (sessionId) => axiosInstance.delete(`/api/auth/sessions/${sessionId}`),
    // Login-as lintas yayasan (system_owner / user yayasan 1):
    // { foundation_id: null = yayasan asal, 0 = semua, >0 = tujuan, role_id }
    loginAs: (data) => axiosInstance.post('/api/auth/login-as', data),
    getMenu: () => axiosInstance.get('/api/menus'),
    // Kelola Menu (admin): CRUD menu + pembatasan role/permission tampil.
    getMenus: (params = '') => axiosInstance.get(`/api/menus${params}`),
    getMenuById: (id) => axiosInstance.get(`/api/menus/${id}`),
    createMenu: (data) => axiosInstance.post('/api/menus', data),
    updateMenu: (id, data) => axiosInstance.put(`/api/menus/${id}`, data),
    deleteMenu: (id) => axiosInstance.delete(`/api/menus/${id}`),
    // Menu milik user yang sedang login, sudah terfilter role + permission
    // di backend (resolve_user_permissions saat login -> klaim JWT).
    // context = portal peminta: 'bo' | 'portal' | 'onboarding';
    // menu ber-context 'global'/kosong tampil di semua portal.
    getMyMenus: (context) =>
        axiosInstance.get('/api/menus/my-menus', { params: context ? { context } : {} }),
    // Users
    getUsers: (params = '') => axiosInstance.get(`/api/users${params}`),
    getUserById: (id) => axiosInstance.get(`/api/users/${id}`),
    getCurrentUser: () => axiosInstance.get('/api/users/me'), 
    updateCurrentUser: (data) => axiosInstance.put('/api/users/me', data),
    changePassword: (data) => axiosInstance.post('/api/users/change-password', data),
    deleteUser: (id) => axiosInstance.delete(`/api/users/${id}`),
    createUser: (data) => axiosInstance.post('/api/users/create', data),
    updateUser: (id, data) => axiosInstance.put(`/api/users/${id}/multipart`, data),
    createMultipart: (data) => axiosInstance.post('/api/users/multipart', data),

    // Foundations 
    getFoundations: (params = '') => axiosInstance.get(`/api/foundations${params}`),
    getFoundationById: (id) => axiosInstance.get(`/api/foundations/${id}`),
    createFoundation: (data) => axiosInstance.post('/api/foundations', data),
    updateFoundation: (id, data) => axiosInstance.put(`/api/foundations/${id}`, data),
    deleteFoundation: (id) => axiosInstance.delete(`/api/foundations/${id}`),

    // FoundationTypes 
    getFoundationTypes: (params = '') => axiosInstance.get(`/api/foundation_types${params}`),
    getFoundationTypeById: (id) => axiosInstance.get(`/api/foundation_types/${id}`),
    createFoundationType: (data) => axiosInstance.post('/api/foundation_types', data),
    updateFoundationType: (id, data) => axiosInstance.put(`/api/foundation_types/${id}`, data),
    deleteFoundationType: (id) => axiosInstance.delete(`/api/foundation_types/${id}`),


    // Departments 
    getDepartments: (params = '') => axiosInstance.get(`/api/departments${params}`),
    getDepartmentById: (id) => axiosInstance.get(`/api/departments/${id}`),
    createDepartment: (data) => axiosInstance.post('/api/departments', data),
    updateDepartment: (id, data) => axiosInstance.put(`/api/departments/${id}`, data),
    deleteDepartment: (id) => axiosInstance.delete(`/api/departments/${id}`),

    // Units
    getUnits: (params = '') => axiosInstance.get(`/api/units${params}`),
    getUnitOptions: () => axiosInstance.get(`/api/units/options`),  // hapus params, tidak dipakai
    getUnitById: (id) => axiosInstance.get(`/api/units/${id}`),     // unit → units
    createUnit: (data) => axiosInstance.post('/api/units', data),   // unit → units
    updateUnit: (id, data) => axiosInstance.put(`/api/units/${id}`, data),  // unit → units
    deleteUnit: (id) => axiosInstance.delete(`/api/units/${id}`),   // unit → units

    // UnitTypes 
    getUnitTypes: (params = '') => axiosInstance.get(`/api/unit-types${params}`),
    getUnitTypeById: (id) => axiosInstance.get(`/api/unit-types/${id}`),
    createUnitType: (data) => axiosInstance.post('/api/unit-types', data),
    updateUnitType: (id, data) => axiosInstance.put(`/api/unit-types/${id}`, data),
    deleteUnitType: (id) => axiosInstance.delete(`/api/unit-types/${id}`),

     // Employees 
    getEmployees: (params = '') => axiosInstance.get(`/api/employees${params}`),
    getEmployeeById: (id) => axiosInstance.get(`/api/employees/${id}`),
    createEmployee: (data) => axiosInstance.post('/api/employees', data),
    updateEmployee: (id, data) => axiosInstance.put(`/api/employees/${id}`, data),
    deleteEmployee: (id) => axiosInstance.delete(`/api/employees/${id}`),

     // Teachers 
    getTeachers: () => axiosInstance.get('/api/teachers'),
    getTeacherById: (id) => axiosInstance.get(`/api/teachers/${id}`),
    createTeacher: (data) => axiosInstance.post('/api/teachers', data),
    updateTeacher: (id, data) => axiosInstance.put(`/api/teachers/${id}`, data),
    deleteTeacher: (id) => axiosInstance.delete(`/api/teachers/${id}`),

     // TeacherAvailibilities
    getTeacherAvailibilities: () => axiosInstance.get('/api/teacher-availibilities'),
    getTeacherAvailibilityById: (id) => axiosInstance.get(`/api/teacher-availibility/${id}`),
    createTeacherAvailibility: (data) => axiosInstance.post('/api/teacher-availibility', data),
    updateTeacherAvailibility: (id, data) => axiosInstance.put(`/api/teacher-availibility/${id}`, data),
    deleteTeacherAvailibility: (id) => axiosInstance.delete(`/api/teacher-availibility/${id}`),

     // Students 
    getStudents: (params = '') => axiosInstance.get(`/api/students${params}`),
    // Notifikasi: email Mandrill & WhatsApp Meta/MessageBird
    getNotificationStatus: () => axiosInstance.get('/api/notifications/status'),
    sendEmail: (data) => axiosInstance.post('/api/notifications/email', data),
    sendWhatsApp: (data) => axiosInstance.post('/api/notifications/whatsapp', data),
    getNotificationLogs: (params = '') => axiosInstance.get(`/api/notifications/logs${params}`),
    getNotificationTemplates: (params = '') => axiosInstance.get(`/api/notifications/templates${params}`),
    createNotificationTemplate: (data) => axiosInstance.post('/api/notifications/templates', data),
    updateNotificationTemplate: (id, data) => axiosInstance.put(`/api/notifications/templates/${id}`, data),
    deleteNotificationTemplate: (id) => axiosInstance.delete(`/api/notifications/templates/${id}`),
    sendNotificationTemplate: (data) => axiosInstance.post('/api/notifications/send-template', data),
    getNotificationTypeSettings: () => axiosInstance.get('/api/notifications/type-settings'),
    saveNotificationTypeSetting: (data) => axiosInstance.post('/api/notifications/type-settings', data),
    // Reporting grafik + kalender event
    getReportWidgets: () => axiosInstance.get('/api/reports/widgets'),
    getReportWidgetsManage: () => axiosInstance.get('/api/reports/widgets/manage'),
    createReportWidget: (data) => axiosInstance.post('/api/reports/widgets', data),
    updateReportWidget: (id, data) => axiosInstance.put(`/api/reports/widgets/${id}`, data),
    deleteReportWidget: (id) => axiosInstance.delete(`/api/reports/widgets/${id}`),
    getReportData: (key, params) => axiosInstance.get(`/api/reports/data/${key}`, { params }),
    getCalendarEvents: (params = '') => axiosInstance.get(`/api/calendar/events${params}`),
    createCalendarEvent: (data) => axiosInstance.post('/api/calendar/events', data),
    updateCalendarEvent: (id, data) => axiosInstance.put(`/api/calendar/events/${id}`, data),
    deleteCalendarEvent: (id) => axiosInstance.delete(`/api/calendar/events/${id}`),
    getStudentById: (id) => axiosInstance.get(`/api/students/${id}`),
    createStudent: (data) => axiosInstance.post('/api/students', data),
    updateStudent: (id, data) => axiosInstance.put(`/api/students/${id}`, data),
    deleteStudent: (id) => axiosInstance.delete(`/api/students/${id}`),

     // Roles 
    getRoles: (params = '') => axiosInstance.get(`/api/roles${params}`),
    getRoleById: (id) => axiosInstance.get(`/api/roles/${id}`),
    createRole: (data) => axiosInstance.post('/api/roles', data),
    updateRole: (id, data) => axiosInstance.put(`/api/roles/${id}`, data),
    deleteRole: (id) => axiosInstance.delete(`/api/roles/${id}`),
    // Penugasan permission ke role (halaman Role Permissions)
    getRolePermissions: (roleId) => axiosInstance.get(`/api/roles/${roleId}/permissions`),
    updateRolePermissions: (roleId, permissionIds) =>
        axiosInstance.put(`/api/roles/${roleId}/permissions`, { permission_ids: permissionIds }),

     // Permissions 
    getPermissions: (params = '') => axiosInstance.get(`/api/permissions${params}`),
    getPermissionById: (id) => axiosInstance.get(`/api/permissions/${id}`),
    createPermission: (data) => axiosInstance.post('/api/permissions', data),
    updatePermission: (id, data) => axiosInstance.put(`/api/permissions/${id}`, data),
    deletePermission: (id) => axiosInstance.delete(`/api/permissions/${id}`),

    getPositions: (params = '') => axiosInstance.get(`/api/positions${params}`),
    getPositionById: (id) => axiosInstance.get(`/api/positions/${id}`),
    createPosition: (data) => axiosInstance.post('/api/positions', data),
    updatePosition: (id, data) => axiosInstance.put(`/api/positions/${id}`, data),
    deletePosition: (id) => axiosInstance.delete(`/api/positions/${id}`),

     // Rooms 
    getRooms: () => axiosInstance.get('/api/rooms'),
    getRoomById: (id) => axiosInstance.get(`/api/rooms/${id}`),
    createRoom: (data) => axiosInstance.post('/api/rooms', data),
    updateRoom: (id, data) => axiosInstance.put(`/api/rooms/${id}`, data),
    deleteRoom: (id) => axiosInstance.delete(`/api/rooms/${id}`),

     // Subjects 
    getSubjects: () => axiosInstance.get('/api/subjects'),
    getSubjectById: (id) => axiosInstance.get(`/api/subjects/${id}`),
    createSubject: (data) => axiosInstance.post('/api/subjects', data),
    updateSubject: (id, data) => axiosInstance.put(`/api/subjects/${id}`, data),
    deleteSubject: (id) => axiosInstance.delete(`/api/subjects/${id}`),

     // AcademicYears 
    getAcademicYears: (params = '') => axiosInstance.get(`/api/academic_years${params}`),
    getAcademicYearById: (id) => axiosInstance.get(`/api/academic_years/${id}`),
    createAcademicYear: (data) => axiosInstance.post('/api/academic_years', data),
    updateAcademicYear: (id, data) => axiosInstance.put(`/api/academic_years/${id}`, data),
    deleteAcademicYear: (id) => axiosInstance.delete(`/api/academic_years/${id}`),

     // Semesters 
    getSemesters: () => axiosInstance.get('/api/semesters'),
    getSemesterById: (id) => axiosInstance.get(`/api/semesters/${id}`),
    createSemester: (data) => axiosInstance.post('/api/semesters', data),
    updateSemester: (id, data) => axiosInstance.put(`/api/semesters/${id}`, data),
    deleteSemester: (id) => axiosInstance.delete(`/api/semesters/${id}`),

     // Levels 
    getLevels: () => axiosInstance.get('/api/levels'),
    getLevelById: (id) => axiosInstance.get(`/api/level/${id}`),
    createLevel: (data) => axiosInstance.post('/api/level', data),
    updateLevel: (id, data) => axiosInstance.put(`/api/level/${id}`, data),
    deleteLevel: (id) => axiosInstance.delete(`/api/level/${id}`),

     // ClassLevels 
    getClassLevels: (params = '') => axiosInstance.get(`/api/class_levels${params}`),
    getClassLevelById: (id) => axiosInstance.get(`/api/class_levels/${id}`),
    createClassLevel: (data) => axiosInstance.post('/api/class_levels', data),
    updateClassLevel: (id, data) => axiosInstance.put(`/api/class_levels/${id}`, data),
    deleteClassLevel: (id) => axiosInstance.delete(`/api/class_levels/${id}`),


     // ClassSchedules 
    getClassSchedules: () => axiosInstance.get('/api/class-schedules'),
    getClassScheduleById: (id) => axiosInstance.get(`/api/class-schedule/${id}`),
    createClassSchedule: (data) => axiosInstance.post('/api/class-schedule', data),
    updateClassSchedule: (id, data) => axiosInstance.put(`/api/class-schedule/${id}`, data),
    deleteClassSchedule: (id) => axiosInstance.delete(`/api/class-schedule/${id}`),

     // ClassSubjects 
    getClassSubjects: () => axiosInstance.get('/api/class-subjects'),
    getClassSubjectById: (id) => axiosInstance.get(`/api/class-subject/${id}`),
    createClassSubject: (data) => axiosInstance.post('/api/class-subject', data),
    updateClassSubject: (id, data) => axiosInstance.put(`/api/class-subject/${id}`, data),
    deleteClassSubject: (id) => axiosInstance.delete(`/api/class-subject/${id}`),

     // Classs 
    getClasss: () => axiosInstance.get('/api/classes'),
    getClassById: (id) => axiosInstance.get(`/api/classes/${id}`),
    getClasses: (params = '') => axiosInstance.get(`/api/classes${params}`),
    createClass: (data) => axiosInstance.post('/api/classes', data),
    updateClass: (id, data) => axiosInstance.put(`/api/classes/${id}`, data),
    deleteClass: (id) => axiosInstance.delete(`/api/classes/${id}`),

     // ReportCards 
    getReportCards: () => axiosInstance.get('/api/report-cards'),
    getReportCardById: (id) => axiosInstance.get(`/api/report-card/${id}`),
    createReportCard: (data) => axiosInstance.post('/api/report-card', data),
    updateReportCard: (id, data) => axiosInstance.put(`/api/report-card/${id}`, data),
    deleteReportCard: (id) => axiosInstance.delete(`/api/report-card/${id}`),

     // TimeSlots 
    getTimeSlots: () => axiosInstance.get('/api/time-slots'),
    getTimeSlotById: (id) => axiosInstance.get(`/api/time-slot/${id}`),
    createTimeSlot: (data) => axiosInstance.post('/api/time-slot', data),
    updateTimeSlot: (id, data) => axiosInstance.put(`/api/time-slot/${id}`, data),
    deleteTimeSlot: (id) => axiosInstance.delete(`/api/time-slot/${id}`),

     // StudentEnrollments 
    getStudentEnrollments: () => axiosInstance.get('/api/student-enrollments'),
    getStudentEnrollmentById: (id) => axiosInstance.get(`/api/student-enrollment/${id}`),
    createStudentEnrollment: (data) => axiosInstance.post('/api/student-enrollment', data),
    updateStudentEnrollment: (id, data) => axiosInstance.put(`/api/student-enrollment/${id}`, data),
    deleteStudentEnrollment: (id) => axiosInstance.delete(`/api/student-enrollment/${id}`),

     // SubjectPreferences 
    getSubjectPreferences: () => axiosInstance.get('/api/subject-preferences'),
    getSubjectPreferenceById: (id) => axiosInstance.get(`/api/subject-preference/${id}`),
    createSubjectPreference: (data) => axiosInstance.post('/api/subject-preference', data),
    updateSubjectPreference: (id, data) => axiosInstance.put(`/api/subject-preference/${id}`, data),
    deleteSubjectPreference: (id) => axiosInstance.delete(`/api/subject-preference/${id}`),

     // SubjectRoomRequirements 
    getSubjectRoomRequirements: () => axiosInstance.get('/api/subject-room-requirements'),
    getSubjectRoomRequirementById: (id) => axiosInstance.get(`/api/subject-room-requirement/${id}`),
    createSubjectRoomRequirement: (data) => axiosInstance.post('/api/subject-room-requirement', data),
    updateSubjectRoomRequirement: (id, data) => axiosInstance.put(`/api/subject-room-requirement/${id}`, data),
    deleteSubjectRoomRequirement: (id) => axiosInstance.delete(`/api/subject-room-requirement/${id}`),

    // Attendances 
    getAttendances: () => axiosInstance.get('/api/attendances'),
    getAttendanceById: (id) => axiosInstance.get(`/api/attendances/${id}`),
    createAttendance: (data) => axiosInstance.post('/api/attendances', data),
    updateAttendance: (id, data) => axiosInstance.put(`/api/attendances/${id}`, data),
    deleteAttendance: (id) => axiosInstance.delete(`/api/attendances/${id}`),

    // Settings 
    getSettings: (params = '') => axiosInstance.get(`/api/settings${params}`),
    getSettingById: (id) => axiosInstance.get(`/api/settings/${id}`),
    createSetting: (data) => axiosInstance.post('/api/settings', data),
    updateSetting: (id, data) => axiosInstance.put(`/api/settings/${id}`, data),
    deleteSetting: (id) => axiosInstance.delete(`/api/settings/${id}`),
};

export default axiosInstance;