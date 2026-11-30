// The one list of console keyboard shortcuts. The key dispatcher
// (services/shortcuts.js), the command palette and the shortcut sheet all
// read it, so a shortcut documented in the sheet is the shortcut that runs.
// Go-to targets name a path only; the label is the sidebar's own, and a path
// the sidebar does not show the reader is dropped.

export const GO_TO = [
  { key: 'o', path: '/admin' },
  { key: 'a', path: '/admin/analytics' },
  { key: 'u', path: '/admin/users' },
  { key: 'g', path: '/admin/groups' },
  { key: 'p', path: '/admin/projects' },
  { key: 'r', path: '/admin/roles' },
  { key: 'v', path: '/admin/governance' },
  { key: 'w', path: '/admin/gateway' },
  { key: 'm', path: '/admin/marketplaces' },
  { key: 'c', path: '/admin/configuration' },
  { key: 'q', path: '/admin/requests' },
  { key: 's', path: '/admin/sessions' },
  { key: 't', path: '/admin/settings' },
];

export const GO_TO_PREFIX = 'g';

export const isApplePlatform = () => /Mac|iPhone|iPad/.test(navigator.userAgent);

export const modLabel = () => (isApplePlatform() ? '⌘' : 'Ctrl');

export const SHORTCUTS = [
  { id: 'palette', group: 'General', keys: () => [modLabel(), 'K'], label: 'Open the command palette' },
  { id: 'sheet', group: 'General', keys: () => ['?'], label: 'Show keyboard shortcuts' },
  { id: 'close', group: 'General', keys: () => ['Esc'], label: 'Close the open dialog' },
  { id: 'search', group: 'On this page', keys: () => ['/'], label: 'Focus the search or filter' },
  { id: 'primary', group: 'On this page', keys: () => ['N'], label: 'Run the primary action' },
];

export const goToKeys = (key) => [GO_TO_PREFIX.toUpperCase(), key.toUpperCase()];

export const goToFor = (path) => GO_TO.find((entry) => entry.path === path);

// aria-keyshortcuts wants modifier names, not glyphs.
export const ariaKeys = (keys) => keys.map((k) => (k === '⌘' ? 'Meta' : k === 'Ctrl' ? 'Control' : k)).join('+');
