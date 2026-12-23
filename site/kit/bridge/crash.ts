/** Blood's runtime failures, by code (Blood 0.0.19, `std.test.TrapKind`). */
const BLOOD_TRAPS = [
  'integer overflow',
  'division by zero',
  'shift out of bounds',
  'index out of bounds',
  'broken requirement',
  'broken promise about the result',
  'arena out of memory',
  'step budget exceeded',
  'failed assertion',
  'cut inside a character',
  'heap budget exceeded',
  'callback on another thread',
  'host memory limit',
  'host depth limit',
  'copy budget exceeded',
  'host step limit',
  'read from an empty buffer',
  'use after free',
  'double free',
  'change while being viewed',
  'deadlock',
];

export type CrashKind = 'panic' | 'trap' | 'timeout';

/** A demo that stopped on purpose or by accident, with a readable reason. */
export class Crash extends Error {
  readonly kind: CrashKind;
  readonly where: string | undefined;

  constructor(kind: CrashKind, message: string, where?: string) {
    super(message);
    this.name = 'Crash';
    this.kind = kind;
    this.where = where;
  }
}

export type Exports = Record<string, unknown> & { memory: WebAssembly.Memory };

function textAt(memory: WebAssembly.Memory, ptr: number, len: number): string {
  if (len === 0 || ptr + len > memory.buffer.byteLength) return '';
  return new TextDecoder().decode(new Uint8Array(memory.buffer, ptr, len));
}

function call(exports: Exports, name: string): number | undefined {
  const fn = exports[name];
  return typeof fn === 'function' ? fn() >>> 0 : undefined;
}

function rustPanic(exports: Exports): Crash | undefined {
  const len = call(exports, 'lab_panic_len');
  if (!len) return undefined;
  const report = textAt(exports.memory, call(exports, 'lab_panic_ptr') ?? 0, len);
  // "panicked at src/lib.rs:7:20:\nthe message"
  const parts = report.match(/^panicked at (.+?):\n([\s\S]*)$/);
  return new Crash('panic', parts?.[2] ?? report, parts?.[1]);
}

function bloodTrap(exports: Exports): Crash | undefined {
  const ptr = call(exports, '__blood_last_trap_ptr');
  if (!ptr || ptr + 16 > exports.memory.buffer.byteLength) return undefined;
  const view = new DataView(exports.memory.buffer, ptr, 16);
  const code = view.getUint32(0, true);
  if (code === 0) return undefined;
  const name = textAt(exports.memory, view.getUint32(8, true), view.getUint32(12, true));
  return new Crash('trap', BLOOD_TRAPS[code - 1] ?? `trap ${code}`, name || undefined);
}

/** Finds the most useful explanation the module left behind. */
export function explain(exports: Exports, error: unknown): Crash {
  if (error instanceof Crash) return error;
  const known = rustPanic(exports) ?? bloodTrap(exports);
  if (known) return known;
  const message = error instanceof Error ? error.message : String(error);
  if (error instanceof RangeError || /call stack/i.test(message)) {
    return new Crash('trap', 'the call stack ran out of space');
  }
  return new Crash('trap', message);
}
