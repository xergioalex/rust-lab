/** Gives Markdown to whoever asks for it, and HTML to everybody else. */

export interface Assets {
  fetch(request: Request | string): Promise<Response>;
}

/** Reads the weights of `Accept`. A browser never prefers Markdown. */
export function prefersMarkdown(accept: string | null): boolean {
  if (!accept) return false;
  const weights = new Map<string, number>();
  for (const part of accept.split(',')) {
    const [type = '', ...options] = part.split(';').map((each) => each.trim().toLowerCase());
    const quality = options.find((option) => option.startsWith('q='));
    const weight = quality ? Number.parseFloat(quality.slice(2)) : 1;
    weights.set(type, Number.isNaN(weight) ? 0 : weight);
  }
  const markdown = weights.get('text/markdown') ?? 0;
  return markdown > 0 && markdown >= (weights.get('text/html') ?? 0);
}

/** The address of the Markdown version, or nothing if the path is a file. */
export function markdownPath(path: string): string | undefined {
  if (path === '/') return '/index.md';
  const clean = path.replace(/\/+$/, '');
  return /\.[a-z0-9]+$/i.test(clean) ? undefined : `${clean}.md`;
}

export async function respond(
  request: Request,
  assets: Assets,
  next: () => Promise<Response>,
  site: string,
): Promise<Response> {
  const url = new URL(request.url);
  const path = markdownPath(url.pathname);
  if (!path || !/^(?:GET|HEAD)$/.test(request.method)) return next();
  const wanted = prefersMarkdown(request.headers.get('accept'));
  if (!wanted) {
    const page = await next();
    const response = new Response(page.body, page);
    response.headers.append('Vary', 'Accept');
    return response;
  }
  const found = await assets.fetch(new URL(path, url).href);
  const headers = new Headers({
    'Content-Type': 'text/markdown; charset=utf-8',
    Vary: 'Accept',
    'X-Content-Type-Options': 'nosniff',
  });
  const isPage = found.ok && !found.headers.get('content-type')?.includes('text/html');
  if (isPage) return new Response(found.body, { status: 200, headers });
  const help = `# Page not found\n\nThere is no page at ${url.pathname}.\n\n- [Index for agents](${site}/llms.txt)\n- [All the demos](${site}/demos.md)\n`;
  return new Response(help, { status: 404, headers });
}
