import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'drop-order',
  wing: 'ownership',
  order: 5,
  title: 'Who turns off the lights?',
  idea: 'Rust cleans up at a moment you can predict, even if you leave through the back door.',
  kind: 'live',
  lessons: [4, 12],
  challenge: 'Predict the order in which the lamps go off in "Leave early", then press it.',
  sources: [
    {
      label: 'Running code on cleanup with Drop',
      href: 'https://doc.rust-lang.org/book/ch15-03-drop.html',
    },
  ],
};
