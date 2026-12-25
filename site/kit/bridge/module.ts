/**
 * One door for both languages. A module takes bytes and gives bytes back; it
 * asks nothing from the browser, so it cannot touch anything else.
 */
import { Crash, type Exports, explain } from './crash.ts';

type Wasm = (...args: number[]) => number;

const FIRST_CAPACITY = 64 * 1024;

export interface Simulation {
  step(input?: ArrayLike<number>): void;
  /** The picture or data of the current moment. */
  draw(): Uint8Array;
  stop(): void;
}

export class LabModule {
  readonly #module: WebAssembly.Module;
  #exports: Exports | undefined;
  /** Grows with the answers, so a picture is not drawn twice each time. */
  #capacity = FIRST_CAPACITY;

  constructor(module: WebAssembly.Module) {
    const imports = WebAssembly.Module.imports(module);
    if (imports.length > 0) {
      throw new Error(`The module asks for ${imports.map((i) => i.name).join(', ')}`);
    }
    this.#module = module;
  }

  bytes(input: Uint8Array): Uint8Array {
    return this.#guard((exports) => {
      const source = this.#write(exports, input);
      try {
        return this.#read(exports, (out, capacity) =>
          this.#fn(exports, 'lab_run')(source, input.length, out, capacity),
        );
      } finally {
        if (this.#exports) this.#free(exports, source, input.length);
      }
    });
  }

  text(input: string): string {
    return new TextDecoder().decode(this.bytes(new TextEncoder().encode(input)));
  }

  simulate(config: ArrayLike<number> = []): Simulation {
    return this.#guard((exports) => {
      // Some languages keep the world inside the module. Others have no global state, so
      // there the world lives in a buffer that we own and lend for each call.
      const size = exports.lab_state_size ? this.#fn(exports, 'lab_state_size')() >>> 0 : 0;
      const world = size > 0 ? [this.#alloc(exports, size * 4), size] : [];
      const send = (name: string, values: ArrayLike<number>) => {
        const data = Float32Array.from(values);
        const ptr = this.#write(exports, new Uint8Array(data.buffer));
        this.#fn(exports, name)(...world, ptr, data.length);
        this.#free(exports, ptr, data.byteLength);
      };
      send('lab_start', config);
      const alive = () => {
        if (this.#exports !== exports) throw new Crash('trap', 'the simulation already ended');
      };
      return {
        step: (input = []) =>
          this.#guard(() => {
            alive();
            send('lab_step', input);
          }),
        draw: () =>
          this.#guard(() => {
            alive();
            return this.#read(exports, (out, capacity) =>
              this.#fn(exports, 'lab_draw')(...world, out, capacity),
            );
          }),
        stop: () => {
          if (this.#exports === exports) this.#exports = undefined;
        },
      };
    });
  }

  /** After a crash the memory cannot be trusted: the next call starts clean. */
  #guard<T>(work: (exports: Exports) => T): T {
    const exports = this.#start();
    try {
      return work(exports);
    } catch (error) {
      this.#exports = undefined;
      throw explain(exports, error);
    }
  }

  #start(): Exports {
    if (!this.#exports) {
      const exports = new WebAssembly.Instance(this.#module, {}).exports as Exports;
      if (exports.__wasm_call_ctors) this.#fn(exports, '__wasm_call_ctors')();
      this.#exports = exports;
    }
    return this.#exports;
  }

  #fn(exports: Exports, name: string): Wasm {
    const fn = exports[name];
    if (typeof fn !== 'function') throw new Error(`The module has no ${name}`);
    return fn as Wasm;
  }

  #alloc(exports: Exports, size: number): number {
    const ptr = exports.lab_alloc
      ? this.#fn(exports, 'lab_alloc')(size)
      : this.#fn(exports, 'blood_alloc')(Math.max(size, 1), 16);
    if (ptr === 0) throw new Crash('trap', 'out of memory');
    return ptr >>> 0;
  }

  #free(exports: Exports, ptr: number, size: number): void {
    if (exports.lab_free) this.#fn(exports, 'lab_free')(ptr, size);
    else this.#fn(exports, 'blood_free')(ptr);
  }

  #write(exports: Exports, data: Uint8Array): number {
    const ptr = this.#alloc(exports, data.length);
    new Uint8Array(exports.memory.buffer, ptr, data.length).set(data);
    return ptr;
  }

  /** Asks once; if the answer did not fit, asks again with the exact size. */
  #read(exports: Exports, fill: (out: number, capacity: number) => number): Uint8Array {
    for (;;) {
      const capacity = this.#capacity;
      const out = this.#alloc(exports, capacity);
      const length = fill(out, capacity) >>> 0;
      // The memory may have grown during the call, so the view is made now.
      const answer =
        length <= capacity ? new Uint8Array(exports.memory.buffer, out, length).slice() : undefined;
      this.#free(exports, out, capacity);
      if (answer) return answer;
      this.#capacity = length;
    }
  }
}

const cache = new Map<string, Promise<WebAssembly.Module>>();

/** Downloads and compiles a module once per page. */
export async function load(url: string): Promise<LabModule> {
  let compiled = cache.get(url);
  if (!compiled) {
    compiled = compile(url);
    cache.set(url, compiled);
    compiled.catch(() => cache.delete(url));
  }
  return new LabModule(await compiled);
}

async function compile(url: string): Promise<WebAssembly.Module> {
  if (typeof WebAssembly === 'undefined') throw new Error('This browser has no WebAssembly');
  const response = await fetch(url);
  if (!response.ok) throw new Error(`The module did not load (${response.status})`);
  const bytes = await response.arrayBuffer();
  return WebAssembly.compile(packed(bytes) ? await unpack(bytes) : bytes);
}

/** Some servers unpack a `.gz` file on the way and some do not, so the first bytes decide. */
function packed(bytes: ArrayBuffer): boolean {
  const [first, second] = new Uint8Array(bytes, 0, Math.min(2, bytes.byteLength));
  return first === 0x1f && second === 0x8b;
}

function unpack(bytes: ArrayBuffer): Promise<ArrayBuffer> {
  const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}
