import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'js-linter',
  wing: 'fever',
  order: 2,
  title: 'The linter in your browser',
  idea: 'A real JavaScript parser, in Rust, reads your code as you type and nothing leaves your computer.',
  kind: 'live',
  lessons: [7, 8],
  challenge:
    'Write a mistake that you have really made. Does it find it? If not, read the file `lib.rs` and think how you would write that rule.',
  sources: [
    { label: 'Oxc', href: 'https://oxc.rs/' },
    { label: 'oxc_parser on crates.io', href: 'https://crates.io/crates/oxc_parser' },
  ],
};
