/** The guided visits of the first page, in order. */
export const visits = {
  short: {
    name: 'Five minutes',
    slugs: ['memory-crime-scene', 'moves', 'data-race', 'duel', 'rewrite-calculator'],
  },
  long: {
    name: 'One hour',
    slugs: [
      'hello-rust',
      'moves',
      'borrow-playground',
      'iterator-invalidation',
      'option-result',
      'typestate',
      'shrinking-bug',
      'data-race',
      'parallel-scaling',
      'fuzzy-finder',
      'sqlite-in-rust',
      'galaxy',
      'ripgrep-race',
      'fever-map',
    ],
  },
} as const;
