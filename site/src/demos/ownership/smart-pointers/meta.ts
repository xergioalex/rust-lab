import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'smart-pointers',
  wing: 'ownership',
  order: 6,
  title: 'Box, Rc and the flat nobody can leave',
  idea: 'Sometimes a value needs several owners. Rust lets you, and then the leak is yours.',
  kind: 'live',
  lessons: [12],
  challenge:
    'Choose "With a real key" and let everyone leave. The flat stays in memory forever, and Rust did not warn you.',
  sources: [
    {
      label: 'Reference cycles can leak memory',
      href: 'https://doc.rust-lang.org/book/ch15-06-reference-cycles.html',
    },
  ],
};
