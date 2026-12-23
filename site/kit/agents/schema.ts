/** Structured data. Only things that the visitor can also see. */
import { brand } from '@/brand.ts';

export const author = { '@type': 'Person', name: brand.author.name, url: brand.author.url };
export const website = { '@type': 'WebSite', name: brand.name, url: `${brand.site}/` };
const at = (path: string) => new URL(path, brand.site).href;

/** The road from the first page to this one. */
export const breadcrumbs = (steps: readonly (readonly [name: string, path: string])[]) => ({
  '@type': 'BreadcrumbList',
  itemListElement: [[brand.name, '/'] as const, ...steps].map(([name, path], index) => ({
    '@type': 'ListItem',
    position: index + 1,
    name,
    item: at(path),
  })),
});

export const list = (name: string, items: readonly { title: string; path: string }[]) => ({
  '@type': 'ItemList',
  name,
  numberOfItems: items.length,
  itemListElement: items.map(({ title, path }, index) => ({
    '@type': 'ListItem',
    position: index + 1,
    name: title,
    url: at(path),
  })),
});

export const resource = (name: string, description: string, path: string, kind: string) => ({
  '@type': 'LearningResource',
  name,
  description,
  url: at(path),
  learningResourceType: kind,
  inLanguage: 'en',
  isAccessibleForFree: true,
  license: `${brand.repository}/blob/main/LICENSE`,
  isPartOf: website,
  author,
});
