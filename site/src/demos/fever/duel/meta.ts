import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'duel',
  wing: 'fever',
  order: 7,
  title: 'Rust vs JavaScript',
  idea: 'The same work in both corners, on your computer. JavaScript does not always lose.',
  kind: 'live',
  lessons: [2, 8],
  twin: 'duel',
  challenge:
    'Can you win all four bets? Then open the page on your phone and see if the results change.',
  sources: [
    {
      label: 'Oxidizing Source Maps with Rust and WebAssembly, Mozilla',
      href: 'https://hacks.mozilla.org/2018/01/oxidizing-source-maps-with-rust-and-webassembly/',
    },
    { label: 'V8, what a modern engine does', href: 'https://v8.dev/docs' },
  ],
};
