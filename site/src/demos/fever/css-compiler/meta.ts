import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'css-compiler',
  wing: 'fever',
  order: 3,
  title: 'CSS through Rust',
  idea: 'Write CSS from today and see what a browser from years ago would need.',
  kind: 'live',
  lessons: [11, 8],
  challenge:
    'Go back to 2017, year by year. Which lines grow the most? Then find something that even the compiler cannot translate.',
  sources: [
    { label: 'Lightning CSS', href: 'https://lightningcss.dev/' },
    { label: 'lightningcss on crates.io', href: 'https://crates.io/crates/lightningcss' },
  ],
};
