import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'hello-rust',
  wing: 'hello',
  order: 1,
  title: 'Hello, Rust',
  idea: 'A Rust program can run inside a web page, and it knows that letters and bytes are not the same thing.',
  kind: 'live',
  lessons: [1, 2],
  twin: 'hello-blood',
  challenge:
    'Write a name with more than 40 letters. Rust will stop on purpose and tell you the exact line where it happened.',
  sources: [
    {
      label: 'Hello, World! in The Rust Programming Language',
      href: 'https://doc.rust-lang.org/book/ch01-02-hello-world.html',
    },
  ],
};
