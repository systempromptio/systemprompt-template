import { on } from './events.js';

// Why: `hidden` is the server's no-JS default. Once JS owns the rows the
// detail row stays in the DOM and CSS animates it open, so the attribute is
// dropped on init and `is-open` carries the state from here on.
const adoptDetailRows = () => {
  for (const row of document.querySelectorAll('[data-expand-row]')) {
    const btn = row.querySelector('[data-action="row-toggle"]');
    const detail = document.getElementById(btn?.getAttribute('aria-controls') || '');
    if (!detail) continue;
    detail.hidden = false;
    detail.classList.toggle('is-open', btn.getAttribute('aria-expanded') === 'true');
  }
};

const setExpanded = (row, isOpen) => {
  const btn = row.querySelector('[data-action="row-toggle"]');
  const detail = document.getElementById(btn?.getAttribute('aria-controls') || '');
  if (!btn || !detail) return;
  btn.setAttribute('aria-expanded', String(isOpen));
  row.classList.toggle('is-expanded', isOpen);
  detail.classList.toggle('is-open', isOpen);
};

const toggleRow = (row) => {
  setExpanded(row, !row.classList.contains('is-expanded'));
};

// Why: the chevron was a 16px target at the far edge of a 2000px row. The
// whole summary row is the trigger now, and anything inside it that is a
// control of its own (a link to the record, a revoke button) keeps its job.
const isOwnControl = (target, row) => {
  const control = target.closest('a, button, input, select, label');
  return control !== null && control !== row && !control.matches('[data-action="row-toggle"]');
};

export const initTableExpand = () => {
  adoptDetailRows();
  on('click', '[data-expand-row]', (e, row) => {
    if (isOwnControl(e.target, row)) return;
    if (window.getSelection()?.toString()) return;
    toggleRow(row);
  });
  on('keydown', '[data-expand-row]', (e, row) => {
    if (e.target !== row || (e.key !== 'Enter' && e.key !== ' ')) return;
    e.preventDefault();
    toggleRow(row);
  });
};

// A table wider than its card pans inside .sp-table__scroll. While it overflows
// the region is a named, focusable landmark, so a keyboard reader can scroll it
// with the arrow keys; data-overflow is also what pins the first column
// (06-table.css). It lives beside the row expander because the
// asset manifest lists this module and not a new one.. A table that fits gets neither, so it adds no tab stop.
const label = (region) => {
  const caption = region.querySelector('caption');
  const text = caption?.textContent?.trim();
  if (text) return text;
  const heading = region.closest('section')?.querySelector('h2, h3');
  return heading?.textContent?.trim() || 'Table';
};

const mark = (region) => {
  const overflows = region.scrollWidth > region.clientWidth + 1;
  if (overflows === region.hasAttribute('data-overflow')) return;
  if (overflows) {
    region.setAttribute('data-overflow', '');
    region.setAttribute('role', 'region');
    region.setAttribute('aria-label', label(region));
    region.tabIndex = 0;
  } else {
    for (const name of ['data-overflow', 'role', 'aria-label', 'tabindex']) region.removeAttribute(name);
  }
};

export const initTableScroll = () => {
  const regions = document.querySelectorAll('.sp-table__scroll');
  if (regions.length === 0) return;
  const observer = new ResizeObserver((entries) => {
    for (const entry of entries) mark(entry.target);
  });
  for (const region of regions) {
    mark(region);
    observer.observe(region);
  }
};
