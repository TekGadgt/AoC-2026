import tailwindcss from '@tailwindcss/vite';
import { defineConfig } from 'astro/config';

// GitHub Pages serves a branch's /docs folder at https://tekgadgt.github.io/AoC-2026/.
export default defineConfig({
    site: 'https://tekgadgt.github.io',
    base: '/AoC-2026',
    outDir: '../docs',
    vite: { plugins: [tailwindcss()] },
});
