// Where palette entries come from. Pages come from the sidebar the server
// already drew for this reader, so the palette never carries a second copy of
// the navigation and never offers a page the reader cannot open. Actions come
// from elements a page marks with data-command; data-command-primary marks the
// one the n shortcut runs.
import { goToFor, goToKeys } from './shortcut-registry.js';

const NAV = '#sp-admin-sidebar nav[data-nav]';

// Why: a link also holds an icon and, on some items, an attention badge whose
// text is for screen readers; the label is the link's own text nodes only.
const ownText = (el) =>
  [...el.childNodes].filter((n) => n.nodeType === Node.TEXT_NODE).map((n) => n.textContent).join(' ').replace(/\s+/g, ' ').trim();

const pathOf = (href) => new URL(href, window.location.origin).pathname;

export const navCommands = () =>
  [...document.querySelectorAll(`${NAV} [data-nav-group]`)].flatMap((section) => {
    // Why: the heading also holds the group's item count; the first span is its title.
    const group = section.querySelector('h2 span')?.textContent.trim() ?? 'Pages';
    return [...section.querySelectorAll('a[href]:not([href=""])')].map((link) => {
      const goTo = goToFor(pathOf(link.href));
      return { group, label: ownText(link), href: link.href, keys: goTo ? goToKeys(goTo.key) : null };
    });
  });

const isShown = (el) => !el.disabled && el.getClientRects().length > 0;

export const pageCommands = () =>
  [...document.querySelectorAll('#main [data-command]')].filter(isShown).map((el) => ({
    group: 'On this page',
    label: el.dataset.command || el.textContent.replace(/\s+/g, ' ').trim(),
    run: () => el.click(),
    keys: 'commandPrimary' in el.dataset ? ['N'] : null,
  }));

export const primaryCommand = () => {
  const el = document.querySelector('#main [data-command-primary]');
  return el && isShown(el) ? el : null;
};

// The page's own search or filter box, else the console's id search.
export const searchField = () =>
  document.querySelector('#main :is(input[type="search"], [data-page-search]):not([role="search"] *)') ??
  document.querySelector('[role="search"] input');
