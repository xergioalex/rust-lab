import type { APIRoute } from 'astro';
import { brand } from '@/brand.ts';
import search from '@/data/search.json';

const host = new URL(brand.site).host;
const entry = (kind: string, name: string, type: string, path: string, description: string) => ({
  identifier: `urn:air:${host}:${kind}`,
  displayName: `${brand.name}: ${name}`,
  type,
  url: `${brand.site}${path}`,
  description,
  tags: [brand.language.toLowerCase(), 'webassembly', 'education', 'read-only'],
});

export const GET: APIRoute = () =>
  Response.json({
    specVersion: '1.0',
    host: { displayName: brand.name, documentationUrl: `${brand.site}/llms.txt` },
    entries: [
      entry('docs:index', 'index for agents', 'text/plain', '/llms.txt', search['/'].description),
      entry(
        'docs:full',
        'all the pages',
        'text/plain',
        '/llms-full.txt',
        'Every page of the lab in one Markdown file, with the code of the demos.',
      ),
      entry(
        'data:demos',
        'list of demos',
        'application/json',
        '/demos.json',
        search['/demos/'].description,
      ),
    ],
  });
