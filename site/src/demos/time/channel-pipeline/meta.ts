import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'channel-pipeline',
  wing: 'time',
  order: 3,
  title: 'Factory line',
  idea: 'A belt with few places tells the fast worker to slow down.',
  kind: 'recorded',
  lessons: [13],
  twin: 'channel-pipeline',
  challenge:
    'Compare 1 place with 20. The last cake leaves at almost the same time. What did the longer belt change, then?',
  sources: [
    {
      label: 'Transfer data between threads with message passing',
      href: 'https://doc.rust-lang.org/book/ch16-02-message-passing.html',
    },
    { label: 'sync_channel', href: 'https://doc.rust-lang.org/std/sync/mpsc/fn.sync_channel.html' },
  ],
};
