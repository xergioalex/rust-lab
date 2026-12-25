/**
 * Astro links the styles of all the demos in each page, because any of them could
 * open in its frame. This keeps the styles whose classes appear in the page, or in
 * the scripts that the page is going to load.
 */
import { readFileSync } from 'node:fs';
import { posix, resolve } from 'node:path';

const LINK = /<link rel="stylesheet" href="(\/_astro\/[^"]+\.css)"[^>]*>/g;
const IMPORT = /(?:from|import)\s*["'`](\.\/[^"'`]+\.js)["'`]/g;
const CLASS = /\.((?:svelte|tx)-[\w-]+)/g;
const MARK = /(?:svelte|tx)-[\w-]+/g;

/** @param {string} dist */
export function lightener(dist) {
  const cache = new Map();
  const read = (path) => {
    if (!cache.has(path)) cache.set(path, readFileSync(resolve(dist, `.${path}`), 'utf8'));
    return cache.get(path);
  };
  /** A script and all that it imports before it starts. */
  const family = (path, found = new Set()) => {
    if (found.has(path)) return found;
    found.add(path);
    for (const [, next] of read(path).matchAll(IMPORT)) {
      family(posix.join(posix.dirname(path), next), found);
    }
    return found;
  };

  /** @param {string} html */
  return (html) => {
    const scripts = new Set();
    for (const [, path] of html.matchAll(/component-url="([^"]+)"/g)) family(path, scripts);
    const opened = [...html.matchAll(/&quot;path&quot;:\[0,&quot;(\/src\/[^&]+)&quot;\]/g)];
    for (const [, source] of opened) {
      const loader = [...scripts].map(read).find((text) => text.includes(source));
      const file = loader?.slice(loader.indexOf(source)).match(/import\(["'`]\.\/([^"'`]+)/)?.[1];
      if (!file) throw new Error(`No script opens ${source}`);
      family(`/_astro/${file}`, scripts);
    }
    const marks = new Set(
      [html, ...[...scripts].map(read)].flatMap((text) => text.match(MARK) ?? []),
    );
    return html.replace(LINK, (link, href) => {
      const own = [...read(href).matchAll(CLASS)].map(([, name]) => name);
      return own.length === 0 || own.some((name) => marks.has(name)) ? link : '';
    });
  };
}
