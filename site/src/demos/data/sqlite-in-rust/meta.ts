import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'sqlite-in-rust',
  wing: 'data',
  order: 5,
  title: 'A SQLite rewritten in Rust',
  idea: 'A new database reads and writes the files of the most used one in the world.',
  kind: 'recorded',
  lessons: [14],
  twin: 'sqlite-in-blood',
  challenge:
    'In the second recording, two programs with no code in common share a file. What did they need to agree on?',
  sources: [
    { label: 'Turso', href: 'https://github.com/tursodatabase/turso' },
    { label: 'Why SQLite is written in C', href: 'https://www.sqlite.org/whyc.html' },
    {
      label: 'SQLite: open source, not open contribution',
      href: 'https://www.sqlite.org/copyright.html',
    },
  ],
};
