import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'unsafe-door',
  wing: 'ownership',
  order: 8,
  title: 'The door marked unsafe',
  idea: 'Rust lets you leave its protection, but you have to sign for it.',
  kind: 'recorded',
  lessons: [5],
  challenge:
    'Read the comments of the last two programs. The compiler believed both. Which one lied?',
  sources: [
    { label: 'Unsafe Rust', href: 'https://doc.rust-lang.org/book/ch20-01-unsafe-rust.html' },
    { label: 'Miri', href: 'https://github.com/rust-lang/miri' },
  ],
};
