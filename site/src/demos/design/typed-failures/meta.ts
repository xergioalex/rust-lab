import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'typed-failures',
  wing: 'design',
  order: 1,
  title: 'Failures with names',
  idea: 'An error is not a message: it is a value that says exactly what went wrong and where.',
  kind: 'live',
  lessons: [11],
  twin: 'typed-failures',
  challenge:
    'Get all five errors, one after another. Which one also tells you about an older error behind it?',
  sources: [
    {
      label: 'Defining an error type in Rust by Example',
      href: 'https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/define_error_type.html',
    },
    { label: 'The Error trait', href: 'https://doc.rust-lang.org/std/error/trait.Error.html' },
  ],
};
