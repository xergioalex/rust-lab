import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'fuzzy-finder',
  wing: 'text',
  order: 5,
  title: 'Fuzzy finder',
  idea: 'Type a few letters, in order and with holes, and find one name among ten thousand.',
  kind: 'live',
  lessons: [8],
  twin: 'fuzzy-finder',
  challenge:
    'Look for “golden dragon” with as few letters as you can. Which letters are worth more?',
  sources: [
    {
      label: 'nucleo, the matcher of the Helix editor',
      href: 'https://github.com/helix-editor/nucleo',
    },
  ],
};
