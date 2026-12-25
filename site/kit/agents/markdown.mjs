/** Turns the main content of a built page into Markdown for agents. */
import { Window } from 'happy-dom';

const SKIP =
  'script, style, noscript, button, input, nav, svg, canvas, [data-search], [aria-hidden]';
const HEADING = /^H([1-6])$/;
const BLOCK =
  /^(?:H[1-6]|P|DIV|UL|OL|PRE|SECTION|ARTICLE|DETAILS|FIGURE|TABLE|BLOCKQUOTE|ASTRO-ISLAND|HEADER)$/;
const squash = (text) => text.replace(/\s+/g, ' ');

/** @param {string} html @param {string} site */
export function toMarkdown(html, site) {
  const window = new Window({ settings: { disableJavaScriptEvaluation: true } });
  const { document } = window;
  document.body.innerHTML = html.slice(html.indexOf('<main'), html.indexOf('</main>'));
  const absolute = (href) => new URL(href, site).href;

  const inline = (node) => {
    if (node.nodeType === 3) return squash(node.textContent);
    if (node.nodeType !== 1 || node.matches(SKIP)) return '';
    const inside = () => [...node.childNodes].map(inline).join('');
    switch (node.tagName) {
      case 'CODE':
        return `\`${node.textContent}\``;
      case 'STRONG':
      case 'B':
        return `**${inside().trim()}**`;
      case 'EM':
      case 'I':
        return `*${inside().trim()}*`;
      case 'BR':
        return ' ';
      case 'A': {
        const title = node.querySelector('h2, h3, h4');
        if (!title) return `[${inside().trim()}](${absolute(node.getAttribute('href'))})`;
        const all = [...node.querySelectorAll('p')].map((each) => squash(each.textContent).trim());
        const link = `[${squash(title.textContent).trim()}](${absolute(node.getAttribute('href'))})`;
        return all.length > 0 ? `${link}: ${all.join('. ')}` : link;
      }
      default: {
        const text = inside();
        return BLOCK.test(node.tagName) ? ` ${text} ` : text;
      }
    }
  };

  const list = (node, depth) =>
    [...node.children]
      .map((item, index) => {
        const mark = node.tagName === 'OL' ? `${index + 1}.` : '-';
        const nested = [...item.children].filter((each) => /^[OU]L$/.test(each.tagName));
        for (const each of nested) each.remove();
        const text = squash(inline(item)).trim();
        const lines = [`${'  '.repeat(depth)}${mark} ${text}`];
        return [...lines, ...nested.map((each) => list(each, depth + 1))].join('\n');
      })
      .join('\n');

  const table = (node) => {
    const rows = [...node.querySelectorAll('tr')].map(
      (row) => `| ${[...row.children].map((cell) => squash(inline(cell)).trim()).join(' | ')} |`,
    );
    const columns = node.querySelector('tr')?.children.length ?? 0;
    return [rows[0], `|${' --- |'.repeat(columns)}`, ...rows.slice(1)].join('\n');
  };

  const block = (node) => {
    if (node.nodeType === 3) return squash(node.textContent).trim();
    if (node.nodeType !== 1 || node.matches(SKIP)) return '';
    const demo = node.matches('section[aria-label^="Demo:"]');
    if (demo) return '*(An interactive demo is here. Open the page in a browser to use it.)*';
    const heading = node.tagName.match(HEADING);
    if (heading) return `${'#'.repeat(Number(heading[1]))} ${squash(inline(node)).trim()}`;
    if (/^[OU]L$/.test(node.tagName)) return list(node, 0);
    if (node.tagName === 'TABLE') return table(node);
    if (node.tagName === 'PRE') {
      const code = node.textContent.trimEnd();
      const fence = code.includes('```') ? '````' : '```';
      return `${fence}${node.getAttribute('data-language') ?? ''}\n${code}\n${fence}`;
    }
    if (node.tagName === 'SUMMARY') return `**${squash(inline(node)).trim()}**`;
    const blocks = [...node.children].some((each) => BLOCK.test(each.tagName));
    if (!blocks) return squash(inline(node)).trim().replaceAll(')[', ') [');
    return [...node.childNodes].map(block).filter(Boolean).join('\n\n');
  };

  const text = block(document.body.querySelector('main'));
  void window.happyDOM.close();
  return `${text.replace(/\n{3,}/g, '\n\n').trim()}\n`;
}

/** `/demos/moves/` is also `/demos/moves.md`, and `/` is `/index.md`. */
export const twinOf = (path) => (path === '/' ? '/index.md' : `${path.replace(/\/$/, '')}.md`);
