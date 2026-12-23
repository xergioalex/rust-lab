import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'sketches',
  wing: 'data',
  order: 4,
  title: 'Counting without counting',
  idea: 'How many different people came? You can answer with a few kilobytes and a small lie.',
  kind: 'live',
  lessons: [8],
  twin: 'sketches',
  challenge:
    'Look for the smallest number of drawers with an error below 2%. Then change the seed. Is it still below?',
  sources: [
    {
      label: 'HyperLogLog: the analysis of a near-optimal cardinality estimation algorithm',
      href: 'https://algo.inria.fr/flajolet/Publications/FlFuGaMe07.pdf',
    },
  ],
};
