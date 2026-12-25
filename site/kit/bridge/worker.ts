import { Crash } from './crash.ts';
import { load } from './module.ts';
import type { Answer, Job } from './protocol.ts';

addEventListener('message', async ({ data }: MessageEvent<Job>) => {
  let answer: Answer;
  try {
    const module = await load(data.url);
    const start = performance.now();
    const output = module.bytes(data.input);
    answer = { id: data.id, output, ms: performance.now() - start };
  } catch (error) {
    const { kind, message, where } =
      error instanceof Crash ? error : new Crash('trap', (error as Error).message);
    answer = { id: data.id, crash: { kind, message, where } };
  }
  postMessage(answer);
});
