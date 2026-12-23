import { fileURLToPath } from 'node:url';
import sitemap from '@astrojs/sitemap';
import svelte from '@astrojs/svelte';
import { texuli } from '@texuli/astro';
import { defineConfig } from 'astro/config';
import { brand } from './src/brand.ts';

const at = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  site: brand.site,
  trailingSlash: 'always',
  server: { port: 4460 },
  build: { inlineStylesheets: 'never' },
  markdown: { shikiConfig: { theme: 'css-variables' } },
  integrations: [svelte(), texuli({ namespace: brand.namespace }), sitemap()],
  vite: {
    resolve: { alias: { '@': at('./src'), '@kit': at('./kit') } },
    ssr: { noExternal: ['texuli', /^@texuli\//] },
  },
});
