import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'trait-objects',
  wing: 'design',
  order: 2,
  title: 'Static or dynamic?',
  idea: 'Rust lets you choose when a type is decided: while compiling, or while running.',
  kind: 'live',
  lessons: [9],
  challenge:
    'Run the race three times. Then ask yourself if the difference would matter in a program that adds up a thousand shapes once.',
  sources: [
    {
      label: 'Using trait objects',
      href: 'https://doc.rust-lang.org/book/ch18-02-trait-objects.html',
    },
  ],
};
