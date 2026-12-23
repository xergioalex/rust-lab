import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'field-borrows',
  wing: 'ownership',
  order: 4,
  title: 'Borrow a field, change its neighbor',
  idea: 'Rust knows that two fields are different places, but it does not look inside your methods.',
  kind: 'recorded',
  lessons: [5, 6],
  twin: 'field-borrows',
  challenge:
    'Compare the first two programs. They do the same thing, and only one compiles. Find the smallest difference.',
  sources: [
    {
      label: 'Splitting borrows in the Rustonomicon',
      href: 'https://doc.rust-lang.org/nomicon/borrow-splitting.html',
    },
  ],
};
