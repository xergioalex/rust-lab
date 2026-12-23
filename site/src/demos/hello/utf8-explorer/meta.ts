import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'utf8-explorer',
  wing: 'hello',
  order: 6,
  title: 'Text is bytes',
  idea: 'What you see as one symbol can be several characters, and each character can be several bytes.',
  kind: 'live',
  lessons: [8],
  twin: 'utf8-explorer',
  challenge:
    'Find a symbol that weighs more than 20 bytes. Hint: families and flags travel with luggage.',
  sources: [
    {
      label: 'Storing UTF-8 encoded text with strings',
      href: 'https://doc.rust-lang.org/book/ch08-02-strings.html',
    },
    { label: 'Unicode text segmentation', href: 'https://www.unicode.org/reports/tr29/' },
  ],
};
