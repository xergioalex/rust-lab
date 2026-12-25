/**
 * Turns a Texuli design-system document into one stylesheet.
 *
 *   node kit/scripts/brand.mjs            write the site's stylesheet
 *   node kit/scripts/brand.mjs --check    validate every brand; fail if the stylesheet is old
 */
import { mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { compileDesignSystem } from '@texuli/tokens/design-system/compile';
import { emitCss } from '@texuli/tokens/design-system/emit';
import { validateDesignSystem } from '@texuli/tokens/design-system/validate';
import { brand } from '../../src/brand.ts';

const folder = new URL('../brands/', import.meta.url);
const target = new URL('../../src/styles/generated/brand.css', import.meta.url);

/** Compiles a document, or throws with every problem found. */
export function compileBrand(document) {
  const { ok, errors } = validateDesignSystem(document);
  if (!ok) throw new Error(errors.map((e) => `${e.code} at ${e.path}`).join('\n'));
  const outputs = [
    ['standard', compileDesignSystem(document)],
    ['high contrast', compileDesignSystem(document, { variant: 'high-contrast' })],
  ];
  for (const [name, output] of outputs) {
    if (!output.ok) throw new Error(`${document.id} (${name}) does not compile`);
    for (const mode of output.modes) {
      const failing = output.report.contrast[mode].filter((pair) => !pair.pass);
      if (failing.length > 0) {
        const pairs = failing.map((p) => `${p.foreground} on ${p.background}: ${p.ratio}`);
        throw new Error(`${document.id} (${name}, ${mode}) lacks contrast\n${pairs.join('\n')}`);
      }
    }
  }
  const [standard, highContrast] = outputs.map(([, output]) => output);
  return [
    // A room is always dark, whatever the visitor prefers for the rest of the site.
    emitCss(standard, { selector: ':root', dark: 'attribute' }).replace(
      ':root[data-tx-mode="dark"] {',
      ':root[data-tx-mode="dark"],\n:root.room.room,\n.lab-room {',
    ),
    emitCss(highContrast, {
      selector: ':root[data-tx-mode="high-contrast"]',
      modes: ['light'],
    }),
  ].join('\n');
}

if (process.argv[1] === new URL(import.meta.url).pathname) {
  const check = process.argv.includes('--check');
  for (const file of readdirSync(folder).filter((name) => name.endsWith('.ds.json'))) {
    const document = JSON.parse(readFileSync(new URL(file, folder), 'utf8'));
    const css = compileBrand(document);
    console.log(`ok ${document.id}: valid, with enough contrast in every mode`);
    if (document.id !== brand.designSystem) continue;
    if (!check) {
      mkdirSync(dirname(target.pathname), { recursive: true });
      writeFileSync(target, css);
    } else if (readFileSync(target, 'utf8') !== css) {
      console.error('brand.css is old. Run: node kit/scripts/brand.mjs');
      process.exit(1);
    }
  }
}
