import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'spring-lab',
  wing: 'spectacle',
  order: 4,
  title: 'Springs you can feel',
  idea: 'Three numbers decide if a movement feels nervous, heavy or exact.',
  kind: 'live',
  lessons: [6, 9],
  twin: 'spring-lab',
  challenge:
    'Leave the stiffness alone and find the lowest friction that arrives without bouncing. Then look at the balance number.',
  sources: [
    {
      label: 'Animate with springs, Apple',
      href: 'https://developer.apple.com/videos/play/wwdc2023/10158/',
    },
    {
      label: 'Fix your timestep, Glenn Fiedler',
      href: 'https://gafferongames.com/post/fix_your_timestep/',
    },
  ],
};
