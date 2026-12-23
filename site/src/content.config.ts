import { defineCollection } from 'astro:content';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import type { Loader } from 'astro/loaders';
import { glob } from 'astro/loaders';

/**
 * The READMEs of a folder of the repository. The page puts its own title and
 * its own link to the next lesson, so those two parts stay out.
 */
const readmes = (folder: string): Loader => ({
  name: `readmes-${folder}`,
  load: async ({ store, renderMarkdown }) => {
    const base = resolve(process.cwd(), '..', folder);
    store.clear();
    for (const entry of readdirSync(base, { withFileTypes: true })) {
      if (!entry.isDirectory()) continue;
      const text = readFileSync(resolve(base, entry.name, 'README.md'), 'utf8');
      const body = text.replace(/^# .+\n/, '').replace(/\n## Next\n[\s\S]*$/, '\n');
      store.set({ id: entry.name, data: {}, body, rendered: await renderMarkdown(body) });
    }
  },
});

export const collections = {
  notes: defineCollection({ loader: glob({ base: './docs/demos', pattern: '*/*.md' }) }),
  lessons: defineCollection({ loader: readmes('src') }),
  projects: defineCollection({ loader: readmes('projects') }),
};
