import type { Answer, Job } from '@kit/bridge/protocol.ts';
import { Runner } from '@kit/bridge/runner.ts';
import { expect, test, vi } from 'vitest';

/** A worker that echoes, unless it is told to hang. */
function fakeWorkers() {
  const all: { terminate: ReturnType<typeof vi.fn> }[] = [];
  const spawn = () => {
    const worker = {
      onmessage: null as ((event: MessageEvent<Answer>) => void) | null,
      onerror: null,
      terminate: vi.fn(),
      postMessage(job: Job) {
        const text = new TextDecoder().decode(job.input);
        if (text === 'forever') return;
        const data: Answer =
          text === 'panic'
            ? { id: job.id, crash: { kind: 'panic', message: 'boom', where: 'lib.rs:1:1' } }
            : { id: job.id, output: job.input, ms: 1 };
        queueMicrotask(() => worker.onmessage?.({ data } as MessageEvent<Answer>));
      },
    };
    all.push(worker);
    return worker as unknown as Worker;
  };
  return { all, spawn };
}

test('answers, and reuses the worker', async () => {
  const { all, spawn } = fakeWorkers();
  const runner = new Runner('/x.wasm', spawn);
  expect(await Promise.all([runner.text('a'), runner.text('b')])).toEqual(['a', 'b']);
  expect(all).toHaveLength(1);
});

test('brings a crash back with its place', async () => {
  const runner = new Runner('/x.wasm', fakeWorkers().spawn);
  await expect(runner.text('panic')).rejects.toMatchObject({
    kind: 'panic',
    message: 'boom',
    where: 'lib.rs:1:1',
  });
});

test('cuts an endless loop and starts again', async () => {
  const { all, spawn } = fakeWorkers();
  const runner = new Runner('/x.wasm', spawn);
  await expect(runner.text('forever', 20)).rejects.toMatchObject({ kind: 'timeout' });
  expect(all[0]?.terminate).toHaveBeenCalledOnce();
  expect(await runner.text('again')).toBe('again');
  expect(all).toHaveLength(2);
});

test('stop settles whatever was waiting', async () => {
  const runner = new Runner('/x.wasm', fakeWorkers().spawn);
  const waiting = expect(runner.text('forever')).rejects.toMatchObject({ message: 'stopped' });
  runner.stop();
  await waiting;
});
