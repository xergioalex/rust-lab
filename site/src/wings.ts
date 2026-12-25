/** The ten wings, in the order of the visit. */
export const wings = [
  { slug: 'hello', title: 'Hello, Rust', idea: 'The language in eight small surprises.' },
  {
    slug: 'ownership',
    title: 'The borrow checker, your strict friend',
    idea: 'The idea that made Rust famous, and feared.',
  },
  { slug: 'design', title: 'Types that carry meaning', idea: 'Mistakes that no longer compile.' },
  {
    slug: 'proof',
    title: 'Finding bugs before users do',
    idea: 'Tests, fuzzers and tools that hunt for you.',
  },
  {
    slug: 'time',
    title: 'Fearless concurrency',
    idea: 'Many things at once, without stepping on each other.',
  },
  {
    slug: 'text',
    title: 'Text at full speed',
    idea: 'Search, parse and highlight while you type.',
  },
  {
    slug: 'data',
    title: 'Data and media',
    idea: 'Files, images and databases inside the browser.',
  },
  { slug: 'worlds', title: 'Worlds', idea: 'Small universes that follow simple rules.' },
  { slug: 'spectacle', title: 'Spectacle', idea: 'Pixels, sound and games, one frame at a time.' },
  {
    slug: 'fever',
    title: 'Inside the fever',
    idea: 'Who is rewriting what in Rust, and what it costs.',
  },
] as const;
