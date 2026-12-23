import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'fizzbuzz-match',
  wing: 'hello',
  order: 2,
  title: 'FizzBuzz with match',
  idea: 'Rust reads your list of cases and refuses to compile if you forgot one.',
  kind: 'live',
  lessons: [3, 7],
  twin: 'fizzbuzz-match',
  challenge:
    'Make both rules the same number. Then move a rule to zero: nothing is a multiple of zero, and nothing crashes.',
  sources: [
    {
      label: 'The match control flow construct',
      href: 'https://doc.rust-lang.org/book/ch06-02-match.html',
    },
  ],
};
