import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'scoped-threads',
  wing: 'time',
  order: 2,
  title: 'Threads that come home',
  idea: 'A thread can borrow your data if the compiler can see that it returns before the data goes away.',
  kind: 'recorded',
  lessons: [13, 5],
  twin: 'scope-nursery',
  challenge:
    'Read the last lines of the second program’s error. The compiler offers a way out: what would `move` change?',
  sources: [
    { label: 'std::thread::scope', href: 'https://doc.rust-lang.org/std/thread/fn.scope.html' },
    {
      label: 'Send and Sync',
      href: 'https://doc.rust-lang.org/book/ch16-04-extensible-concurrency-sync-and-send.html',
    },
  ],
};
