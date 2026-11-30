// Pairs the row that was pressed with the heading of the page it opens, so a
// cross-document view transition morphs one into the other, and plays the
// return on the way back. The cross-fade and the stable shell are CSS alone
// (@view-transition); this module only names the two ends at the moment of the
// swap, because the list rows carry server-built hrefs that a template cannot
// turn into a transition name. Loaded render-blocking from the head so the
// pagereveal listener exists before the first frame. Where the events do not
// exist nothing is named and the page navigates as it always did.

const ENTITY_CLASS = 'sp-vt-entity';

const pathOf = (url) => {
  try {
    return new URL(url, window.location.href).pathname;
  } catch {
    return '';
  }
};

// One name per entity, taken from its detail path, so the list row and the
// detail heading agree without either knowing the other's markup.
export const transitionNameFor = (path) => 'sp-e' + path.replace(/[^a-zA-Z0-9_-]+/g, '-').replace(/-+$/, '');

const reduced = () => window.matchMedia('(prefers-reduced-motion: reduce)').matches;

const OUTSIDE_ROWS = '.sp-page-header, .sp-breadcrumbs, nav, .sp-topbar, .sp-admin-sidebar';

const depth = (path) => path.split('/').filter(Boolean).length;

// A row opens something deeper than the page it sits on; a link back up (a
// detail page's "all requests" button) is not a row.
export const rowLinkTo = (path) =>
  depth(path) > depth(window.location.pathname) &&
  Array.from(document.querySelectorAll('main a[href]')).find(
    (a) => pathOf(a.href) === path && !a.closest(OUTSIDE_ROWS),
  );

export const detailHeading = () => document.querySelector('main .sp-page-header__title');

const avatarNear = (el) => el.closest('tr, li, [role="row"], .sp-card, .sp-page-header')?.querySelector('.sp-avatar') ?? null;

const named = new Set();

const name = (el, value) => {
  if (!el) return;
  el.style.viewTransitionName = value;
  el.style.viewTransitionClass = ENTITY_CLASS;
  named.add(el);
};

const clear = () => {
  for (const el of named) {
    el.style.removeProperty('view-transition-name');
    el.style.removeProperty('view-transition-class');
  }
  named.clear();
};

export const pairEnd = (el, path) => {
  const value = transitionNameFor(path);
  name(el, value);
  const avatar = avatarNear(el);
  if (avatar && avatar !== el) name(avatar, value + '-avatar');
};

const settle = (transition) => {
  transition.finished.then(clear, clear);
};

window.addEventListener('pageswap', (e) => {
  if (!e.viewTransition || !e.activation?.entry || reduced()) return;
  const to = pathOf(e.activation.entry.url);
  const link = rowLinkTo(to);
  if (link) {
    pairEnd(link, to);
  } else if (detailHeading()) {
    pairEnd(detailHeading(), window.location.pathname);
  }
  settle(e.viewTransition);
});

window.addEventListener('pagereveal', (e) => {
  if (!e.viewTransition || reduced()) return;
  const from = window.navigation?.activation?.from;
  const fromPath = from ? pathOf(from.url) : '';
  const link = fromPath && rowLinkTo(fromPath);
  if (link) {
    pairEnd(link, fromPath);
  } else if (detailHeading()) {
    pairEnd(detailHeading(), window.location.pathname);
  }
  settle(e.viewTransition);
});
