import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'image-darkroom',
  wing: 'data',
  order: 2,
  title: 'Darkroom',
  idea: 'Open a photo, change it and save it, without sending it to anyone.',
  kind: 'live',
  lessons: [7, 8, 11],
  twin: 'image-darkroom',
  challenge:
    'Save the same photo as JPEG with quality 90 and with quality 10. How much do you save, and where do you start to notice?',
  sources: [
    { label: 'The image crate', href: 'https://docs.rs/image/latest/image/' },
    {
      label: 'The WebP mistake of 2023, CVE-2023-4863',
      href: 'https://nvd.nist.gov/vuln/detail/CVE-2023-4863',
    },
  ],
};
