import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'borrow-playground',
  wing: 'ownership',
  order: 2,
  title: 'Borrow playground',
  idea: 'Many can look, or one can change. Never both at once.',
  kind: 'recorded',
  lessons: [5],
  twin: 'borrow-playground',
  challenge:
    'Before you press each program, decide: will Rust accept it? Count how many you get right.',
  sources: [
    {
      label: 'References and borrowing',
      href: 'https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html',
    },
  ],
};
