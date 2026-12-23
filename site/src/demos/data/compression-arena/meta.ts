import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'compression-arena',
  wing: 'data',
  order: 3,
  title: 'Compression arena',
  idea: 'Five ways to say the same thing in less space.',
  kind: 'live',
  lessons: [8],
  twin: 'compression-arena',
  challenge: 'Find a text that makes “count repetitions” win. Then one where nobody wins.',
  sources: [
    { label: 'Zstandard', href: 'https://facebook.github.io/zstd/' },
    { label: 'Brotli, RFC 7932', href: 'https://www.rfc-editor.org/rfc/rfc7932' },
    {
      label: 'A universal algorithm for sequential data compression (Ziv and Lempel)',
      href: 'https://ieeexplore.ieee.org/document/1055714',
    },
  ],
};
