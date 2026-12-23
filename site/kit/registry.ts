/** Every demo of the lab, found by its files. */
import manifest from '@/generated/wasm.json';
import { wings } from '@/wings.ts';
import type { DemoMeta, ModuleInfo } from './types.ts';

const found = import.meta.glob<{ meta: DemoMeta }>('/src/demos/*/*/meta.ts', { eager: true });
const place = (wing: string) => wings.findIndex((w) => w.slug === wing);

export const demos: DemoMeta[] = Object.values(found)
  .map(({ meta }) => meta)
  .sort((a, b) => place(a.wing) - place(b.wing) || a.order - b.order);

export const byWing = wings
  .map((wing) => ({ ...wing, demos: demos.filter((demo) => demo.wing === wing.slug) }))
  .filter((wing) => wing.demos.length > 0);

export const address = (demo: DemoMeta): string => `/demos/${demo.slug}/`;

export const moduleInfo = (slug: string): ModuleInfo | undefined =>
  (manifest as Record<string, ModuleInfo>)[slug];

export function neighbors(slug: string): { previous?: DemoMeta; next?: DemoMeta } {
  const index = demos.findIndex((demo) => demo.slug === slug);
  return { previous: demos[index - 1], next: demos[index + 1] };
}
