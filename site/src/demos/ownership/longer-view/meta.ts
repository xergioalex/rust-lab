import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'longer-view',
  wing: 'ownership',
  order: 3,
  title: 'Lifetimes without fear',
  idea: 'A lifetime does not make anything live longer. It only says who depends on whom.',
  kind: 'live',
  lessons: [10],
  twin: 'longer-view',
  challenge:
    'Make both texts the same length. Which one wins, and which line of the code decides it?',
  sources: [
    {
      label: 'Validating references with lifetimes',
      href: 'https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html',
    },
  ],
};
