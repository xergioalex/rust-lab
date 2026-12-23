import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'elevator-model',
  wing: 'proof',
  order: 3,
  title: 'The elevator that must not open',
  idea: 'Describe a machine in a few lines and ask the computer to look for a disaster.',
  kind: 'live',
  lessons: [7, 14],
  twin: 'elevator-model',
  challenge: 'Remove one check at a time and read the story. Both disasters need only four steps.',
  sources: [{ label: 'Stateright, a model checker for Rust', href: 'https://www.stateright.rs/' }],
};
