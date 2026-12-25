import type { Create } from '@kit/theatre/scene.ts';

export interface SceneInfo {
  slug: string;
  title: string;
  line: string;
  hint: string;
  how: readonly string[];
  source: string;
  music?: string;
  demos: readonly { href: string; title: string }[];
}

/** The order of the visit. Every line is written to be read in two seconds. */
export const scenes: readonly SceneInfo[] = [
  {
    slug: 'fever',
    music: 'city',
    title: 'The fever',
    line: 'One building gets rewritten. Then its neighbors look out of the window.',
    hint: 'Touch the city to start a rewrite.',
    how: [
      'Every building is a program that works well enough. When one is rewritten it goes down to its foundations and comes back a little taller, and somebody next door notices. From time to time the news jumps to the other side of the city, because somebody wrote a post.',
      'Nobody gave an order to rewrite everything. That is how Rust arrived to your browser, your terminal and the tools that build this page: one neighbor at a time.',
    ],
    source: 'scenes/fever/src/lib.rs',
    demos: [
      { href: '/demos/fever-map/', title: 'the fever map' },
      { href: '/demos/rewrite-calculator/', title: 'the rewrite calculator' },
    ],
  },
  {
    slug: 'memory',
    music: 'machine',
    title: 'The wall',
    line: 'Only the box in the middle is yours. Write outside.',
    hint: 'Press and drag out of your box. Then change who checks.',
    how: [
      'This is memory: a wall of letters where your program lives next to passwords, photos and bank accounts. In C, nobody asks where you write. The damage does not hurt immediately: other programs trust the broken letters and break more, until everything falls.',
      'In Rust, each write is compared with the size of its box, and the program stops before it touches somebody else. Better still: many of these mistakes do not even compile.',
      'The wall is a drawing of memory, not your real memory. The rule is the real one.',
    ],
    source: 'scenes/memory/src/lib.rs',
    demos: [
      { href: '/demos/memory-crime-scene/', title: 'the memory crime scene' },
      { href: '/demos/borrow-playground/', title: 'the borrow playground' },
    ],
  },
  {
    slug: 'hands',
    music: 'machine',
    title: 'Twenty thousand hands',
    line: 'They all build the same word. First without rules, and then with one.',
    hint: 'Change the rule, or write your own word.',
    how: [
      'There is a board with a number: the next place that needs a block. Without a rule, a worker looks at the number, thinks for an instant and writes the next one. In that instant, others looked too. They carry blocks to the same place, and the counter says “finished” over a word full of holes. It is called a data race.',
      'With one owner at a time, looking and changing is a single action. The same hands, the same speed, and not one hole.',
      'Rust does not have a special rule for this. It is the same one that protects the memory: many can look, or one can change. A program with this race does not compile.',
    ],
    source: 'scenes/hands/src/lib.rs',
    demos: [
      { href: '/demos/race-timeline/', title: 'the race timeline' },
      { href: '/demos/parallel-scaling/', title: 'many cores at work' },
    ],
  },
  {
    slug: 'flock',
    music: 'dusk',
    title: 'Nobody leads',
    line: 'Every bird looks at seven neighbors. That is the whole plan.',
    hint: 'You are the hawk. Press to attack.',
    how: [
      'Starlings do not have a leader. Each one follows some neighbors, keeps its distance and escapes from the hawk, and fear passes from wing to wing faster than any of them flies.',
      'There are two skies in memory. All the birds read the old one, and only one hand writes the new one. Then they change places. Many readers or one writer: the rule that people fight with on their first day with Rust, drawing a sunset.',
    ],
    source: 'scenes/flock/src/lib.rs',
    demos: [{ href: '/demos/boids/', title: 'the small flock, with its code' }],
  },
  {
    slug: 'vacuum',
    music: 'city',
    title: 'Who cleans?',
    line: 'Things are used, and forgotten. Somebody has to pick them up.',
    hint: 'Press to throw more things. Then change who cleans.',
    how: [
      'With a garbage collector, what nobody needs stays on the floor until the vacuum comes. And while it passes, everybody waits. Good collectors make that wait very short, and here it is slow so that you can see it.',
      'In Rust, each thing has an owner, and when the owner leaves, the thing leaves at that same moment. The compiler wrote the cleaning in the exact place. There is no vacuum, and nobody waits.',
    ],
    source: 'scenes/vacuum/src/lib.rs',
    demos: [
      { href: '/demos/drop-order/', title: 'the order of goodbye' },
      { href: '/demos/smart-pointers/', title: 'things with several owners' },
    ],
  },
  {
    slug: 'book',
    music: 'library',
    title: 'A book in the blink of an eye',
    line: 'All of Don Quixote, on one screen. Write a word.',
    hint: 'Scroll to get closer, until you can read it.',
    how: [
      'Every letter of the book is here, and each time you press a key the engine reads all of it again, from the first line. No index was prepared. It compares sixteen letters with one instruction, and only stops where the first and the last letter agree.',
      'It is the simple version of an idea that made ripgrep famous: do not search faster, look at fewer places.',
      'The text is the Spanish original of 1605 and 1615, from Project Gutenberg.',
    ],
    source: 'scenes/book/src/lib.rs',
    demos: [
      { href: '/demos/fuzzy-finder/', title: 'the finder that forgives mistakes' },
      { href: '/demos/regex-lab/', title: 'the pattern lab' },
    ],
  },
];

export const creators: Record<string, () => Promise<{ create: Create }>> = {
  fever: () => import('./fever.ts'),
  memory: () => import('./memory.ts'),
  hands: () => import('./hands.ts'),
  flock: () => import('./flock.ts'),
  vacuum: () => import('./vacuum.ts'),
  book: () => import('./book.ts'),
};
