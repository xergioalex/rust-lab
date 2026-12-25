import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'csv-explorer',
  wing: 'text',
  order: 1,
  title: 'CSV at full speed',
  idea: 'Reading a spreadsheet file is easy until a comma appears inside a name.',
  kind: 'live',
  lessons: [8, 11],
  twin: 'csv-explorer',
  challenge:
    'Load the 200,000 rows and type in the filter. Then try the broken file: which row is guilty?',
  sources: [
    { label: 'The csv crate', href: 'https://docs.rs/csv/latest/csv/' },
    {
      label: 'RFC 4180, the closest thing to a standard',
      href: 'https://www.rfc-editor.org/rfc/rfc4180',
    },
  ],
};
