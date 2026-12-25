import { perspective } from './gl.ts';

export type V3 = [number, number, number];
export const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
export const cross = (a: V3, b: V3): V3 => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];
export const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
export const unit = (a: V3): V3 => {
  const l = Math.hypot(...a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};

export interface Camera {
  eye: V3;
  ahead: V3;
  right: V3;
  up: V3;
  lens: [number, number];
  /** World to screen, column-major. */
  view: number[];
  /** The direction under a point of the screen, from 0 to 1. */
  ray(x: number, y: number): V3;
}

export function look(
  eye: V3,
  target: V3,
  fov: number,
  aspect: number,
  near = 0.02,
  far = 100,
): Camera {
  const ahead = unit(add(target, eye, -1));
  const right = unit(cross(ahead, [0, 1, 0]));
  const up = cross(right, ahead);
  const tall = Math.tan(fov / 2);
  const lens: [number, number] = [tall * aspect, tall];
  const p = perspective(fov, aspect, near, far);
  const m = [0, 1, 2].flatMap((k) => [
    right[k] as number,
    up[k] as number,
    -(ahead[k] as number),
    0,
  ]);
  m.push(-dot(right, eye), -dot(up, eye), dot(ahead, eye), 1);
  const view = Array.from({ length: 16 }, (_, k) => {
    let sum = 0;
    for (let i = 0; i < 4; i++)
      sum += (p[(k % 4) + i * 4] as number) * (m[(k >> 2) * 4 + i] as number);
    return sum;
  });
  const ray = (x: number, y: number) =>
    unit(add(add(ahead, right, (x * 2 - 1) * lens[0]), up, (1 - y * 2) * lens[1]));
  return { eye, ahead, right, up, lens, view, ray };
}

/** Where a ray meets the floor `y = height`, or null when it looks at the sky. */
export const floor = (camera: Camera, x: number, y: number, height = 0): V3 | null => {
  const d = camera.ray(x, y);
  const t = (height - camera.eye[1]) / d[1];
  return t > 0 && t < 1e4 ? add(camera.eye, d, t) : null;
};
