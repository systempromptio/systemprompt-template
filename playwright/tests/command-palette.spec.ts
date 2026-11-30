// The command palette (Ctrl or Cmd K): every console page from the sidebar
// and every action the page marks with data-command, filtered by a fuzzy
// match and driven from the keyboard.
import type { Page } from '@playwright/test';
import { test, expect } from './support/fixtures';
import { expectAccessible } from './support/a11y';

const palette = (page: Page) => page.getByRole('dialog', { name: 'Command palette' });
const input = (page: Page) => palette(page).getByRole('combobox');
const options = (page: Page) => palette(page).getByRole('option');

async function openPalette(page: Page): Promise<void> {
  await page.keyboard.press('ControlOrMeta+k');
  await expect(palette(page)).toBeVisible();
  await expect(input(page)).toBeFocused();
}

async function goByKeyboard(page: Page, query: string, path: string): Promise<void> {
  await openPalette(page);
  await input(page).fill(query);
  await expect(options(page).first()).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await page.waitForURL((url) => url.pathname === path);
}

test('opens on the shortcut with every sidebar page listed', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  await openPalette(adminPage);
  const sidebarLinks = await adminPage.locator('#sp-admin-sidebar nav[data-nav] a[href]:not([href=""])').count();
  await expect(options(adminPage)).toHaveCount(sidebarLinks + (await adminPage.locator('#main [data-command]').count()));
  await expect(input(adminPage)).toHaveAttribute('aria-controls', 'sp-palette-list');
  await expect(palette(adminPage).getByRole('group', { name: 'People & access' })).toBeVisible();
});

test('matches fuzzily and marks the matched characters', async ({ adminPage }) => {
  await adminPage.goto('/admin');
  await openPalette(adminPage);
  await input(adminPage).fill('gtwy');
  const first = options(adminPage).first();
  await expect(first).toContainText('Gateway');
  await expect(first.locator('mark')).not.toHaveCount(0);
  await expect(input(adminPage)).toHaveAttribute('aria-activedescendant', (await first.getAttribute('id')) ?? '');
});

test('says so when nothing matches', async ({ adminPage }) => {
  await adminPage.goto('/admin');
  await openPalette(adminPage);
  await input(adminPage).fill('zzqqxxjj');
  await expect(options(adminPage)).toHaveCount(0);
  await expect(palette(adminPage).getByRole('status')).toContainText('Nothing matches');
});

test('moves with the arrow keys and opens three pages from the keyboard', async ({ adminPage }) => {
  await adminPage.goto('/admin');
  await openPalette(adminPage);
  await input(adminPage).fill('ro');
  const before = await options(adminPage).nth(1).textContent();
  await adminPage.keyboard.press('ArrowDown');
  await expect(options(adminPage).nth(1)).toHaveAttribute('aria-selected', 'true');
  await adminPage.keyboard.press('ArrowUp');
  await expect(options(adminPage).first()).toHaveAttribute('aria-selected', 'true');
  expect(before).toBeTruthy();
  await adminPage.keyboard.press('Escape');

  await goByKeyboard(adminPage, 'roles', '/admin/roles');
  await goByKeyboard(adminPage, 'gateway', '/admin/gateway');
  await goByKeyboard(adminPage, 'sessions', '/admin/sessions');
});

test('runs an action the page declares', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  await openPalette(adminPage);
  await input(adminPage).fill('new user');
  await expect(options(adminPage).first()).toContainText('New user');
  await adminPage.keyboard.press('Enter');
  await expect(palette(adminPage)).toBeHidden();
  await expect(adminPage.locator('#create-user-panel')).toHaveClass(/is-open/);
});

test('closes on Escape and gives focus back to what opened it', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  const opener = adminPage.locator('#sp-admin-sidebar nav a[href="/admin/roles"]');
  await opener.focus();
  await openPalette(adminPage);
  await adminPage.keyboard.press('Tab');
  await expect(input(adminPage)).toBeFocused();
  await adminPage.keyboard.press('Escape');
  await expect(palette(adminPage)).toBeHidden();
  await expect(opener).toBeFocused();
});

for (const colorScheme of ['light', 'dark'] as const) {
  test(`is accessible while open, ${colorScheme}`, async ({ adminPage }) => {
    await adminPage.emulateMedia({ colorScheme });
    await adminPage.goto('/admin/users');
    await openPalette(adminPage);
    await input(adminPage).fill('us');
    await expectAccessible(adminPage, 'moderate');
  });
}
