import type { APIRoute } from 'astro';
import { brand } from '@/brand.ts';

export const GET: APIRoute = () =>
  new Response(`# Everybody is welcome, people and machines.
User-agent: *
Allow: /
Content-Signal: ai-train=yes, search=yes, ai-input=yes

Sitemap: ${brand.site}/sitemap-index.xml
Agentmap: ${brand.site}/.well-known/ai-catalog.json
`);
