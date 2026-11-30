// Mounts the command palette and the shortcut sheet on console pages, the
// ones drawn with the sidebar, and hands both to the key dispatcher.
import '../components/sp-command-palette.js';
import '../components/sp-shortcut-sheet.js';
import { initShortcuts } from './shortcuts.js';

export const initCommands = () => {
  if (!document.getElementById('sp-admin-sidebar')) return;
  const palette = document.createElement('sp-command-palette');
  const sheet = document.createElement('sp-shortcut-sheet');
  document.body.append(palette, sheet);
  const openPalette = () => {
    if (palette.isOpen) {
      palette.close();
    } else if (!sheet.isOpen) {
      palette.open();
    }
  };
  const openSheet = () => {
    if (palette.isOpen) palette.close();
    sheet.open();
  };
  initShortcuts({ openPalette, openSheet });
  for (const button of document.querySelectorAll('[data-action="palette-open"]')) {
    button.addEventListener('click', () => palette.open());
  }
  // Why: the keycap names the modifier this keyboard has; Ctrl K is what the
  // server draws, so only Apple platforms change it.
  if (/Mac|iPhone|iPad/.test(navigator.platform)) {
    for (const cap of document.querySelectorAll('[data-palette-keycap]')) cap.textContent = '⌘ K';
  }
};
