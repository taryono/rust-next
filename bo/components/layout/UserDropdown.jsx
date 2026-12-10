'use client';

import { useAuth } from '@/contexts/AuthContext';
import { useRouter } from 'next/navigation';
import useModalStore from '@/store/modalStore';
import { useState, useEffect } from 'react';

export default function UserDropdown() {
  const { user, logout } = useAuth();
  const router = useRouter();

  const handleLogout = () => {
    logout();
    router.replace('/login');
  };
  const { openModal } = useModalStore();
  const [isMobile, setIsMobile] = useState(false);

  useEffect(() => {
    const checkMobile = () => {
      setIsMobile(window.innerWidth < 768);
    };

    checkMobile();
    window.addEventListener('resize', checkMobile);
    return () => window.removeEventListener('resize', checkMobile);
  }, []);

  // Render null di JSX instead of early return
  return user ? (
    <div className="dropdown dropdown-account">
      <button
        className="btn btn-dark dropdown-toggle"
        data-bs-toggle="dropdown"
        aria-expanded="false"
      > 
        {!isMobile && (
          <span className='me-2'>{user.name}</span>
        )}
        <i className="bi bi-person-circle me-2"></i>
      </button>

      <ul className="dropdown-menu dropdown-menu-end">
        <li className="dropdown-item text-muted">
          Login as <strong>{user.name}</strong>          
        </li>
        <li><hr className="dropdown-divider" /></li> 
        <li>
          <button className="dropdown-item" onClick={() => openModal('update-password', user)}>
            Reset Password
          </button>
        </li>
        <li><hr className="dropdown-divider" /></li>
        <li>
          <button className="dropdown-item text-danger" onClick={handleLogout}>
            Logout
          </button>
        </li>
      </ul>
    </div>
  ) : null;
}