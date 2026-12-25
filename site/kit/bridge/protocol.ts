import type { CrashKind } from './crash.ts';

export interface Job {
  id: number;
  url: string;
  input: Uint8Array;
}

export type Answer =
  | { id: number; output: Uint8Array; ms: number }
  | { id: number; crash: { kind: CrashKind; message: string; where: string | undefined } };
