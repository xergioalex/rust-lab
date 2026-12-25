import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'option-result',
  wing: 'hello',
  order: 4,
  title: 'Nothing is null',
  idea: 'A value that may be missing has a different type, so you cannot forget to check.',
  kind: 'live',
  lessons: [7, 11],
  twin: 'option-result',
  challenge:
    'Break the order in five different ways. Each mistake gets its own name, and none of them gets past the reader.',
  sources: [
    {
      label: 'Recoverable errors with Result',
      href: 'https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html',
    },
    {
      label: 'Null references: the billion dollar mistake (Tony Hoare)',
      href: 'https://www.infoq.com/presentations/Null-References-The-Billion-Dollar-Mistake-Tony-Hoare/',
    },
  ],
};
