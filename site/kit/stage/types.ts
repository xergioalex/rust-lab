export interface RecordedStep {
  id: string;
  title: string;
  file: string;
  source: string;
  command: string;
  expect: 'accepted' | 'refused';
  code?: string;
  exit: number;
  output: string;
}

/** What the real tools answered on a given day. */
export interface Recording {
  toolchain: string;
  date: string;
  steps: RecordedStep[];
}

/** What the stage gives to every demo. */
export interface DemoProps {
  /** Address of the module; empty when the demo is a recording. */
  wasm: string;
  /** True when the visitor asked for less movement. */
  still: boolean;
  recording?: Recording;
}
