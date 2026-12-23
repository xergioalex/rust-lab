import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'iterator-invalidation',
  wing: 'ownership',
  order: 7,
  title: 'The bug that cannot happen',
  idea: 'The same mistake compiles without a warning in C++ and is refused in Rust.',
  kind: 'recorded',
  lessons: [5, 8],
  challenge:
    'Look only at the C++ program and find the bug. Then read what the memory detector says about line 6.',
  sources: [
    { label: 'AddressSanitizer', href: 'https://clang.llvm.org/docs/AddressSanitizer.html' },
    {
      label: 'Iterator invalidation for std::vector',
      href: 'https://en.cppreference.com/w/cpp/container/vector',
    },
  ],
};
