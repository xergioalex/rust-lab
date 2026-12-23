import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'iterators',
  wing: 'hello',
  order: 8,
  title: 'Loops that disappear',
  idea: 'You can write what you want instead of how to do it, and the compiler turns it into a tight loop.',
  kind: 'live',
  lessons: [8, 9],
  challenge:
    'Raise the limit to 50 million and race both versions a few times. Does either one win every time?',
  sources: [
    {
      label: 'Comparing performance: loops vs. iterators',
      href: 'https://doc.rust-lang.org/book/ch13-04-performance.html',
    },
    {
      label: 'Iterator in the standard library',
      href: 'https://doc.rust-lang.org/std/iter/trait.Iterator.html',
    },
  ],
};
