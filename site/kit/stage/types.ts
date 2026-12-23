/** What the stage gives to every demo. */
export interface DemoProps {
  /** Address of the module; empty when the demo is a recording. */
  wasm: string;
  /** True when the visitor asked for less movement. */
  still: boolean;
}
