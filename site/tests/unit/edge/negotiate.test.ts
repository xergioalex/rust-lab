import { markdownPath, prefersMarkdown } from '@kit/agents/negotiate.ts';
import { describe, expect, it } from 'vitest';
import { onRequest } from '../../../functions/_middleware.ts';

const files: Record<string, string> = {
  '/index.md': '# Home',
  '/demos/moves.md': '# Who owns this?',
};
const env = {
  ASSETS: {
    fetch: async (request: Request | string) => {
      const { pathname } = new URL(typeof request === 'string' ? request : request.url);
      const text = files[pathname];
      return text
        ? new Response(text, { headers: { 'content-type': 'text/markdown' } })
        : new Response('<html>', { status: 404, headers: { 'content-type': 'text/html' } });
    },
  },
};
const ask = (path: string, accept?: string, method = 'GET') =>
  onRequest({
    request: new Request(`https://lab.test${path}`, { method, headers: accept ? { accept } : {} }),
    env,
    next: async () => new Response('<html>page', { headers: { 'content-type': 'text/html' } }),
  });

describe('what the visitor prefers', () => {
  it.each([
    ['text/markdown', true],
    ['text/markdown, text/html;q=0.9', true],
    ['text/html, text/markdown;q=0.5', false],
    ['text/html,application/xhtml+xml,*/*;q=0.8', false],
    ['*/*', false],
    ['text/markdown;q=0', false],
    [null, false],
  ])('%s → %s', (accept, expected) => {
    expect(prefersMarkdown(accept)).toBe(expected);
  });
  it('knows which addresses have a twin', () => {
    expect(markdownPath('/')).toBe('/index.md');
    expect(markdownPath('/demos/moves/')).toBe('/demos/moves.md');
    expect(markdownPath('/wasm/a.wasm')).toBeUndefined();
  });
});

describe('at the edge', () => {
  it('gives Markdown to whoever asks for it', async () => {
    const response = await ask('/demos/moves/', 'text/markdown');
    expect(response.headers.get('content-type')).toContain('text/markdown');
    expect(await response.text()).toBe('# Who owns this?');
  });
  it('gives the page to a browser, and tells the caches that it can change', async () => {
    const response = await ask('/demos/moves/', 'text/html,*/*;q=0.8');
    expect(await response.text()).toBe('<html>page');
    expect(response.headers.get('vary')).toContain('Accept');
  });
  it('explains a page that does not exist', async () => {
    const response = await ask('/nothing/', 'text/markdown');
    expect(response.status).toBe(404);
    expect(await response.text()).toContain('/llms.txt');
  });
  it('does not touch files or other methods', async () => {
    expect(await (await ask('/licenses.txt', 'text/markdown')).text()).toBe('<html>page');
    expect(await (await ask('/', 'text/markdown', 'POST')).text()).toBe('<html>page');
  });
});
