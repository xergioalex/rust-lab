/** Where a lesson lives, from its number. */
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { brand } from './brand.ts';

const folder = resolve(process.cwd(), '../src');

export function lesson(number: number): { title: string; href: string } {
  const prefix = String(number).padStart(2, '0');
  const name = readdirSync(folder).find((entry) => entry.startsWith(`${prefix}_`));
  if (!name) throw new Error(`There is no lesson ${number}`);
  const title = readFileSync(resolve(folder, name, 'README.md'), 'utf8').match(/^# (.+)$/m)?.[1];
  return { title: title ?? name, href: `${brand.repository}/tree/main/src/${name}` };
}
