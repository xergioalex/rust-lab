/** The JavaScript corner of the duel: the same work as `demos/fever/duel/src/lib.rs`. */

function planets(steps: number): string {
  const count = 5;
  const place = new Float64Array(count * 3);
  const speed = new Float64Array(count * 3);
  const mass = [40, 0.04, 0.012, 0.0017, 0.002];
  for (let i = 1; i < count; i++) {
    const far = i * 6;
    place.set([far, far / 10, far / 20], i * 3);
    speed[i * 3 + 1] = Math.sqrt(40 / far);
  }
  const get = (list: Float64Array, i: number) => list[i] as number;
  for (let step = 0; step < steps; step++) {
    for (let i = 0; i < count; i++) {
      for (let j = i + 1; j < count; j++) {
        const x = get(place, i * 3) - get(place, j * 3);
        const y = get(place, i * 3 + 1) - get(place, j * 3 + 1);
        const z = get(place, i * 3 + 2) - get(place, j * 3 + 2);
        const square = x * x + y * y + z * z;
        const pull = 0.001 / (square * Math.sqrt(square));
        const [mi, mj] = [(mass[i] as number) * pull, (mass[j] as number) * pull];
        speed[i * 3] = get(speed, i * 3) - x * mj;
        speed[i * 3 + 1] = get(speed, i * 3 + 1) - y * mj;
        speed[i * 3 + 2] = get(speed, i * 3 + 2) - z * mj;
        speed[j * 3] = get(speed, j * 3) + x * mi;
        speed[j * 3 + 1] = get(speed, j * 3 + 1) + y * mi;
        speed[j * 3 + 2] = get(speed, j * 3 + 2) + z * mi;
      }
    }
    for (let k = 0; k < count * 3; k++) place[k] = get(place, k) + 0.001 * get(speed, k);
  }
  return get(place, 3).toFixed(6);
}

function primes(limit: number): string {
  const crossed = new Uint8Array(limit);
  let count = 0;
  for (let n = 2; n < limit; n++) {
    if (crossed[n]) continue;
    count++;
    for (let multiple = n * n; multiple < limit; multiple += n) crossed[multiple] = 1;
  }
  return String(count);
}

function sort(count: number): string {
  const numbers = new Uint32Array(count);
  let dice = 7;
  for (let i = 0; i < count; i++) {
    dice ^= dice << 13;
    dice ^= dice >>> 17;
    dice ^= dice << 5;
    numbers[i] = dice;
  }
  numbers.sort();
  return [1, 2, 3].map((part) => numbers[Math.floor((count * part) / 4)] ?? 0).join(' ');
}

export const rivals: Record<string, (rest: string) => string> = {
  planets: (rest) => planets(Number(rest)),
  primes: (rest) => primes(Number(rest)),
  sort: (rest) => sort(Number(rest)),
  capitals: (rest) => rest.toUpperCase(),
};
