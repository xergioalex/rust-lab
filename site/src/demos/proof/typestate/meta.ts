import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'typestate',
  wing: 'proof',
  order: 4,
  title: 'A door that only opens once',
  idea: 'Some mistakes do not need a test, because you cannot write them.',
  kind: 'recorded',
  lessons: [6, 9],
  challenge: 'In the last program, who has the closed door after `closed.open()`?',
  sources: [
    { label: 'The typestate pattern in Rust', href: 'https://cliffle.com/blog/rust-typestate/' },
  ],
};
