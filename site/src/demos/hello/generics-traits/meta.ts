import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'generics-traits',
  wing: 'hello',
  order: 5,
  title: 'The sorting race',
  idea: 'One function sorts numbers, words and cards, because it only asks for one ability: being comparable.',
  kind: 'live',
  lessons: [8, 9],
  twin: 'generics-traits',
  challenge:
    'Write the numbers 10 and 9, then sort them as words. The same function gives another order, because the type decides what "smaller" means.',
  sources: [
    {
      label: 'Generic types, traits and lifetimes',
      href: 'https://doc.rust-lang.org/book/ch10-00-generics.html',
    },
    {
      label: 'Ord in the standard library',
      href: 'https://doc.rust-lang.org/std/cmp/trait.Ord.html',
    },
  ],
};
