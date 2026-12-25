import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'mandelbrot',
  wing: 'worlds',
  order: 1,
  title: 'Infinite zoom',
  idea: 'One line of arithmetic hides a coast that never ends, and the processor can walk it two points at a time.',
  kind: 'live',
  lessons: [2],
  twin: 'mandelbrot',
  challenge:
    'Keep zooming into the same place. At some point the picture breaks into squares. Who gave up, the set or the numbers?',
  sources: [
    { label: 'Mandelbrot set', href: 'https://en.wikipedia.org/wiki/Mandelbrot_set' },
    {
      label: '128-bit SIMD in WebAssembly',
      href: 'https://github.com/WebAssembly/simd/blob/main/proposals/simd/SIMD.md',
    },
    {
      label: 'std::arch::wasm32',
      href: 'https://doc.rust-lang.org/std/../core/arch/wasm32/index.html',
    },
  ],
};
