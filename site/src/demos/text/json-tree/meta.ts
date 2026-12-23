import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'json-tree',
  wing: 'text',
  order: 6,
  title: 'JSON with types',
  idea: 'Say what you expect and let the types read the file.',
  kind: 'live',
  lessons: [6, 7, 11],
  challenge: 'Write 400 servings. Nobody wrote a check for that. Where does the error come from?',
  sources: [
    { label: 'Serde', href: 'https://serde.rs/' },
    { label: 'serde_json', href: 'https://docs.rs/serde_json/latest/serde_json/' },
  ],
};
