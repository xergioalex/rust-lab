import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'async-executor',
  wing: 'time',
  order: 6,
  title: 'Async from scratch',
  idea: 'A task that waits is a value lying in a drawer. Somebody has to pick it up again.',
  kind: 'live',
  lessons: [15],
  challenge: 'Set all four times to zero. The cook looks once at each dish and never leaves. Why?',
  sources: [
    {
      label: 'Fundamentals of asynchronous programming',
      href: 'https://doc.rust-lang.org/book/ch17-00-async-await.html',
    },
    { label: 'The Future trait', href: 'https://doc.rust-lang.org/std/future/trait.Future.html' },
  ],
};
