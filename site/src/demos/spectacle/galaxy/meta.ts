import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'galaxy',
  wing: 'spectacle',
  order: 1,
  title: 'Two galaxies collide',
  idea: 'Thousands of stars pull on each other, and a tree lets the program ignore almost all of them.',
  kind: 'live',
  lessons: [6, 8],
  twin: 'galaxy',
  challenge:
    'Lower the haste little by little. The picture hardly changes and the time does. What are you paying for?',
  sources: [
    {
      label: 'A hierarchical O(N log N) force-calculation algorithm, Barnes and Hut, 1986',
      href: 'https://www.nature.com/articles/324446a0',
    },
  ],
};
