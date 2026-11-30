// The keyboard shortcut sheet, opened with ?. Everything it lists is read
// from services/shortcut-registry.js, the same table the key dispatcher runs,
// and go-to rows take their names from the sidebar this reader sees.
import { GO_TO, SHORTCUTS, goToKeys } from '../services/shortcut-registry.js';
import { navCommands } from '../services/command-sources.js';
import { keycaps } from './sp-command-palette-view.js';

const DIALOG = document.createElement('template');
DIALOG.innerHTML = `
  <dialog class="sp-shortcuts" aria-labelledby="sp-shortcuts-title" data-shortcuts>
    <header class="sp-shortcuts__head">
      <h2 class="sp-shortcuts__title" id="sp-shortcuts-title">Keyboard shortcuts</h2>
      <button type="button" class="sp-btn sp-btn--sm sp-btn--ghost" data-shortcuts-close>Close</button>
    </header>
    <div class="sp-shortcuts__body" data-shortcuts-body></div>
  </dialog>`;

const SECTION = document.createElement('template');
SECTION.innerHTML = '<section class="sp-shortcuts__group"><h3 class="sp-shortcuts__heading"></h3><dl class="sp-shortcuts__list"></dl></section>';

const ROW = document.createElement('template');
ROW.innerHTML = '<div class="sp-shortcuts__row"><dt class="sp-shortcuts__label"></dt><dd class="sp-shortcuts__keys"></dd></div>';

const goToRows = () => {
  const labels = new Map(navCommands().map((c) => [new URL(c.href).pathname, c.label]));
  return GO_TO.filter((entry) => labels.has(entry.path)).map((entry) => ({
    group: 'Go to',
    label: labels.get(entry.path),
    keys: goToKeys(entry.key),
    isSequence: true,
  }));
};

const rows = () => [...SHORTCUTS.map((s) => ({ ...s, keys: s.keys() })), ...goToRows()];

const section = (title, members) => {
  const el = SECTION.content.firstElementChild.cloneNode(true);
  el.querySelector('h3').textContent = title;
  el.querySelector('dl').append(
    ...members.map((row) => {
      const item = ROW.content.firstElementChild.cloneNode(true);
      item.querySelector('dt').textContent = row.label;
      const caps = keycaps(row.keys);
      const keys = item.querySelector('dd');
      keys.setAttribute('aria-label', row.keys.join(row.isSequence ? ' then ' : ' plus '));
      keys.append(...caps.flatMap((cap, i) => (i && row.isSequence ? [document.createTextNode(' then '), cap] : [cap])));
      return item;
    }),
  );
  return el;
};

export class SpShortcutSheet extends HTMLElement {
  _opener = null;

  connectedCallback() {
    if (this._dialog) return;
    this._dialog = DIALOG.content.firstElementChild.cloneNode(true);
    this.append(this._dialog);
    this._dialog.querySelector('[data-shortcuts-close]').addEventListener('click', () => this._dialog.close());
    this._dialog.addEventListener('click', (e) => {
      if (e.target === this._dialog) this._dialog.close();
    });
    this._dialog.addEventListener('close', () => {
      if (this._opener?.isConnected) this._opener.focus();
      this._opener = null;
    });
  }

  get isOpen() {
    return this._dialog?.open ?? false;
  }

  open() {
    if (this.isOpen) return;
    this._opener = document.activeElement;
    const groups = Map.groupBy(rows(), (row) => row.group);
    this._dialog.querySelector('[data-shortcuts-body]').replaceChildren(
      ...[...groups].map(([title, members]) => section(title, members)),
    );
    this._dialog.showModal();
    this._dialog.querySelector('[data-shortcuts-close]').focus();
  }
}

if (!customElements.get('sp-shortcut-sheet')) {
  customElements.define('sp-shortcut-sheet', SpShortcutSheet);
}
