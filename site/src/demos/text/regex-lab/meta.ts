import type { DemoMeta } from '@kit/types.ts';

export const meta: DemoMeta = {
  slug: 'regex-lab',
  wing: 'text',
  order: 2,
  title: 'Regex lab',
  idea: 'Some patterns can freeze a program for years. This engine promises that it will not happen.',
  kind: 'live',
  lessons: [11],
  twin: 'regex-lab',
  challenge: 'Press the race button. JavaScript stops when it passes 150 ms. At which length?',
  sources: [
    {
      label: 'The regex crate and untrusted input',
      href: 'https://docs.rs/regex/latest/regex/#untrusted-input',
    },
    {
      label: 'Regular Expression Matching Can Be Simple And Fast (Russ Cox)',
      href: 'https://swtch.com/~rsc/regexp/regexp1.html',
    },
    {
      label: 'The Cloudflare outage of July 2, 2019',
      href: 'https://blog.cloudflare.com/details-of-the-cloudflare-outage-on-july-2-2019/',
    },
  ],
};
