import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'refinement-types',
  wing: 'design',
  order: 5,
  title: 'Values that cannot be wrong',
  idea: 'Check a value once, at the border, and let its type be the proof.',
  kind: 'live',
  lessons: [6, 11],
  twin: 'refinement-types',
  challenge:
    'Give the shop a discount of 150%. How much money does the careless version hand to the customer?',
  sources: [
    {
      label: 'Parse, don’t validate (Alexis King)',
      href: 'https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/',
    },
    {
      label: 'The newtype pattern',
      href: 'https://doc.rust-lang.org/book/ch20-03-advanced-types.html',
    },
  ],
};
