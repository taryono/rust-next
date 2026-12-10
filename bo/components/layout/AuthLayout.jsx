'use client';
 
import clsx from 'clsx';
import Navbar from './Navbar';
// import Sidebar from './Sidebar';
import SidebarTree from './SidebarTree';
import useUIStore from '@/store/uiStore';
import useAuthStore from '@/store/authStore';
import { useEffect } from 'react';
import { useRouter, usePathname } from 'next/navigation'; 


export default function AuthLayout({ children }) {
  const { sidebarCollapsed } = useUIStore();
  const router = useRouter();
  const isAuthenticated = useAuthStore((state) => state.isAuthenticated);
  const isInitialized = useAuthStore((state) => state.isInitialized);
  const menus = useAuthStore((state) => state.menus);
  const pathname = usePathname();

  // Tanpa guard ini, logout hanya membersihkan state dan user tetap
  // berada di halaman dashboard sampai reload manual.
  useEffect(() => {
    if (isInitialized && !isAuthenticated) {
      router.replace('/login');
    }
  }, [isInitialized, isAuthenticated, router]);

  // Guard halaman berdasarkan menu terfilter role/permission:
  // halaman yang menunya tidak tampil untuk role ini tidak boleh
  // dibuka langsung lewat URL. Dashboard & profil selalu boleh.
  useEffect(() => {
    if (!isInitialized || !isAuthenticated || !pathname) return;
    if (!Array.isArray(menus) || menus.length === 0) return;
    if (pathname === '/dashboard' || pathname.startsWith('/dashboard/profile')) return;
    const allowedHrefs = [];
    const collect = (items) => {
      items.forEach((item) => {
        if (item.href) allowedHrefs.push(item.href);
        if (item.children?.length) collect(item.children);
      });
    };
    collect(menus);
    const allowed = allowedHrefs.some(
      // '/dashboard' hanya cocok persis, bukan prefix semua halaman.
      (href) =>
        pathname === href ||
        (href !== '/dashboard' && pathname.startsWith(`${href}/`))
    );
    if (!allowed) {
      router.replace('/dashboard');
    }
  }, [isInitialized, isAuthenticated, menus, pathname, router]);
  
  return (
    <>
      <Navbar />
      <div className="layout-container">
        <SidebarTree />
        <main className={clsx('main-content', sidebarCollapsed && 'collapsed')}>
          {children}
        </main>
      </div>
    </>
  );
}