import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'shrinking-bug',
  wing: 'proof',
  order: 1,
  title: 'From huge to tiny',
  idea: 'Let the computer invent hundreds of tests, and then reduce the failure to something you can read.',
  kind: 'live',
  lessons: [14],
  twin: 'shrinking-bug',
  challenge:
    'Change the seed for the "forgets repeated numbers" bug. The last list is always a pair, but not always a small pair. Can you see why it gets stuck?',
  sources: [
    {
      label: 'proptest, a property testing library',
      href: 'https://proptest-rs.github.io/proptest/',
    },
    {
      label: 'QuickCheck, the paper that started it',
      href: 'https://www.cs.tufts.edu/~nr/cs257/archive/john-hughes/quick.pdf',
    },
  ],
};
