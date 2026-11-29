// The shortcut sheet (?) and the single-key shortcuts it documents.
import type { Page } from '@playwright/test';
import { test, expect } from './support/fixtures';
import { expectAccessible } from './support/a11y';

const sheet = (page: Page) => page.getByRole('dialog', { name: 'Keyboard shortcuts' });

test('? opens the sheet listing every shortcut, and Escape closes it', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  await adminPage.locator('body').press('?');
  await expect(sheet(adminPage)).toBeVisible();
  for (const label of ['Open the command palette', 'Focus the search or filter', 'Run the primary action', 'Users', 'Roles']) {
    await expect(sheet(adminPage).getByRole('term').filter({ hasText: label }).first()).toBeVisible();
  }
  await expect(sheet(adminPage).getByLabel('G then U')).toBeVisible();
  await expectAccessible(adminPage, 'moderate');
  await adminPage.keyboard.press('Escape');
  await expect(sheet(adminPage)).toBeHidden();
});

test('g then a letter goes to that section', async ({ adminPage }) => {
  await adminPage.goto('/admin');
  await adminPage.locator('body').press('g');
  await adminPage.locator('body').press('u');
  await adminPage.waitForURL('**/admin/users');
  await adminPage.locator('body').press('g');
  await adminPage.locator('body').press('r');
  await adminPage.waitForURL('**/admin/roles');
});

test('/ focuses the search and typed letters stay in it', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  await adminPage.locator('body').press('/');
  const focused = adminPage.locator(':focus');
  await expect(focused).toHaveAttribute('type', 'search');
  await adminPage.keyboard.type('gu');
  await expect(adminPage).toHaveURL(/\/admin\/users/);
});

test('n runs the page\'s primary action', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  await adminPage.locator('body').press('n');
  await expect(adminPage.locator('#create-user-panel')).toHaveClass(/is-open/);
});
