import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'python-linter',
  wing: 'fever',
  order: 4,
  title: 'Ruff, right here',
  idea: 'The Python linter that changed what people expect from one, with no Python and no installation.',
  kind: 'live',
  lessons: [7, 11],
  challenge:
    'Press “Apply the safe fixes” and read what is left. Why does it not dare to fix `items=[]` by itself?',
  sources: [
    { label: 'Ruff', href: 'https://docs.astral.sh/ruff/' },
    { label: 'ruff_linter on crates.io', href: 'https://crates.io/crates/ruff_linter' },
    {
      label: 'Rule B006, mutable argument',
      href: 'https://docs.astral.sh/ruff/rules/mutable-argument-default/',
    },
  ],
};
