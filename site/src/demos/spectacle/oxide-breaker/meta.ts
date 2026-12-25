import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'oxide-breaker',
  wing: 'spectacle',
  order: 5,
  title: 'Oxide Breaker',
  idea: 'A complete arcade game in Rust, that remembers your game and can play it again, step by step.',
  kind: 'live',
  lessons: [6, 7],
  twin: 'blood-breaker',
  challenge:
    'Clear the first wall without losing a ball. Then press “Watch it again” and look for the moment when you had luck.',
  sources: [
    {
      label: 'Breakout, the game that started it',
      href: 'https://en.wikipedia.org/wiki/Breakout_(video_game)',
    },
    {
      label: 'Fix your timestep, Glenn Fiedler',
      href: 'https://gafferongames.com/post/fix_your_timestep/',
    },
  ],
};
