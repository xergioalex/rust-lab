import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'checked-math',
  wing: 'hello',
  order: 7,
  title: 'Math that refuses to lie',
  idea: 'When a number does not fit, Rust makes you choose what should happen.',
  kind: 'live',
  lessons: [2],
  twin: 'checked-math',
  challenge:
    'Calculate 200 + 100 and press "Use the plain operator". A box that holds up to 255 cannot hold 300, and the program says so.',
  sources: [
    {
      label: 'Integer overflow in The Book',
      href: 'https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-overflow',
    },
    {
      label: 'u8 in the standard library',
      href: 'https://doc.rust-lang.org/std/primitive.u8.html',
    },
  ],
};
