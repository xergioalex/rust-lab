/** Silence until somebody presses the button. Then a loop for the room, and short hits. */
export class Sound {
  #context: AudioContext | null = null;
  #out: GainNode | null = null;
  #music: HTMLAudioElement | null = null;
  #ready = new Map<string, AudioBuffer | null>();
  #last = new Map<string, number>();
  on = false;

  turn(on: boolean, music?: string) {
    this.on = on;
    if (on && !this.#context) {
      this.#context = new AudioContext();
      this.#out = this.#context.createGain();
      this.#out.connect(this.#context.destination);
      if (music) {
        this.#music = new Audio(`/sound/${music}.mp3`);
        this.#music.loop = true;
        this.#music.volume = 0.55;
      }
    }
    if (on) {
      this.#context?.resume();
      this.#music?.play().catch(() => {});
    } else {
      this.#music?.pause();
      this.#context?.suspend();
    }
  }

  /** The same hit does not repeat faster than `every` seconds. */
  hit(name: string, { volume = 1, speed = 1, every = 0.08 } = {}) {
    const [context, out] = [this.#context, this.#out];
    if (!this.on || !context || !out) return;
    const buffer = this.#ready.get(name);
    if (buffer === undefined) {
      this.#ready.set(name, null);
      fetch(`/sound/${name}.mp3`)
        .then((answer) => answer.arrayBuffer())
        .then((data) => context.decodeAudioData(data))
        .then((made) => this.#ready.set(name, made))
        .catch(() => {});
      return;
    }
    if (!buffer || context.currentTime - (this.#last.get(name) ?? -9) < every) return;
    this.#last.set(name, context.currentTime);
    const source = context.createBufferSource();
    const gain = context.createGain();
    source.buffer = buffer;
    source.playbackRate.value = speed;
    gain.gain.value = volume;
    source.connect(gain).connect(out);
    source.start();
  }

  stop() {
    this.#music?.pause();
    this.#context?.close().catch(() => {});
    this.#context = null;
  }
}
