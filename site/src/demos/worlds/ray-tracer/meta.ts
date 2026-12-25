import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'ray-tracer',
  wing: 'worlds',
  order: 5,
  title: 'Weekend ray tracer',
  idea: 'Follow the light backwards, millions of times, and a photo appears out of the noise.',
  kind: 'live',
  lessons: [6, 7, 9],
  twin: 'ray-tracer',
  challenge: 'Turn on the night and wait. Why does it take so much longer to become clean?',
  sources: [
    {
      label: 'Ray Tracing in One Weekend',
      href: 'https://raytracing.github.io/books/RayTracingInOneWeekend.html',
    },
  ],
};
