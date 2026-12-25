import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'closures',
  wing: 'design',
  order: 3,
  title: 'Functions with luggage',
  idea: 'Rust knows what a function takes with it, and how many times it can be called.',
  kind: 'live',
  lessons: [9],
  challenge: 'Try to send the letter a second time. Why is the control locked at one?',
  sources: [
    {
      label: 'Closures: anonymous functions that capture their environment',
      href: 'https://doc.rust-lang.org/book/ch13-01-closures.html',
    },
  ],
};
