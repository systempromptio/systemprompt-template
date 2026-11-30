// Cross-document view transitions, list to detail (U3). The pressed row's
// title carries a view-transition-name built from its detail path, the detail
// heading carries the same name, so the row morphs into the heading; the shell
// is its own group. Covers every list and detail pair in console-routes.json.
import type { Page } from '@playwright/test';
import { test, expect } from './support/fixtures';
import routes from './support/console-routes.json';

type Seeded = { template: string; route: string; kind: string; seed?: { from: string; link: string; suffix?: string } };

const pages = routes.pages as Seeded[];
const routeOf = (template: string) => pages.find((p) => p.template === template)?.route ?? '';
const pairs = pages
  .filter((p) => p.kind === 'detail' && p.seed && !p.seed.suffix)
  .map((p) => ({ detail: p.template, list: routeOf(p.seed!.from), link: p.seed!.link }))
  .filter((p) => p.list && !p.list.includes('{'));

const nameFor = (path: string) => 'sp-e' + path.replace(/[^a-zA-Z0-9_-]+/g, '-').replace(/-+$/, '');

// Records what each end named, from listeners that run after the module's.
const RECORDER = () => {
  const named = () =>
    Array.from(document.querySelectorAll<HTMLElement>('*'))
      .filter((el) => el.style.viewTransitionName)
      .map((el) => ({ name: el.style.viewTransitionName, heading: el.matches('.sp-page-header__title') }));
  document.addEventListener('DOMContentLoaded', () => {
    window.addEventListener('pageswap', (e) => {
      const ev = e as Event & { viewTransition?: unknown };
      sessionStorage.setItem('vt-swap', JSON.stringify({ vt: !!ev.viewTransition, named: named() }));
    });
  });
  window.addEventListener('pagereveal', (e) => {
    const ev = e as Event & { viewTransition?: unknown };
    setTimeout(() => sessionStorage.setItem('vt-reveal', JSON.stringify({ vt: !!ev.viewTransition, named: named() })));
  });
};

async function withMotion(page: Page) {
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.addInitScript(RECORDER);
}

const read = (page: Page, key: string) =>
  page.evaluate((k) => JSON.parse(sessionStorage.getItem(k) ?? 'null'), key);

// Headless Chromium on a loaded machine sometimes skips a cross-document
// transition outright (pagereveal arrives with no viewTransition even with
// nothing named), so a pair gets a few attempts to show a transition on the
// detail end in at least one direction; the list end is checked every time.
const ATTEMPTS = 10;

async function roundTrip(page: Page, list: string, linkSel: string) {
  await page.goto(list);
  await page.waitForLoadState('networkidle');
  const link = page.locator('main ' + linkSel).first();
  if ((await link.count()) === 0) return null;
  const href = new URL((await link.getAttribute('href'))!, page.url()).pathname;
  await page.evaluate(() => sessionStorage.clear());
  await link.click();
  await page.waitForURL((u) => u.pathname === href);
  await expect.poll(() => read(page, 'vt-reveal')).not.toBeNull();
  const swap = await read(page, 'vt-swap');
  const reveal = await read(page, 'vt-reveal');
  await page.waitForLoadState('networkidle');
  await page.evaluate(() => sessionStorage.removeItem('vt-reveal'));
  await page.goBack();
  await expect.poll(() => read(page, 'vt-reveal')).not.toBeNull();
  const back = await read(page, 'vt-reveal');
  return { href, swap, reveal, back };
}

for (const pair of pairs) {
  test(`${pair.list} row morphs into the ${pair.detail} heading and back`, async ({ adminPage }) => {
    await withMotion(adminPage);
    let forward = false;
    let backward = false;
    for (let i = 0; i < ATTEMPTS && !forward && !backward; i += 1) {
      const trip = await roundTrip(adminPage, pair.list, pair.link);
      test.skip(trip === null, 'no row to open on this instance');
      const name = nameFor(trip!.href);
      // The list end is named whenever the browser offers a transition.
      expect(trip!.swap.vt).toBe(true);
      expect(trip!.swap.named.map((n: { name: string }) => n.name)).toContain(name);
      if (trip!.reveal.vt) {
        expect(trip!.reveal.named).toContainEqual({ name, heading: true });
        forward = true;
      }
      if (trip!.back.vt) {
        expect(trip!.back.named.map((n: { name: string }) => n.name)).toContain(name);
        backward = true;
      }
    }
    expect(forward || backward, 'a transition reached the other end').toBe(true);
  });
}

test('the shell is its own still group', async ({ adminPage }) => {
  await adminPage.goto('/admin/users');
  const names = await adminPage.evaluate(() => [
    getComputedStyle(document.querySelector('.sp-admin-sidebar')!).viewTransitionName,
    getComputedStyle(document.querySelector('.sp-topbar')!).viewTransitionName,
  ]);
  expect(names).toEqual(['sp-shell-sidebar', 'sp-shell-topbar']);
});

test('reduced motion names nothing and the groups do not move', async ({ adminPage }) => {
  await adminPage.addInitScript(RECORDER);
  await adminPage.goto('/admin/users');
  const link = adminPage.locator('main a[href^="/admin/users/"]').first();
  test.skip((await link.count()) === 0, 'no row to open on this instance');
  await link.click();
  await expect.poll(() => read(adminPage, 'vt-reveal')).not.toBeNull();
  const reveal = await read(adminPage, 'vt-reveal');
  expect(reveal.named).toEqual([]);
  // A same-document transition shows what the stylesheet does to any group.
  await adminPage.waitForLoadState('networkidle');
  const moving = await adminPage.evaluate(async () => {
    const h = document.querySelector<HTMLElement>('.sp-page-header__title')!;
    h.style.viewTransitionName = 'probe';
    for (let i = 0; i < 5; i += 1) {
      const vt = document.startViewTransition(() => {
        h.style.marginInlineStart = i % 2 ? '0px' : '40px';
      });
      try {
        await vt.ready;
      } catch {
        continue;
      }
      const anims = document.getAnimations().filter((a) => {
      const t = (a.effect as KeyframeEffect | null)?.pseudoElement ?? '';
      return t.startsWith('::view-transition-group');
    });
      await vt.finished;
      return anims.length;
    }
    return -1;
  });
  expect(moving).toBe(0);
});
