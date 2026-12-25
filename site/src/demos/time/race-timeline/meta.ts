import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'race-timeline',
  wing: 'time',
  order: 4,
  title: 'Who finishes first?',
  idea: 'Cancelling is easy when stopping only means not asking again.',
  kind: 'recorded',
  lessons: [15],
  twin: 'race-timeline',
  challenge:
    'In "Take the first one", find the moment when Madrid and Tokyo stop. Nobody sent them a message. How did they know?',
  sources: [
    { label: 'Tokio: select', href: 'https://tokio.rs/tokio/tutorial/select' },
    { label: 'Asynchronous Programming in Rust', href: 'https://rust-lang.github.io/async-book/' },
  ],
};
