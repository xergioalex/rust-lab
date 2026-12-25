/** When the content of a page changed for the last time, according to Git. */
import { execFileSync } from 'node:child_process';
import { globSync } from 'node:fs';
import { resolve } from 'node:path';

const root = resolve(import.meta.dirname, '../..');
const git = (...args) => execFileSync('git', args, { cwd: root, encoding: 'utf8' }).trim();
/** In a copy without history every date would be the same, and false. */
const complete = (() => {
  try {
    return git('rev-parse', '--is-shallow-repository') === 'false';
  } catch {
    return false;
  }
})();

function filesOf(path) {
  const [section = '', name = '', project = ''] = path.split('/').filter(Boolean);
  if (section === 'demos' && name) {
    const [wing] = globSync(`site/src/demos/*/${name}`, { cwd: root }).map(
      (each) => each.split('/')[3],
    );
    return ['demos', 'site/src/demos', 'site/docs/demos'].map(
      (folder) => `${folder}/${wing}/${name}${folder.includes('docs') ? '.md' : ''}`,
    );
  }
  if (project) return [`projects/${project}`];
  if (section === 'learn' && name) {
    return globSync(`src/??_${name.replaceAll('-', '_')}`, { cwd: root });
  }
  if (section === 'demos') return ['site/src/demos'];
  return section ? [`site/src/pages/${section}*`] : ['site/src/pages/index.astro'];
}

/** @returns {string | undefined} */
export function lastChange(path) {
  if (!complete) return undefined;
  return git('log', '-1', '--format=%cI', '--', ...filesOf(path)) || undefined;
}
