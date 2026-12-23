import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'fever-map',
  wing: 'fever',
  order: 1,
  title: 'How we got here',
  idea: 'Twenty years between a broken elevator and half a million lines moved by machines.',
  kind: 'live',
  lessons: [6, 7],
  challenge:
    'Filter by “Doubts”. Which of those stories would you use to convince somebody not to use Rust?',
  sources: [
    {
      label: 'The Rust programming language, MIT Technology Review',
      href: 'https://www.technologyreview.com/2023/02/14/1067869/rust-worlds-fastest-growing-programming-language/',
    },
    {
      label: 'Rust in Android: move fast and fix things',
      href: 'https://blog.google/security/rust-in-android-move-fast-fix-things/',
    },
  ],
};
