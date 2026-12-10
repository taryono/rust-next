'use client';

import { useEffect } from 'react';
import { useRouter } from 'next/navigation';
import useAuthStore from './authStore';

export function withAuth(Component) {
    return function ProtectedRoute(props) {
        const router = useRouter();
        const { isAuthenticated, isInitialized } = useAuthStore();

        useEffect(() => {
            if (isInitialized && !isAuthenticated) {
                router.replace('/login');
            }
        }, [isAuthenticated, isInitialized, router]);

        if (!isInitialized || !isAuthenticated) {
            return (
                <div className="min-h-screen flex items-center justify-center">
                    <div className="text-center">
                        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-500 mx-auto"></div>
                        <p className="mt-4 text-gray-600">Loading...</p>
                    </div>
                </div>
            );
        }

        return <Component {...props} />;
    };
}