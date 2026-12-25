import { address, demos } from '@kit/registry.ts';
import type { APIRoute } from 'astro';
import { brand } from '@/brand.ts';
import { lesson } from '@/lessons.ts';

export const GET: APIRoute = () =>
  Response.json({
    name: brand.name,
    license: 'MIT',
    demos: demos.map((demo) => ({
      slug: demo.slug,
      theme: demo.wing,
      title: demo.title,
      idea: demo.idea,
      kind: demo.kind,
      challenge: demo.challenge,
      url: `${brand.site}${address(demo)}`,
      markdown: `${brand.site}/demos/${demo.slug}.md`,
      source: `${brand.repository}/tree/main/demos/${demo.wing}/${demo.slug}`,
      lessons: demo.lessons.map((number) => `${brand.site}${lesson(number).href}`),
    })),
  });
