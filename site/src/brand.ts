/** Everything that makes this lab the Rust one. The kit reads it and never names a language. */
export const brand = {
  name: 'Rust Lab',
  language: 'Rust',
  // Not final: the address waits for a check of the Rust trademark policy.
  site: 'https://rust.xergioalex.com',
  namespace: 'rust-lab',
  designSystem: 'oxide',
  repository: 'https://github.com/xergioalex/rust-lab',
  author: { name: 'Sergio Florez', url: 'https://xergioalex.com' },
  notice: 'It is not affiliated with or endorsed by the Rust Foundation.',
  /** Where the source of a demo is, and how its tests begin. */
  code: { folder: '../demos', lang: 'rust', file: 'src/lib.rs', tests: '#[cfg(test)]\n' },
  menu: [
    { label: 'Learn', href: '/learn/' },
    { label: 'When not', href: '/when-not-to-use-rust/' },
  ],
  title: 'Rust Lab: 60 demos to understand the Rust fever',
  description:
    'Touch Rust before you learn it: 60 small experiments in your browser that show why so much software is being rewritten in Rust, and what it costs.',
} as const;
