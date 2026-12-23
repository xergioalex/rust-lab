/** Runs a module away from the page, so an endless loop can be cut. */
import { Crash } from './crash.ts';
import type { Answer, Job } from './protocol.ts';

type WorkerLike = Pick<Worker, 'postMessage' | 'terminate' | 'onmessage' | 'onerror'>;

export interface Run {
  output: Uint8Array;
  /** Time inside the module, without the trip to the worker. */
  ms: number;
}

const spawnWorker = (): WorkerLike =>
  new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' });

export class Runner {
  #worker: WorkerLike | undefined;
  #next = 0;
  readonly #waiting = new Map<number, (result: Run | Crash) => void>();
  readonly #url: string;
  readonly #spawn: () => WorkerLike;

  constructor(url: string, spawn: () => WorkerLike = spawnWorker) {
    this.#url = url;
    this.#spawn = spawn;
  }

  bytes(input: Uint8Array, timeout = 5000): Promise<Run> {
    this.#worker ??= this.#open();
    const id = this.#next++;
    const job: Job = { id, url: this.#url, input };
    return new Promise((resolve, reject) => {
      const timer = setTimeout(
        () => this.#end(new Crash('timeout', `stopped after ${timeout / 1000} s`)),
        timeout,
      );
      this.#waiting.set(id, (result) => {
        clearTimeout(timer);
        this.#waiting.delete(id);
        if (result instanceof Crash) reject(result);
        else resolve(result);
      });
      this.#worker?.postMessage(job);
    });
  }

  async text(input: string, timeout?: number): Promise<string> {
    const { output } = await this.bytes(new TextEncoder().encode(input), timeout);
    return new TextDecoder().decode(output);
  }

  /** Cuts whatever is running. The next call opens a new worker. */
  stop(): void {
    this.#end(new Crash('timeout', 'stopped'));
  }

  #open(): WorkerLike {
    const worker = this.#spawn();
    worker.onmessage = ({ data }: MessageEvent<Answer>) => {
      const result =
        'crash' in data ? new Crash(data.crash.kind, data.crash.message, data.crash.where) : data;
      this.#waiting.get(data.id)?.(result);
    };
    worker.onerror = () => this.#end(new Crash('trap', 'the worker could not start'));
    return worker;
  }

  #end(reason: Crash): void {
    this.#worker?.terminate();
    this.#worker = undefined;
    for (const settle of [...this.#waiting.values()]) settle(reason);
  }
}
