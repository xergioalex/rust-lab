import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'shapes-enums',
  wing: 'hello',
  order: 3,
  title: 'Shapes as enums',
  idea: 'An enum in Rust is not a list of names: each variant carries exactly the data it needs.',
  kind: 'live',
  lessons: [6, 7],
  twin: 'shapes-enums',
  challenge:
    'Switch from rectangle to circle. The height slider disappears, because a circle with a height cannot even be written down.',
  sources: [
    {
      label: 'Defining an enum',
      href: 'https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html',
    },
  ],
};
