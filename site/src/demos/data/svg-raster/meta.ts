import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'svg-raster',
  wing: 'data',
  order: 1,
  title: 'SVG without a browser engine',
  idea: 'A drawing written as text becomes pixels, painted by Rust next to your browser.',
  kind: 'live',
  lessons: [8, 11],
  twin: 'svg-raster',
  challenge: 'Press “With letters”. Your browser writes the word and Rust leaves a hole. Why?',
  sources: [
    { label: 'resvg', href: 'https://github.com/linebender/resvg' },
    { label: 'SVG at MDN', href: 'https://developer.mozilla.org/en-US/docs/Web/SVG' },
  ],
};
