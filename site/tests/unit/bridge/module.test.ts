import { readFileSync } from 'node:fs';
import { Crash } from '@kit/bridge/crash.ts';
import { LabModule } from '@kit/bridge/module.ts';
import { describe, expect, test } from 'vitest';

const open = (name: string) =>
  new LabModule(
    new WebAssembly.Module(
      readFileSync(new URL(`../../fixtures/bridge/${name}.wasm`, import.meta.url)),
    ),
  );

function crash(work: () => unknown): Crash {
  try {
    work();
  } catch (error) {
    if (error instanceof Crash) return error;
    throw error;
  }
  throw new Error('It did not crash');
}

describe.each(['rust-probe', 'blood-probe'])('%s', (name) => {
  test('carries text both ways, even empty', () => {
    const module = open(name);
    expect(module.text('')).toBe('echo: ');
    expect(module.text('ñandú 🦀')).toBe('echo: ñandú 🦀');
  });

  test('asks again when the answer is longer than the buffer', () => {
    const long = 'x'.repeat(200_000);
    expect(open(name).text(long)).toBe(`echo: ${long}`);
  });

  test('works again after a crash', () => {
    const module = open(name);
    crash(() => module.text('panic'));
    expect(module.text('back')).toBe('echo: back');
  });
});

describe('Rust failures', () => {
  test('a panic brings its message and its line', () => {
    const error = crash(() => open('rust-probe').text('panic'));
    expect(error.kind).toBe('panic');
    expect(error.message).toBe('asked to panic, with ñ and 🦀');
    expect(error.where).toMatch(/lib\.rs:\d+:\d+$/);
  });

  test('an index out of bounds is a panic too', () => {
    expect(crash(() => open('rust-probe').text('index')).message).toContain('the len is 0');
  });

  test('an impossible size and an exhausted memory both stop cleanly', () => {
    expect(crash(() => open('rust-probe').text('memory')).message).toBe('capacity overflow');
    expect(crash(() => open('rust-probe').text('exhaust')).kind).toMatch(/panic|trap/);
  });

  test('reads the answer after the memory grew', () => {
    expect(open('rust-probe').text('grow')).toHaveLength(3_000_000);
  });
});

// 90 does not fit in `Percent`; Blood 0.0.19 reports a broken type rule this way.
test('a Blood trap says what failed', () => {
  const error = crash(() => open('blood-probe').text('panic'));
  expect(error.kind).toBe('trap');
  expect(error.message).toBe('failed assertion');
});

describe.each(['rust-probe-world', 'blood-probe'])('the world of %s', (name) => {
  test('starts, advances and draws', () => {
    const world = open(name).simulate([1, 2, 3, 4]);
    world.step([2]);
    world.step([3]);
    expect([...world.draw()]).toEqual([6, 7, 8, 9]);
  });

  test('ends after a crash or a stop', () => {
    const world = open(name).simulate([1, 2, 3, 4]);
    expect(crash(() => world.step([]))).toBeInstanceOf(Crash);
    expect(crash(() => world.draw()).message).toBe('the simulation already ended');
  });
});

test('refuses a module that asks for host functions', () => {
  // (module (import "a" "b" (func)))
  const bytes = new Uint8Array([
    0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 2, 7, 1, 1, 97, 1, 98, 0, 0,
  ]);
  expect(() => new LabModule(new WebAssembly.Module(bytes))).toThrow('asks for b');
});
