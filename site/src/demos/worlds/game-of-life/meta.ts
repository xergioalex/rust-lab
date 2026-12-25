import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'game-of-life',
  wing: 'worlds',
  order: 2,
  title: 'A million cells',
  idea: 'Three rules, a million cells, and 64 of them live and die in a single operation.',
  kind: 'live',
  lessons: [2, 8],
  twin: 'game-of-life',
  challenge: 'Choose “Six cells” and wait. How can so little make so much noise?',
  sources: [
    { label: 'Conway’s Game of Life', href: 'https://conwaylife.com/wiki/Conway%27s_Game_of_Life' },
  ],
};
