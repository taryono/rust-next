/** @type {import('next').NextConfig} */
const nextConfig = {
  /* config options here */
  reactStrictMode: false,
  // Package bersama di ../../packages dikompilasi langsung dari source
  // (pola internal packages — tanpa langkah build terpisah).
  transpilePackages: ['@sekolah/auth', '@sekolah/ui', '@sekolah/dashboard'],
};

export default nextConfig;
