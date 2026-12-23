import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'macros',
  wing: 'design',
  order: 4,
  title: 'Code that writes code',
  idea: 'A macro runs while the program is being compiled and leaves ordinary code behind.',
  kind: 'recorded',
  lessons: [1, 6],
  challenge:
    'In "What derive wrote", find the line that compares two coffees. Would you have written it differently?',
  sources: [
    { label: 'Macros', href: 'https://doc.rust-lang.org/book/ch20-05-macros.html' },
    { label: 'The Little Book of Rust Macros', href: 'https://lukaswirth.dev/tlborm/' },
  ],
};
