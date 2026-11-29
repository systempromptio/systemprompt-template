// The console walk: every page in support/console-routes.json held to the
// same bar, in one pass.
//
// Per page: load stability (layout shift while data arrives at most 0.02, and
// no spinner where the region's shape is known), the shell, the tokens, a
// keyboard focus ring, the density bar at
// 1440, 1024, 768 and 390 wide (rows and row height at the two desktop widths;
// sideways scroll, clipped cells, truncated names and clipped primary actions
// at all four), and axe in light and dark failing on moderate findings.
//
// One test per page, so --shard splits the walk by page. Each worker signs in
// once: a context per principal from the storage state global-setup wrote,
// reused for every page that worker opens. Every check on a page runs even
// after one fails, and the test reports them all together.
//
// A waiver in the manifest excuses one check on one page. The check still
// runs: a waived check that passes fails the test, so a waiver is deleted the
// day it stops being needed.
import { test as base, expect, type Browser, type BrowserContext, type Page } from '@playwright/test';
import { expectAccessible, expectDensity } from './support/a11y';
import {
  CONSOLE_PAGES,
  resolveRoute,
  shapeOf,
  waiverFor,
  type CheckName,
  type ConsolePage,
} from './support/console-routes';
import { AUTH } from './support/fixtures';
import { expectNoSpinner, expectStableLoad } from './support/layout-shift';
import { expectFocusRing, expectShell, expectTokens } from './support/shared';

const WIDTHS = [
  { width: 1440, height: 900 },
  { width: 1024, height: 768 },
  { width: 768, height: 1024 },
  { width: 390, height: 844 },
] as const;

type Principal = NonNullable<ConsolePage['as']>;

const test = base.extend<object, { signedIn: Record<Principal, BrowserContext> }>({
  signedIn: [
    async ({ browser }: { browser: Browser }, use) => {
      const contexts = {
        admin: await browser.newContext({ storageState: AUTH.admin }),
        user: await browser.newContext({ storageState: AUTH.user }),
        anon: await browser.newContext(),
      };
      await use(contexts);
      await Promise.all(Object.values(contexts).map((c) => c.close()));
    },
    { scope: 'worker' },
  ],
});

/** Light or dark, through the media query and through data-theme when the page sets one. */
async function scheme(page: Page, colorScheme: 'light' | 'dark'): Promise<void> {
  await page.emulateMedia({ colorScheme });
  await page.evaluate((s) => {
    if (document.documentElement.hasAttribute('data-theme')) {
      document.documentElement.setAttribute('data-theme', s);
    }
  }, colorScheme);
}

for (const entry of CONSOLE_PAGES) {
  test(`${entry.template} (${entry.kind}) meets the console bar`, async ({ signedIn }) => {
    const page = await signedIn[entry.as ?? 'admin'].newPage();
    const failures: string[] = [];
    const chrome = entry.shell !== false;

    const check = async (name: CheckName, body: () => Promise<void>) => {
      const waiver = waiverFor(entry, name);
      let error: unknown = null;
      await test.step(name, async () => {
        try {
          await body();
        } catch (e) {
          error = e;
        }
      });
      if (error && !waiver) failures.push(`${name}: ${error instanceof Error ? error.message : String(error)}`);
      if (!error && waiver) {
        failures.push(`${name}: passes, so the waiver dated ${waiver.since} is stale; delete it from console-routes.json`);
      }
      if (error && waiver) {
        test.info().annotations.push({ type: 'waived', description: `${name} (${waiver.since}): ${waiver.reason}` });
      }
    };

    try {
      const url = await resolveRoute(page, entry);
      const open = async () => {
        const res = await page.goto(url);
        expect(res?.status(), `GET ${url}`).toBe(200);
        await expect(page.locator('h1').first()).toBeVisible();
      };

      await page.setViewportSize(WIDTHS[0]);
      await scheme(page, 'light');
      await open();
      await check('layout-shift', () => expectStableLoad(page));
      await check('spinner', () => expectNoSpinner(page));
      if (chrome) {
        const navPath = entry.nav ?? new URL(url, 'http://console.local').pathname;
        await check('shell', () => expectShell(page, navPath, 'prefix'));
      }
      await check('tokens', () => expectTokens(page));
      await check('focus', () => expectFocusRing(page));
      await check('axe-light', () => expectAccessible(page, 'moderate'));

      await scheme(page, 'dark');
      await open();
      await check('axe-dark', () => expectAccessible(page, 'moderate'));
      await scheme(page, 'light');

      for (const size of WIDTHS) {
        await page.setViewportSize(size);
        await open();
        await check(`density-${size.width}`, () =>
          expectDensity(page, shapeOf(entry), { rows: size.width >= 1024, chrome }),
        );
      }
    } catch (e) {
      // Why waivable: an id route whose seed has no row to follow is a dataset
      // gap, dated and owned in the manifest like any other known failure.
      const waiver = waiverFor(entry, 'open');
      if (waiver) {
        test.info().annotations.push({ type: 'waived', description: `open (${waiver.since}): ${waiver.reason}` });
      } else {
        failures.push(`open: ${e instanceof Error ? e.message : String(e)}`);
      }
    } finally {
      await page.close();
    }

    expect(failures, `${entry.template} at ${entry.route}:\n\n${failures.join('\n\n')}`).toEqual([]);
  });
}
