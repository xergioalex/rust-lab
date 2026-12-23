import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'memory-crime-scene',
  wing: 'fever',
  order: 6,
  title: 'Crime scene: buffer overflow',
  idea: 'A visitor says “hello” and swears that it has 90 letters. C believes it.',
  kind: 'live',
  lessons: [5, 11],
  challenge:
    'Find the shortest lie that takes out the whole password. Then try the same with Rust.',
  sources: [
    { label: 'Heartbleed', href: 'https://heartbleed.com/' },
    {
      label: 'CWE-125, out-of-bounds read',
      href: 'https://cwe.mitre.org/data/definitions/125.html',
    },
    { label: 'slice::get', href: 'https://doc.rust-lang.org/std/primitive.slice.html#method.get' },
  ],
};
