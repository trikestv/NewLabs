import { defineConfig } from 'vitest/config'; import { newlabs } from './apps/web/vite.config.ts';
export default defineConfig({ plugins: [newlabs()], test: { include: ['tests/unit/**/*.test.ts'], environment: 'node', testTimeout: 60000 } });
