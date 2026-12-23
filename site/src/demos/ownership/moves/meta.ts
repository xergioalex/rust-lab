import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'moves',
  wing: 'ownership',
  order: 1,
  title: 'Who owns this?',
  idea: 'Every value has one owner. Give it away and you no longer have it.',
  kind: 'live',
  lessons: [4],
  twin: 'moves',
  challenge:
    'Copy the guitar until everyone has one, then hand one over to a friend who already has theirs. What happens to the guitar that gets replaced?',
  sources: [
    {
      label: 'What is ownership?',
      href: 'https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html',
    },
  ],
};
