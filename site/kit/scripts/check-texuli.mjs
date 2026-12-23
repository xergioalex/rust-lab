/**
 * Keeps the interface inside Texuli: public imports, no second interface
 * library, no hand-made controls, no loose colors in styles.
 */
import { globSync, readFileSync } from 'node:fs';

const OTHER_LIBRARIES =
  /from\s+['"](clsx|tailwind-merge|tailwind-variants|bits-ui|melt|@melt-ui\/[^'"]*|flowbite[^'"]*|@skeletonlabs\/[^'"]*|daisyui|shadcn[^'"]*)['"]/;
const PRIVATE_IMPORT = /['"](?:texuli|@texuli\/[a-z]+)\/(?:src|dist)\//;
const CONTROL = /<(button|input|select|textarea|dialog|progress|meter)[\s>]/;
const COLOR = /#[0-9a-f]{3,8}\b|\b(?:rgb|hsl|oklch|lab|lch)a?\(/i;

/** Every token that Texuli and the brand define. */
export const definedTokens = () =>
  new Set(
    globSync([
      'src/styles/generated/brand.css',
      'node_modules/@texuli/{tokens,astro}/dist/**/*.css',
      'node_modules/texuli/dist/**/*.css',
    ]).flatMap((name) => readFileSync(name, 'utf8').match(/--tx-[\w-]+(?=\s*:)/g) ?? []),
  );

/** Returns the problems of one file as `line: reason`. */
export function inspect(name, text, tokens) {
  const problems = [];
  const lines = text.split('\n');
  let inStyle = name.endsWith('.css');
  let inScript = false;
  lines.forEach((line, index) => {
    const report = (reason) => problems.push(`${name}:${index + 1}: ${reason}`);
    if (/<style/.test(line)) inStyle = true;
    if (/<script/.test(line)) inScript = true;
    if (OTHER_LIBRARIES.test(line)) report('uses another interface library');
    if (PRIVATE_IMPORT.test(line)) report('imports a private Texuli path');
    const control = !inScript && !inStyle && /\.(svelte|astro)$/.test(name) && line.match(CONTROL);
    if (control) report(`has a hand-made <${control[1]}>; use the Texuli component`);
    if (inStyle && COLOR.test(line)) report('has a loose color; use a Texuli token');
    for (const [, token] of tokens ? line.matchAll(/var\((--tx-[\w-]+)\)/g) : []) {
      if (!tokens.has(token)) report(`uses ${token}, which does not exist`);
    }
    if (/<\/style>/.test(line)) inStyle = false;
    if (/<\/script>/.test(line)) inScript = false;
  });
  return problems;
}

const read = (pattern) => {
  const tokens = definedTokens();
  return globSync(pattern).flatMap((name) => inspect(name, readFileSync(name, 'utf8'), tokens));
};

if (
  process.argv[1] === new URL(import.meta.url).pathname ||
  process.argv[1]?.endsWith('/check-texuli.mjs')
) {
  if (process.argv.includes('--self-test')) {
    const found = read('tests/fixtures/texuli/broken.*').length;
    if (found < 4) {
      console.error(`The broken fixture should give at least 4 problems; it gave ${found}`);
      process.exit(1);
    }
    console.log(`ok self-test: ${found} problems found in the broken fixture`);
  } else {
    const problems = read('{src,kit}/**/*.{svelte,astro,css,ts}').filter(
      (problem) => !problem.startsWith('src/styles/generated/'),
    );
    for (const problem of problems) console.error(problem);
    if (problems.length > 0) process.exit(1);
    console.log('ok the interface uses only Texuli');
  }
}
