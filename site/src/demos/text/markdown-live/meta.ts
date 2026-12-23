import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'markdown-live',
  wing: 'text',
  order: 4,
  title: 'Markdown, live',
  idea: 'Text from a stranger becomes a page, and the page stays yours.',
  kind: 'live',
  lessons: [7],
  twin: 'markdown-live',
  challenge:
    'Try to break in. Write a <script>, an image with onerror or a javascript: link, and look at the HTML that comes out.',
  sources: [
    { label: 'pulldown-cmark', href: 'https://docs.rs/pulldown-cmark/latest/pulldown_cmark/' },
    { label: 'OWASP: Cross Site Scripting', href: 'https://owasp.org/www-community/attacks/xss/' },
  ],
};
