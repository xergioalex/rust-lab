/** Questions that people ask before they start. The answers are visible on the first page. */
export const questions = [
  {
    question: 'What is Rust used for?',
    answer:
      'For programs that must be fast and cannot fail in silly ways: parts of operating systems such as Linux and Android, servers, databases, games, and the tools that build websites, such as Vite.',
  },
  {
    question: 'Is Rust faster than C and C++?',
    answer:
      'Usually they are about the same, because all of them become machine code and none has a garbage collector. What changes is how many mistakes the compiler can stop before anybody runs the program.',
  },
  {
    question: 'Is Rust hard to learn?',
    answer:
      'The beginning is, above all ownership, because the compiler refuses programs that other languages accept. Later the same rules become a help. The lessons and demos of this lab go one idea at a time.',
  },
  {
    question: 'Will Rust replace C and C++?',
    answer:
      'Not soon, and maybe never. There is an enormous amount of good C and C++ that works. What we see is that new pieces are written in Rust and live next to the old ones.',
  },
  {
    question: 'Why do coding agents like Rust?',
    answer:
      'Because the compiler answers at once, with the exact place and the reason. An agent can correct itself without waiting for a person. It still needs tests, and somebody who reviews the result.',
  },
  {
    question: 'Can I try Rust without installing anything?',
    answer:
      'Yes. The live demos of this lab run in your browser. To write your own program, open the official Rust Playground, and install Rust when you want to keep what you write.',
  },
] as const;
