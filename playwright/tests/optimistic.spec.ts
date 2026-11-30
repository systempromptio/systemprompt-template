// Optimistic writes with undo (U4, E6). Every request is answered by
// page.route, so the shared database is never written: the spec drives the
// four states (pending, confirmed, rolled-back, and idle after Undo) and the
// toast's action button, per kind of action.
import type { Page, Route } from '@playwright/test';
import { test, expect } from './support/fixtures';
import { expectAccessible } from './support/a11y';

const toast = (page: Page) => page.locator('sp-toast .toast').last();

// Clicks in the page and reads the element's state on the next frame, so the
// assertion is that the change is drawn within one frame of the press.
async function pressAndReadNextFrame(page: Page, press: string, read: string) {
  return page.evaluate(
    ([p, r]) =>
      new Promise<{ state: string | null; hidden: boolean; checked: boolean | null; text: string }>((resolve) => {
        (document.querySelector(p) as HTMLElement).click();
        requestAnimationFrame(() => {
          const el = document.querySelector(r) as HTMLElement & { checked?: boolean };
          const input = el.querySelector('input') as HTMLInputElement | null;
          resolve({
            state: el.dataset.optimistic ?? null,
            // Why: hidden is boolean | 'until-found', and until-found also hides.
            hidden: el.hidden !== false,
            checked: input ? input.checked : null,
            text: el.textContent ?? '',
          });
        });
      }),
    [press, read] as const,
  );
}

const later = (ms: number) => new Promise((r) => setTimeout(r, ms));

async function openFirst(page: Page, list: string, link: string, tab: string) {
  await page.goto(list);
  const a = page.locator('main ' + link).first();
  if ((await a.count()) === 0) return false;
  await page.goto((await a.getAttribute('href'))! + tab);
  return true;
}

test.describe('membership toggle (policy-gated, no undo)', () => {
  const PRESS = 'input[data-membership-kind]';
  const READ = '[data-membership] label:has(input[data-membership-kind])';

  async function open(page: Page) {
    await page.goto('/admin/users/e2e-member-1?tab=membership');
    test.skip((await page.locator(PRESS).count()) === 0, 'no membership choices on this instance');
  }

  test('draws the change in flight, then confirms', async ({ adminPage }) => {
    await open(adminPage);
    await adminPage.route(/\/api\/public\/admin\/(groups|projects)\/[^/]+\/members/, async (route: Route) => {
      await later(600);
      await route.fulfill({ status: 204 });
    });
    const before = await adminPage.locator(PRESS).first().isChecked();
    const frame = await pressAndReadNextFrame(adminPage, PRESS, READ);
    expect(frame.state).toBe('pending');
    expect(frame.checked).toBe(!before);
    await expect(adminPage.locator(READ).first()).toHaveAttribute('aria-busy', 'true');
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'confirmed');
    await expect(adminPage.locator('[data-status="membership"]')).toHaveText('Saved');
  });

  test('rolls back with the cause and retries', async ({ adminPage }) => {
    await open(adminPage);
    let refuse = true;
    await adminPage.route(/\/api\/public\/admin\/(groups|projects)\/[^/]+\/members/, (route: Route) =>
      refuse
        ? route.fulfill({ status: 403, contentType: 'application/json', body: JSON.stringify({ error: 'policy forbids this grant' }) })
        : route.fulfill({ status: 204 }),
    );
    const box = adminPage.locator(PRESS).first();
    const before = await box.isChecked();
    await box.click();
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'rolled-back');
    expect(await box.isChecked()).toBe(before);
    await expect(toast(adminPage)).toContainText('policy forbids this grant');
    refuse = false;
    await toast(adminPage).getByRole('button', { name: 'Retry' }).click();
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'confirmed');
    expect(await box.isChecked()).toBe(!before);
  });
});

test.describe('remove a member (delayed commit with undo)', () => {
  const PRESS = '[data-action="remove-member"]';
  const READ = 'tr:has([data-action="remove-member"])';
  const DELETE = /\/api\/public\/admin\/groups\/[^/]+\/members\/[^/]+$/;

  async function open(page: Page) {
    const found = await openFirst(page, '/admin/groups', 'a[href^="/admin/groups/"]', '?tab=members');
    test.skip(!found || (await page.locator(PRESS).count()) === 0, 'no removable member on this instance');
  }

  test('hides the row at once and Undo sends nothing', async ({ adminPage }) => {
    await open(adminPage);
    let calls = 0;
    await adminPage.route(DELETE, (route: Route) => {
      calls += 1;
      return route.fulfill({ status: 204 });
    });
    const frame = await pressAndReadNextFrame(adminPage, PRESS, READ);
    expect(frame.state).toBe('pending');
    expect(frame.hidden).toBe(true);
    await expect(toast(adminPage)).toContainText('Removed');
    await expectAccessible(adminPage);
    await toast(adminPage).getByRole('button', { name: 'Undo' }).click();
    await expect(adminPage.locator(READ).first()).toBeVisible();
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'idle');
    await adminPage.waitForTimeout(5500);
    expect(calls).toBe(0);
  });

  test('commits when the window closes', async ({ adminPage }) => {
    await open(adminPage);
    await adminPage.route(DELETE, (route: Route) => route.fulfill({ status: 204 }));
    await adminPage.locator(PRESS).first().click();
    const request = await adminPage.waitForRequest(DELETE, { timeout: 8000 });
    expect(request.method()).toBe('DELETE');
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'confirmed');
    await expect(adminPage.locator(READ).first()).toBeHidden();
  });

  test('a refused removal puts the row back and offers Retry', async ({ adminPage }) => {
    await open(adminPage);
    await adminPage.route(DELETE, (route: Route) =>
      route.fulfill({ status: 409, contentType: 'application/json', body: JSON.stringify({ error: 'membership is directory-sourced' }) }),
    );
    await adminPage.locator(PRESS).first().click();
    await expect(adminPage.locator(READ).first()).toHaveAttribute('data-optimistic', 'rolled-back', { timeout: 8000 });
    await expect(adminPage.locator(READ).first()).toBeVisible();
    await expect(toast(adminPage)).toContainText('membership is directory-sourced');
    await expect(toast(adminPage).getByRole('button', { name: 'Retry' })).toBeVisible();
  });
});

test.describe('rename a project (reversible, no undo)', () => {
  const PUT = /\/api\/public\/admin\/projects\/[^/]+$/;

  async function open(page: Page) {
    const found = await openFirst(page, '/admin/projects', 'a[href^="/admin/projects/"]:not([href$="/report"])', '?tab=settings');
    test.skip(!found || (await page.locator('[data-field="project-name"]').count()) === 0, 'no editable project');
  }

  test('the heading takes the new name at once, and back on refusal', async ({ adminPage }) => {
    await open(adminPage);
    const heading = adminPage.locator('main .sp-page-header__title');
    const before = (await heading.textContent())?.trim() ?? '';
    await adminPage.route(PUT, async (route: Route) => {
      if (route.request().method() !== 'PUT') return route.fallback();
      await later(500);
      return route.fulfill({ status: 403, contentType: 'application/json', body: JSON.stringify({ error: 'renames need admin' }) });
    });
    await adminPage.locator('[data-field="project-name"]').fill('Renamed by the spec');
    const frame = await pressAndReadNextFrame(adminPage, '[data-action="save-project"]', 'main .sp-page-header__title');
    expect(frame.state).toBe('pending');
    expect(frame.text).toContain('Renamed by the spec');
    await expect(heading).toHaveAttribute('data-optimistic', 'rolled-back');
    await expect(heading).toContainText(before);
    await expect(toast(adminPage)).toContainText('renames need admin');
  });
});

test('the topbar opens the palette and shows its keycap', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  const door = adminPage.locator('.sp-topbar [data-action="palette-open"]');
  await expect(door.locator('kbd')).toHaveText(/(Ctrl|⌘) K/);
  await door.click();
  await expect(adminPage.getByRole('dialog', { name: 'Command palette' })).toBeVisible();
});
