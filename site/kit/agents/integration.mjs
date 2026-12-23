/**
 * After the build: a Markdown twin for each page, `llms-full.txt` with all of
 * them, and `_headers` with a policy that allows only the scripts we built.
 */
import { createHash } from 'node:crypto';
import { globSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { toMarkdown, twinOf } from './markdown.mjs';
import { lightener } from './styles.mjs';

const INLINE = /<script(?![^>]*\bsrc=)(?![^>]*application\/ld\+json)[^>]*>([\s\S]*?)<\/script>/g;

/** @param {string[]} hashes */
export const headers = (hashes) => `/*
  Content-Security-Policy: ${[
    "default-src 'self'",
    `script-src 'self' 'wasm-unsafe-eval' ${hashes.join(' ')}`,
    "style-src 'self' 'unsafe-inline'",
    "img-src 'self' data: blob:",
    "worker-src 'self' blob:",
    "object-src 'none'",
    "base-uri 'none'",
    "form-action 'none'",
    "frame-ancestors 'none'",
  ].join('; ')}
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Permissions-Policy: camera=(), microphone=(), geolocation=()
  Cache-Control: public, max-age=0, must-revalidate

/_astro/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/fonts/*
  ! Cache-Control
  Cache-Control: public, max-age=31536000, immutable

/wasm/*
  ! Cache-Control
  Content-Type: application/wasm
  Cache-Control: public, max-age=31536000, immutable

/og/*
  ! Cache-Control
  Cache-Control: public, max-age=86400

/*.md
  Content-Type: text/markdown; charset=utf-8
  X-Robots-Tag: noindex

/demos.json
  Access-Control-Allow-Origin: *

/.well-known/ai-catalog.json
  Content-Type: application/json
  Access-Control-Allow-Origin: *
`;

/** @param {{ site: string, name: string }} options */
export const forAgents = ({ site, name }) => ({
  name: 'for-agents',
  hooks: {
    'astro:build:done': ({ dir, logger }) => {
      const dist = fileURLToPath(dir);
      const hashes = new Set();
      const all = [];
      const lighten = lightener(dist);
      for (const file of globSync('**/*.html', { cwd: dist }).sort()) {
        const html = lighten(readFileSync(resolve(dist, file), 'utf8'));
        writeFileSync(resolve(dist, file), html);
        for (const [, script] of html.matchAll(INLINE)) {
          hashes.add(`'sha256-${createHash('sha256').update(script).digest('base64')}'`);
        }
        if (file === '404.html') continue;
        const path = `/${file.replace(/index\.html$/, '')}`;
        const markdown = `${toMarkdown(html, site)}\n---\n\nThis page: ${new URL(path, site).href}\n`;
        const target = resolve(dist, `.${twinOf(path)}`);
        mkdirSync(dirname(target), { recursive: true });
        writeFileSync(target, markdown);
        all.push(markdown);
      }
      writeFileSync(resolve(dist, 'llms-full.txt'), `# ${name}, complete\n\n${all.join('\n\n')}`);
      writeFileSync(resolve(dist, '_headers'), headers([...hashes].sort()));
      logger.info(`${all.length} Markdown twins, ${hashes.size} allowed scripts`);
    },
  },
});
