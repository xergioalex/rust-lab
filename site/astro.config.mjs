import { fileURLToPath } from 'node:url';
import sitemap from '@astrojs/sitemap';
import svelte from '@astrojs/svelte';
import { texuli } from '@texuli/astro';
import { defineConfig } from 'astro/config';
import { forAgents } from './kit/agents/integration.mjs';
import { lastChange } from './scripts/last-change.mjs';
import { brand } from './src/brand.ts';

const at = (path) => fileURLToPath(new URL(path, import.meta.url));

export default defineConfig({
  site: brand.site,
  trailingSlash: 'always',
  server: { port: 4460 },
  build: { inlineStylesheets: 'never' },
  markdown: { shikiConfig: { theme: 'css-variables' } },
  integrations: [
    svelte(),
    texuli({ namespace: brand.namespace }),
    sitemap({
      serialize: (item) => ({ ...item, lastmod: lastChange(new URL(item.url).pathname) }),
    }),
    forAgents({ site: brand.site, name: brand.name }),
  ],
  vite: {
    // A file inside a stylesheet would need `data:` in the security policy.
    build: { assetsInlineLimit: 0 },
    resolve: { alias: { '@': at('./src'), '@kit': at('./kit') } },
    ssr: { noExternal: ['texuli', /^@texuli\//] },
  },
});
