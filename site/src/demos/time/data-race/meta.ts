import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'data-race',
  wing: 'time',
  order: 1,
  title: 'The race that does not compile',
  idea: 'Two threads changing the same number is one of the hardest bugs there is. Rust refuses to build it.',
  kind: 'recorded',
  lessons: [13],
  challenge:
    'In the C program, `visits++` looks like one step. It is three: read, add, write. Where can another thread get in between?',
  sources: [
    {
      label: 'Fearless concurrency',
      href: 'https://doc.rust-lang.org/book/ch16-00-concurrency.html',
    },
    {
      label: 'Data races and race conditions',
      href: 'https://doc.rust-lang.org/nomicon/races.html',
    },
  ],
};
