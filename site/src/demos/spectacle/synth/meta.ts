import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'synth',
  wing: 'spectacle',
  order: 3,
  title: 'A synthesizer in Rust',
  idea: 'A function that returns numbers. If you send 44,100 per second to a speaker, it is music.',
  kind: 'live',
  lessons: [7, 8],
  twin: 'synth',
  challenge:
    'Close the filter almost completely and raise the whistle. Then play the melody and open it little by little.',
  sources: [
    {
      label: 'PolyBLEP oscillator',
      href: 'https://www.martin-finke.de/articles/audio-plugins-018-polyblep-oscillator/',
    },
    {
      label: 'A state variable filter, Cytomic',
      href: 'https://cytomic.com/files/dsp/SvfLinearTrapOptimised2.pdf',
    },
    {
      label: 'Web Audio API',
      href: 'https://developer.mozilla.org/en-US/docs/Web/API/Web_Audio_API',
    },
  ],
};
