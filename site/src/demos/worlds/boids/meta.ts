import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'boids',
  wing: 'worlds',
  order: 4,
  title: 'Ten thousand birds',
  idea: 'No bird knows the shape of the flock. Each one only looks at its neighbors.',
  kind: 'live',
  lessons: [5, 8],
  twin: 'boids',
  challenge: 'Set “Fly like the neighbors” to zero. What is left of the flock?',
  sources: [{ label: 'Boids, by Craig Reynolds', href: 'https://www.red3d.com/cwr/boids/' }],
};
