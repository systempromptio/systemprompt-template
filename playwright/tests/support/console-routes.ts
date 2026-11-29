// The console route manifest (console-routes.json), typed, and the resolver
// that turns an id route into a real URL.
//
// The manifest is JSON so scripts/check-console-routes.sh can hold it against
// the template tree without node. An id route is resolved by opening the page
// its seed names and following the first link that matches, so the walk uses
// whatever the seeded dataset holds instead of pinning ids that go stale.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import type { Page } from '@playwright/test';
import type { PageShape } from './a11y';

export type PageKind = 'list' | 'detail' | 'form' | 'dashboard';
export type CheckName =
  | 'open'
  | 'shell'
  | 'tokens'
  | 'focus'
  | 'axe-light'
  | 'axe-dark'
  | 'layout-shift'
  | 'spinner'
  | `density-${1440 | 1024 | 768 | 390}`;

export interface ConsolePage {
  template: string;
  route: string;
  kind: PageKind;
  /** Who opens it; the admin unless it is an account page or the sign-in page. */
  as?: 'admin' | 'user' | 'anon';
  /** The density bar to hold, when it is not the one the kind implies. */
  density?: PageShape;
  /** For an id route: the page whose first matching link leads to one, opened
   *  with `query` when the link lives on one of its tabs. */
  seed?: { from: string; link: string; suffix?: string; query?: string };
  /** The sidebar item the page files itself under, when that is not an item
   *  whose path prefixes the route (setup sits under Settings). */
  nav?: string;
  /** False for pages drawn without the console shell (sign-in, device link). */
  shell?: boolean;
}

export interface Waiver {
  template: string;
  check: CheckName;
  since: string;
  reason: string;
  owner?: string;
}

interface Manifest {
  pages: ConsolePage[];
  waivers: Waiver[];
}

const MANIFEST: Manifest = JSON.parse(
  readFileSync(join(__dirname, 'console-routes.json'), 'utf8'),
);

export const CONSOLE_PAGES: ConsolePage[] = MANIFEST.pages;

const KIND_SHAPE: Record<PageKind, PageShape> = {
  list: 'list',
  detail: 'detail',
  form: 'form',
  dashboard: 'dashboard',
};

export function shapeOf(entry: ConsolePage): PageShape {
  return entry.density ?? KIND_SHAPE[entry.kind];
}

export function waiverFor(entry: ConsolePage, check: CheckName): Waiver | undefined {
  return MANIFEST.waivers.find((w) => w.template === entry.template && w.check === check);
}

const BY_TEMPLATE = new Map(CONSOLE_PAGES.map((p) => [p.template, p]));
const resolved = new Map<string, string>();

/** The URL to open for a manifest page, following its seed chain when its route has an id. */
export async function resolveRoute(page: Page, entry: ConsolePage): Promise<string> {
  if (!entry.route.includes('{')) return entry.route;
  const known = resolved.get(entry.template);
  if (known) return known;
  const seed = entry.seed;
  const from = seed && BY_TEMPLATE.get(seed.from);
  if (!seed || !from) throw new Error(`${entry.template}: id route ${entry.route} has no usable seed`);
  const parent = await resolveRoute(page, from);
  await page.goto(`${parent}${seed.query ?? ''}`);
  const href = await page.locator(seed.link).first().getAttribute('href', { timeout: 5_000 }).catch(() => null);
  if (!href) {
    throw new Error(
      `${entry.template}: no link matching ${seed.link} on ${parent}, so the seeded data has no ` +
        `${entry.template} to open. Seed one (playwright/setup/seed) or fix seed.link in console-routes.json.`,
    );
  }
  const url = new URL(href, 'http://console.local');
  const target = `${url.pathname.replace(/\/$/, '')}${seed.suffix ?? ''}${url.search}`;
  resolved.set(entry.template, target);
  return target;
}
