// The console's global key dispatcher. Ctrl or Cmd K works from anywhere,
// including inside a field; the single-key shortcuts stay out of the way
// while the reader is typing, holds a modifier, or has a dialog open.
import { GO_TO, GO_TO_PREFIX } from './shortcut-registry.js';
import { primaryCommand, searchField } from './command-sources.js';

const SEQUENCE_MS = 1200;

const isTyping = (target) =>
  target instanceof HTMLElement && (target.isContentEditable || target.matches('input, textarea, select'));

const goTo = (key) => {
  const entry = GO_TO.find((e) => e.key === key);
  const link = entry && document.querySelector(`#sp-admin-sidebar nav a[href="${entry.path}"]`);
  if (link) window.location.assign(link.href);
};

export const initShortcuts = ({ openPalette, openSheet }) => {
  let pendingSince = 0;
  const single = {
    '?': openSheet,
    '/': () => searchField()?.focus(),
    n: () => primaryCommand()?.click(),
  };

  document.addEventListener('keydown', (e) => {
    if (e.defaultPrevented || e.isComposing) return;
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      openPalette();
      return;
    }
    if (e.ctrlKey || e.metaKey || e.altKey || isTyping(e.target) || document.querySelector('dialog[open]')) return;
    if (Date.now() - pendingSince < SEQUENCE_MS) {
      pendingSince = 0;
      e.preventDefault();
      goTo(e.key.toLowerCase());
      return;
    }
    if (e.key === GO_TO_PREFIX) {
      pendingSince = Date.now();
      return;
    }
    const action = single[e.key];
    if (!action) return;
    e.preventDefault();
    action();
  });
};
