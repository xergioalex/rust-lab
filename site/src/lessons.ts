/** The lessons and projects of the repository, in the order of study. */
import { readdirSync } from 'node:fs';
import { resolve } from 'node:path';

const folder = resolve(process.cwd(), '../src');

const course = [
  ['Hello, and the basics', 'Print, name things, and change your mind about them.'],
  ['Types and functions', 'Numbers with a size, and functions that return their last line.'],
  ['Control flow', 'Loops that give back a value, and a first look at match.'],
  ['Ownership', 'The idea that explains all the others: every value has one owner.'],
  ['Borrowing', 'Lend a value without losing it. Many readers, or one writer.'],
  ['Structs', 'Put data together, and give it its own functions.'],
  ['Enums and options', 'Say “one of these”, and forget about null.'],
  ['Collections', 'Vectors, maps and strings that grow.'],
  ['Generics and traits', 'Write it once, for every type that fulfills a promise.'],
  ['Lifetimes', 'Tell the compiler who has to live longer.'],
  ['Errors', 'Failures are values, and a question mark passes them on.'],
  ['Smart pointers', 'Box, Rc and RefCell: when one owner is not enough.'],
  ['Concurrency', 'Many threads, and a compiler that watches the shared data.'],
  ['Modules and tests', 'Order the house, and prove that it works.'],
  ['Async and await', 'Wait for many things without a thread for each one.'],
] as const;

const folders = readdirSync(folder)
  .filter((name) => /^\d\d_/.test(name))
  .sort();
if (folders.length !== course.length) throw new Error('A lesson needs its title in lessons.ts');

export const lessons = course.map(([title, idea], index) => {
  const name = folders[index] as string;
  const slug = name.slice(3).replaceAll('_', '-');
  return { number: index + 1, folder: name, slug, title, idea, href: `/learn/${slug}/` };
});

export const projects = [
  {
    slug: 'todo',
    title: 'A list of tasks',
    idea: 'Structs, files and errors, together for the first time.',
    href: '/learn/projects/todo/',
  },
  {
    slug: 'minigrep',
    title: 'Your own grep',
    idea: 'A tool for the terminal, with tests that run the real program.',
    href: '/learn/projects/minigrep/',
  },
  {
    slug: 'chat',
    title: 'A chat room',
    idea: 'Threads and the network: a server for several people.',
    href: '/learn/projects/chat/',
  },
] as const;

export function lesson(number: number) {
  const found = lessons[number - 1];
  if (!found) throw new Error(`There is no lesson ${number}`);
  return found;
}
