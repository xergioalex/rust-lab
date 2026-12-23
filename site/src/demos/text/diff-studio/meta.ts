import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'diff-studio',
  wing: 'text',
  order: 3,
  title: 'Diff studio',
  idea: 'What is the smallest story that turns one text into the other?',
  kind: 'live',
  lessons: [8],
  twin: 'diff-studio',
  challenge: 'Move the last line of the second text to the top. Does the diff know that it moved?',
  sources: [
    { label: 'The similar crate', href: 'https://docs.rs/similar/latest/similar/' },
    {
      label: 'An O(ND) Difference Algorithm (Eugene Myers)',
      href: 'http://www.xmailserver.org/diff2.pdf',
    },
  ],
};
