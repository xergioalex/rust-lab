import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'rewrite-calculator',
  wing: 'fever',
  order: 8,
  title: 'Should you rewrite it in Rust?',
  idea: 'Six questions about your project and an honest answer. It usually says no.',
  kind: 'live',
  lessons: [7, 6],
  challenge:
    'Answer with a real project of yours. Then change one single answer and look for the one that decides.',
  sources: [
    {
      label: 'Things You Should Never Do, Part I, Joel Spolsky',
      href: 'https://www.joelonsoftware.com/2000/04/06/things-you-should-never-do-part-i/',
    },
    {
      label: 'Eliminating memory safety vulnerabilities at the source, Google',
      href: 'https://security.googleblog.com/2024/09/eliminating-memory-safety-vulnerabilities-Android.html',
    },
    { label: 'How uv got so fast', href: 'https://nesbitt.io/2025/12/26/how-uv-got-so-fast' },
  ],
};
