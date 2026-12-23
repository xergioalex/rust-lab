import { Crash, Runner } from '../bridge/index.ts';

/** A module whose last result the page can show. The newest input always wins. */
export class Program {
  output = $state.raw<Uint8Array | undefined>();
  crash = $state.raw<Crash | undefined>();
  ms = $state<number | undefined>();
  running = $state(false);

  readonly #url: () => string;
  #runner: Runner | undefined;
  #next: { input: Uint8Array } | undefined;

  constructor(url: () => string) {
    this.#url = url;
  }

  get text(): string {
    return this.output ? new TextDecoder().decode(this.output) : '';
  }

  run(input: string | Uint8Array): void {
    this.#next = { input: typeof input === 'string' ? new TextEncoder().encode(input) : input };
    if (!this.#busy) void this.#work();
  }

  /** Time of one run, without showing it. */
  async measure(input: string): Promise<number> {
    this.#runner ??= new Runner(this.#url());
    return (await this.#runner.bytes(new TextEncoder().encode(input))).ms;
  }

  close(): void {
    this.#next = undefined;
    this.#runner?.stop();
  }

  // Kept apart from `running`, so an effect that calls `run` does not listen to it.
  #busy = false;

  async #work(): Promise<void> {
    this.#busy = true;
    this.running = true;
    this.#runner ??= new Runner(this.#url());
    while (this.#next) {
      const { input } = this.#next;
      this.#next = undefined;
      try {
        const { output, ms } = await this.#runner.bytes(input);
        this.output = output;
        this.ms = ms;
        this.crash = undefined;
      } catch (error) {
        this.crash = error instanceof Crash ? error : new Crash('trap', String(error));
      }
    }
    this.#busy = false;
    this.running = false;
  }
}
