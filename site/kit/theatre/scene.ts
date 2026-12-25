import type { Sound } from './sound.ts';

/** What a scene offers to the frame around it, and what it gets back. */
export type Control =
  | {
      kind: 'choice';
      id: string;
      label: string;
      value: string;
      options: { value: string; label: string }[];
    }
  | {
      kind: 'dial';
      id: string;
      label: string;
      value: number;
      min: number;
      max: number;
      step: number;
    }
  | { kind: 'text'; id: string; label: string; value: string; max: number }
  | { kind: 'action'; id: string; label: string };

export interface Pointer {
  /** From 0 to 1, from the top left corner. */
  x: number;
  y: number;
  /** How far it moved since the last picture. */
  dx: number;
  dy: number;
  down: boolean;
  /** Pressed since the last picture. */
  pressed: boolean;
  /** Nobody has touched the scene for a while, so it plays alone. */
  idle: boolean;
  wheel: number;
}

export interface Fact {
  label: string;
  value: string;
}

export interface Scene {
  controls: Control[];
  resize(width: number, height: number): void;
  /** `dt` is in seconds. */
  frame(time: number, dt: number, pointer: Pointer): void;
  set(id: string, value: string | number): void;
  /** Pictures per second, when the scene paints slower than the screen. */
  rate?(): number;
  /** Two or three numbers, measured now. */
  facts(): Fact[];
  dispose(): void;
}

export interface Room {
  small: boolean;
  sound: Sound;
}

export type Create = (canvas: HTMLCanvasElement, room: Room) => Promise<Scene>;

// biome-ignore lint/suspicious/noExplicitAny: every engine exports its own functions
export type Engine = Record<string, any> & { memory: WebAssembly.Memory };

export async function load(name: string): Promise<Engine> {
  const { instance } = await WebAssembly.instantiateStreaming(fetch(`/scenes/${name}.wasm`));
  return instance.exports as Engine;
}

/** The median of the last times, so one slow picture does not move the number. */
export class Clock {
  private times: number[] = [];
  run<T>(work: () => T): T {
    const start = performance.now();
    const result = work();
    this.add(performance.now() - start);
    return result;
  }
  add(time: number) {
    this.times.push(time);
    if (this.times.length > 45) this.times.shift();
  }
  clear() {
    this.times = [];
  }
  get ms() {
    const sorted = [...this.times].sort((a, b) => a - b);
    return sorted[sorted.length >> 1] ?? 0;
  }
  toString() {
    return `${this.ms.toFixed(1)} ms`;
  }
}

/**
 * Draws a word into a mask of one byte per point. With `apart`, the value of a point
 * says to which letter it belongs: 128 for the first one, and more for the next.
 */
export function drawWord(word: string, width: number, height: number, apart = false): Uint8Array {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const pen = canvas.getContext('2d', { willReadFrequently: true });
  const mask = new Uint8Array(width * height);
  if (!pen) return mask;
  let size = height * 1.05;
  const font = () => `900 ${size}px "Inter Variable", system-ui, sans-serif`;
  pen.font = font();
  size *= Math.min(1, (width * 0.96) / pen.measureText(word).width);
  pen.font = font();
  pen.textBaseline = 'middle';
  pen.fillStyle = '#fff';
  const letters = apart ? [...word] : [word];
  let x = (width - pen.measureText(word).width) / 2;
  letters.forEach((letter, n) => {
    pen.clearRect(0, 0, width, height);
    pen.fillText(letter, x, height * 0.54);
    x += pen.measureText(letter).width;
    const { data } = pen.getImageData(0, 0, width, height);
    for (let k = 0; k < mask.length; k++) {
      const ink = data[k * 4 + 3] as number;
      if (!apart) mask[k] = ink;
      else if (ink > 127) mask[k] = 128 + Math.floor((n * 127) / letters.length);
    }
  });
  return mask;
}

export const many = (n: number) => Math.round(n).toLocaleString('en-US');
