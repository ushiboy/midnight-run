import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';
import { serviceWorkerPlugin } from './scripts/pwa.ts';
import { siteUrlPlugin } from './scripts/siteUrl.ts';

export default defineConfig({
  base: process.env.BASE_PATH || '/',
  plugins: [react(), siteUrlPlugin(process.env.SITE_URL), serviceWorkerPlugin()],
  server: { port: 5173 },
  test: { environment: 'jsdom', include: ['src/**/*.test.{ts,tsx}'] },
});
