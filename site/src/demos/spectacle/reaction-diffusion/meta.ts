import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'reaction-diffusion',
  wing: 'spectacle',
  order: 2,
  title: 'How the leopard got its spots',
  idea: 'Two substances, one that feeds and one that eats. Nobody draws the spots, and they appear.',
  kind: 'live',
  lessons: [2, 8],
  twin: 'reaction-diffusion',
  challenge:
    'Choose “Leopard” and move only the hunger. How far can you go before the spots become stripes, and before everything dies?',
  sources: [
    {
      label: 'Complex Patterns in a Simple System, Pearson, 1993',
      href: 'https://arxiv.org/abs/patt-sol/9304003',
    },
    { label: 'Reaction-Diffusion Tutorial, Karl Sims', href: 'https://www.karlsims.com/rd.html' },
    {
      label: 'Developmental genetics of color pattern establishment in cats, 2021',
      href: 'https://www.nature.com/articles/s41467-021-25348-2',
    },
  ],
};
