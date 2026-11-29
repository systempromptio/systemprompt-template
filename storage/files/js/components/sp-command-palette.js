// The command palette: a modal dialog with one combobox over every console
// page the sidebar shows this reader and every action the current page marks
// with data-command. The modal dialog element supplies the top layer, the
// inert page behind it and Escape; this element adds the filtering, the
// keyboard model and returning focus to whatever opened it.
import { fuzzyMatch } from '../utils/fuzzy.js';
import { navCommands, pageCommands } from '../services/command-sources.js';
import { createDialog, renderResults } from './sp-command-palette-view.js';

const rank = (items, query) => {
  const matched = items
    .map((item, order) => ({ item, order, ...fuzzyMatch(query, item.label) }))
    .filter((entry) => entry.indices);
  if (query.trim()) matched.sort((a, b) => b.score - a.score || a.order - b.order);
  const groupOrder = [...new Set(matched.map((e) => e.item.group))];
  return matched.sort((a, b) => groupOrder.indexOf(a.item.group) - groupOrder.indexOf(b.item.group));
};

export class SpCommandPalette extends HTMLElement {
  _items = [];
  _entries = [];
  _active = 0;
  _opener = null;

  connectedCallback() {
    if (this._dialog) return;
    this._dialog = createDialog();
    this.append(this._dialog);
    this._input = this._dialog.querySelector('[data-palette-input]');
    this._list = this._dialog.querySelector('[data-palette-list]');
    this._empty = this._dialog.querySelector('[data-palette-empty]');
    this._input.addEventListener('input', () => this._filter());
    this._input.addEventListener('keydown', (e) => this._onKey(e));
    this._list.addEventListener('click', (e) => this._onPick(e));
    this._dialog.addEventListener('click', (e) => {
      if (e.target === this._dialog) this.close();
    });
    this._dialog.addEventListener('close', () => this._restore());
  }

  get isOpen() {
    return this._dialog?.open ?? false;
  }

  open() {
    if (this.isOpen) return;
    this._opener = document.activeElement;
    this._items = [...pageCommands(), ...navCommands()];
    this._input.value = '';
    this._filter();
    this._dialog.showModal();
    this._input.focus();
  }

  close() {
    this._dialog.close();
  }

  _restore() {
    const opener = this._opener;
    this._opener = null;
    if (opener?.isConnected) opener.focus();
  }

  _filter() {
    const query = this._input.value;
    this._entries = rank(this._items, query);
    this._active = 0;
    this._empty.hidden = this._entries.length > 0;
    this._empty.textContent = this._entries.length ? '' : `Nothing matches "${query.trim()}". Try a page name such as Users.`;
    this._draw();
  }

  _draw() {
    renderResults(this._list, this._entries, this._active);
    const current = this._list.querySelector('[aria-selected="true"]');
    if (current) {
      this._input.setAttribute('aria-activedescendant', current.id);
      current.scrollIntoView({ block: 'nearest' });
    } else {
      this._input.removeAttribute('aria-activedescendant');
    }
  }

  _move(step) {
    const count = this._entries.length;
    if (!count) return;
    this._active = (this._active + step + count) % count;
    this._draw();
  }

  _onKey(e) {
    const steps = { ArrowDown: 1, ArrowUp: -1 };
    if (e.key in steps) {
      e.preventDefault();
      this._move(steps[e.key]);
    } else if (e.key === 'Enter') {
      e.preventDefault();
      this._run(this._entries[this._active]?.item);
    } else if (e.key === 'Tab') {
      // Why: the input is the dialog's only focus stop; options are reached
      // through aria-activedescendant, so Tab must not walk out of the dialog.
      e.preventDefault();
    }
  }

  _onPick(e) {
    const row = e.target.closest('[data-palette-option]');
    if (row) this._run(this._entries[Number(row.dataset.index)]?.item);
  }

  _run(item) {
    if (!item) return;
    if (item.href) {
      this._opener = null;
      this.close();
      window.location.assign(item.href);
      return;
    }
    this.close();
    item.run();
  }
}

if (!customElements.get('sp-command-palette')) {
  customElements.define('sp-command-palette', SpCommandPalette);
}
