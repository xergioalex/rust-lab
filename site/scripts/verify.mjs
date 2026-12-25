/** Runs every check. The slow ones do not depend on each other, so they run together. */
import { spawn } from 'node:child_process';

const run = (name, command, ...args) =>
  new Promise((resolve) => {
    const started = Date.now();
    const child = spawn(command, args, { env: { ...process.env, FORCE_COLOR: '0' } });
    let output = '';
    child.stdout.on('data', (data) => (output += data));
    child.stderr.on('data', (data) => (output += data));
    child.on('close', (code) => {
      const seconds = ((Date.now() - started) / 1000).toFixed(1);
      console.log(`${code === 0 ? 'ok  ' : 'FAIL'} ${name} (${seconds}s)`);
      if (code !== 0) console.log(output.slice(-6000));
      resolve(code === 0);
    });
  });

const tool = (name, ...args) => run(name, 'pnpm', 'exec', ...args);

const results = [await tool('generate types', 'astro', 'sync')];
results.push(
  ...(await Promise.all([
    tool('lint', 'biome', 'check', '--error-on-warnings'),
    tool('types', 'astro', 'check'),
    tool(
      'svelte types',
      'svelte-check',
      '--tsconfig',
      './tsconfig.json',
      '--fail-on-warnings',
      '--output',
      'human',
    ),
    run('design systems', 'node', 'kit/scripts/brand.mjs', '--check'),
    run('lesson output', 'node', 'scripts/lesson-output.mjs', '--check'),
    run('kit', 'node', 'scripts/check-kit.mjs'),
    run('texuli', 'node', 'scripts/check-texuli.mjs'),
    tool('unit tests', 'vitest', 'run'),
    tool('build', 'astro', 'build'),
  ])),
);
results.push(
  ...(await Promise.all([
    run('claims', 'node', 'scripts/check-claims.mjs'),
    run('search engines and agents', 'node', 'scripts/check-seo.mjs'),
    run('docs', 'node', 'scripts/generate-docs.mjs', '--check'),
  ])),
);
process.exit(results.every(Boolean) ? 0 : 1);
