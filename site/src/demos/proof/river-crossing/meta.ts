import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'river-crossing',
  wing: 'proof',
  order: 2,
  title: 'Wolf, goat, cabbage',
  idea: 'When there are few situations, a computer can visit all of them and be sure.',
  kind: 'live',
  lessons: [8, 14],
  twin: 'river-crossing',
  challenge:
    'Add the third danger. The program does not say "I could not find it". It says that no solution exists. How can it know?',
  sources: [
    {
      label: 'Wolf, goat and cabbage problem',
      href: 'https://en.wikipedia.org/wiki/Wolf,_goat_and_cabbage_problem',
    },
  ],
};
