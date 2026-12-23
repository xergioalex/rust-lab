import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'parallel-scaling',
  wing: 'time',
  order: 5,
  title: 'How far do 8 threads go?',
  idea: 'One changed word makes the loop parallel. Whether it gets faster depends on what the loop is waiting for.',
  kind: 'recorded',
  lessons: [13],
  twin: 'parallel-scaling',
  challenge:
    'Before looking at the second panel, guess: adding a huge list with 8 threads, how many times faster?',
  sources: [
    { label: 'Rayon', href: 'https://github.com/rayon-rs/rayon' },
    { label: 'Amdahl’s law', href: 'https://en.wikipedia.org/wiki/Amdahl%27s_law' },
  ],
};
