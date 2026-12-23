import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'ripgrep-race',
  wing: 'fever',
  order: 5,
  title: 'grep against ripgrep',
  idea: 'A tool from the seventies against one in Rust. One case is a beating, another is nearly a tie, and in one the old one wins.',
  kind: 'recorded',
  lessons: [13, 8],
  challenge:
    'Before you open each case, say aloud who wins and by how much. How many did you get right?',
  sources: [
    { label: 'ripgrep is faster than…, Andrew Gallant', href: 'https://burntsushi.net/ripgrep/' },
    {
      label: 'Why GNU grep is fast, Mike Haertel',
      href: 'https://lists.freebsd.org/pipermail/freebsd-current/2010-August/019310.html',
    },
    { label: 'hyperfine', href: 'https://github.com/sharkdp/hyperfine' },
  ],
};
