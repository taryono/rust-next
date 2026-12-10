'use client';
 
import clsx from 'clsx';
import Navbar from './Navbar';
// import Sidebar from './Sidebar';
import SidebarTree from './SidebarTree';
import useUIStore from '@/store/uiStore';
import useAuthStore from '@/store/authStore';
import { useEffect } from 'react';
import { useRouter } from 'next/navigation'; 


export default function AuthLayout({ children }) {
  const { sidebarCollapsed } = useUIStore();
  const router = useRouter();
  const isAuthenticated = useAuthStore((state) => state.isAuthenticated);
  const isInitialized = useAuthStore((state) => state.isInitialized);

  // Tanpa guard ini, logout hanya membersihkan state dan user tetap
  // berada di halaman dashboard sampai reload manual.
  useEffect(() => {
    if (isInitialized && !isAuthenticated) {
      router.replace('/login');
    }
  }, [isInitialized, isAuthenticated, router]);
  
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