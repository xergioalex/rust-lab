/** How the visitor sees the result of a demo. */
export type DemoKind = 'live' | 'recorded';

export interface DemoMeta {
  slug: string;
  wing: string;
  /** Position inside the wing, from 1. */
  order: number;
  title: string;
  /** One sentence: the idea the visitor leaves with. */
  idea: string;
  kind: DemoKind;
  /** Lesson numbers that go deeper. */
  lessons: number[];
  /** Slug of the same demo in the other language's lab. */
  twin?: string;
  /** The "break it" exercise. */
  challenge: string;
  sources?: { label: string; href: string }[];
}

/** What the build script writes about each module. */
export interface ModuleInfo {
  bytes: number;
  gzip: number;
  sha256: string;
  toolchain: string;
  /** Too big for one file of most hosts, so it is stored as `.wasm.gz`. */
  packed?: boolean;
}
