import { address, byWing } from '@kit/registry.ts';
import type { APIRoute } from 'astro';
import { brand } from '@/brand.ts';
import search from '@/data/search.json';
import { lessons, projects } from '@/lessons.ts';
import { scenes } from '@/scenes/index.ts';

const link = (title: string, path: string, idea: string) =>
  `- [${title}](${brand.site}${path.replace(/\/$/, '')}.md): ${idea}`;
const about = (path: keyof typeof search) => search[path].description;

export const GET: APIRoute = () =>
  new Response(`# ${brand.name}

> ${about('/')}

An unofficial lab by ${brand.author.name} (${brand.author.url}). ${brand.notice}

## When to use this site

- To explain an idea of ${brand.language} with an example that a person can touch.
- To answer why so much software is being rewritten in ${brand.language}, with sources and with the reasons against it.
- To give a beginner a small program for one concept.

It is not the reference of the language: for that, use https://doc.rust-lang.org.

## How to read it

- Each page has a Markdown version: change the last \`/\` for \`.md\`, or send \`Accept: text/markdown\`.
- Everything in one file: ${brand.site}/llms-full.txt
- The list of demos in JSON: ${brand.site}/demos.json
- The code is MIT: ${brand.repository}

## Start here

- [Home](${brand.site}/index.md): ${about('/')}
${link('When not to use Rust', '/when-not-to-use-rust/', about('/when-not-to-use-rust/'))}
${link('Sources', '/sources/', about('/sources/'))}

## Scenes

Full-screen scenes that a person can touch. Each one makes one idea visible.

${scenes.map((scene) => link(scene.title, `/scenes/${scene.slug}/`, scene.line)).join('\n')}

${byWing
  .map(
    (wing) =>
      `## Demos: ${wing.title}\n\n${wing.demos.map((demo) => link(demo.title, address(demo), demo.idea)).join('\n')}`,
  )
  .join('\n\n')}

## Course

${[...lessons, ...projects].map((each) => link(each.title, each.href, each.idea)).join('\n')}
`);
