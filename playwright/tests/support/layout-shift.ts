// Load stability: what the reader sees while a page's data arrives. A page
// either renders its regions server side or draws a skeleton in the final
// layout, so the reveal moves nothing; a spinner is only for work whose shape
// is unknown, which no console page has.
import { expect, type Page } from '@playwright/test';

/** The most layout shift a page may show while it loads (a "good" CLS score is 0.1; the console bar is stricter). */
export const MAX_LOAD_SHIFT = 0.02;

/** Cumulative layout shift from navigation start until the page has been quiet for half a second. */
export async function loadShift(page: Page): Promise<number> {
  await page.waitForLoadState('networkidle');
  return page.evaluate(
    () =>
      new Promise<number>((resolve) => {
        let total = 0;
        let quietTimer = 0;
        const settle = () => {
          window.clearTimeout(quietTimer);
          quietTimer = window.setTimeout(() => {
            observer.disconnect();
            resolve(total);
          }, 500);
        };
        const observer = new PerformanceObserver((list) => {
          for (const entry of list.getEntries() as (PerformanceEntry & { value: number; hadRecentInput: boolean })[]) {
            if (!entry.hadRecentInput) total += entry.value;
          }
          settle();
        });
        observer.observe({ type: 'layout-shift', buffered: true });
        settle();
      }),
  );
}

export async function expectStableLoad(page: Page): Promise<void> {
  const shift = await loadShift(page);
  expect(shift, `cumulative layout shift while loading was ${shift.toFixed(4)}`).toBeLessThanOrEqual(MAX_LOAD_SHIFT);
}

const SPINNERS = '.sp-spinner, .sp-loading, .sp-login-spinner, [role="progressbar"]:not([aria-valuenow])';

/** No spinner is visible once the page has loaded and while its regions fill. */
export async function expectNoSpinner(page: Page): Promise<void> {
  const visible = await page.locator(SPINNERS).evaluateAll((els) =>
    els.filter((el) => (el as HTMLElement).checkVisibility()).map((el) => el.outerHTML.slice(0, 120)),
  );
  expect(visible, 'a spinner where the region has a known shape; draw a .sp-skeleton in its final layout').toEqual([]);
}
