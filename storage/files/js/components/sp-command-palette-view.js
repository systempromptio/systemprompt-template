// The palette's markup: one static template for the dialog and one for a
// result row, cloned and filled through the DOM. Rendering a result list is a
// pure function of the entries and the active index, so the element owns no
// markup logic of its own.
import { matchRuns } from '../utils/fuzzy.js';
import { ariaKeys } from '../services/shortcut-registry.js';

const DIALOG = document.createElement('template');
DIALOG.innerHTML = `
  <dialog class="sp-palette" aria-label="Command palette" data-palette>
    <div class="sp-palette__field">
      <svg class="sp-palette__icon" width="16" height="16" viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.75" aria-hidden="true"><circle cx="7" cy="7" r="5"/><path d="M11 11l3 3" stroke-linecap="round"/></svg>
      <input class="sp-palette__input" type="text" role="combobox" aria-expanded="true" aria-autocomplete="list"
             aria-controls="sp-palette-list" aria-label="Go to a page or run an action" placeholder="Go to a page or run an action"
             autocomplete="off" spellcheck="false" data-palette-input>
      <kbd class="sp-kbd" aria-hidden="true">Esc</kbd>
    </div>
    <div class="sp-palette__list" id="sp-palette-list" role="listbox" aria-label="Pages and actions" data-palette-list></div>
    <p class="sp-palette__empty" role="status" data-palette-empty hidden></p>
    <p class="sp-palette__foot" aria-hidden="true">
      <span><kbd class="sp-kbd">↑</kbd><kbd class="sp-kbd">↓</kbd> move</span>
      <span><kbd class="sp-kbd">↵</kbd> open</span>
      <span><kbd class="sp-kbd">Esc</kbd> close</span>
    </p>
  </dialog>`;

const GROUP = document.createElement('template');
GROUP.innerHTML = '<div class="sp-palette__group" role="group"><div class="sp-palette__heading" role="presentation"></div></div>';

const OPTION = document.createElement('template');
OPTION.innerHTML = `
  <div class="sp-palette__option" role="option" aria-selected="false" data-palette-option>
    <span class="sp-palette__label"></span>
    <span class="sp-palette__keys" aria-hidden="true"></span>
  </div>`;

export const createDialog = () => DIALOG.content.firstElementChild.cloneNode(true);

export const keycaps = (keys) =>
  keys.map((k) => {
    const kbd = document.createElement('kbd');
    kbd.className = 'sp-kbd';
    kbd.textContent = k;
    return kbd;
  });

const label = (text, indices) =>
  matchRuns(text, indices).map(({ text: run, isHit }) => {
    if (!isHit) return document.createTextNode(run);
    const mark = document.createElement('mark');
    mark.className = 'sp-palette__hit';
    mark.textContent = run;
    return mark;
  });

const option = (entry, index, active) => {
  const el = OPTION.content.firstElementChild.cloneNode(true);
  el.id = `sp-palette-option-${index}`;
  el.dataset.index = String(index);
  el.setAttribute('aria-selected', String(index === active));
  el.querySelector('.sp-palette__label').append(...label(entry.item.label, entry.indices));
  if (entry.item.keys) {
    el.querySelector('.sp-palette__keys').append(...keycaps(entry.item.keys));
    el.setAttribute('aria-keyshortcuts', ariaKeys(entry.item.keys));
  }
  return el;
};

// Entries arrive sorted and grouped; each group heading is drawn once.
export const renderResults = (list, entries, active) => {
  const groups = new Map();
  for (const [index, entry] of entries.entries()) {
    if (!groups.has(entry.item.group)) {
      const group = GROUP.content.firstElementChild.cloneNode(true);
      const heading = group.firstElementChild;
      heading.id = `sp-palette-group-${groups.size}`;
      heading.textContent = entry.item.group;
      group.setAttribute('aria-labelledby', heading.id);
      groups.set(entry.item.group, group);
    }
    groups.get(entry.item.group).append(option(entry, index, active));
  }
  list.replaceChildren(...groups.values());
};
