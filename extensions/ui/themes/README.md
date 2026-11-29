# Theme sources

One declaration per brand, `<brand>/theme.json`, read by core's theme
types (`ThemeDecl`, crate `systemprompt-theme`). Colours are OKLCH; every
role is set in both the light and the dark scheme. `themegen` (wave 2)
turns these files into the web, Android and iOS token files.

| Theme | Source it was transcribed from |
|---|---|
| `systemprompt` | The public site's tokens: `storage/files/css/core/{tokens-primitives,tokens,page-tokens,fonts}.css` in the site repository |
| `graphite` | `extensions/harness/theme/src/palettes/graphite.rs`, `scale.rs` and `extensions/harness/shared/src/motion.rs` |

`tools/themegen/tests/themes.rs` loads every `*/theme.json` here, resolves
it and runs the contrast pair table in both schemes (gate G3).

## Fonts

`systemprompt/fonts/{OpenSans,Inter}` are copies of the site's files. The
site ships no licence files beside them, so none are here; both families are
published under the SIL Open Font License 1.1, and the licence text has to be
added before these files are distributed in a build.

## How the systemprompt roles were chosen

Every role whose value the site defines is the site's value, checked byte for
byte against the site CSS in both schemes (`light-dark()` first and second
argument, `[data-theme="dark"]` overrides). Roles the site has no token for
were filled as follows:

| Role | Value | Why |
|---|---|---|
| `surface.sunken` | site `--sp-color-surface-alt` | the site's recessed ground |
| `surface.hover` | site `--sp-sidebar-hover-bg` | the site's only hover ground |
| `surface.selected` | site `--sp-sidebar-active-bg` | the site's only selected ground |
| `surface.overlay` | warm 900 at 0.5 light, black at 0.6 dark | no site scrim |
| `border.strong`, `control.border` | warm 500 light, warm 400 dark | the site border is decorative and does not reach 3:1 |
| `status.*.solid` | site `--sp-color-{success,warning,error,info}` | |
| `status.*.fg` | the template admin's `--sp-*-strong` (light), the site's 400 step (dark) | the site has no status text colour |
| `status.*.bg` | the solid at 0.14 (danger 0.12) | the template admin's `--sp-*-dim` |
| `status.*.on_solid` | warm 950 | dark text clears 4.5 on every site status colour; white does not |
| `diff.*_bg` | the status solid mixed 12% (hunk: info 10%) into `surface.app` | |
| `syntax.*` | site `page-tokens.css` `--sp-syntax-*`; `type_name` = class, `punctuation` = `--sp-syntax-fg`; constant = number, property = variable, tag = keyword, attribute = function | the site names eight of the thirteen roles |
| `interaction.*` | warm 900 / warm 50 at 0.04 to 0.10; selected = accent at 0.10 | the template's `--sp-color-surface-hover` and `--sp-accent-dim` |
| `selection.background` | accent at 0.20 | |
| `scrollbar.*` | warm 300 / 400 light, warm 600 / 500 dark, track transparent | |

Non-colour groups: type sizes are the upper bound of each site `clamp()`
(see gap H); space is the site's 4 px based scale; radius is uniform per step
(see gap E); elevation is the light scheme's shadows (see gap F). Metrics
(controls 32 / 40 / 48 px, rows 32 / 40 px from the admin density tokens,
44 px minimum hit target) and glyphs (14 / 16 / 20 px, stroke 2) have no site
token and are assumed.

## Motion: site durations as springs

A spring is written as a perceptual duration and a bounce
(`spring_css_linear` in core). Each site duration becomes a critically damped
spring (bounce 0, matching the site's `ease-out`, no overshoot) whose settle
time, as core's sampler measures it (position within 0.002, speed within 0.02
per second), equals the site duration to the millisecond. The duration
parameter was found by bisection on that settle rule.

| Spring | Site token | Site duration | `duration` (s) | `bounce` | Settles in |
|---|---|---|---|---|---|
| press | `--sp-duration-instant` | 50 ms | 0.0265 | 0 | 50 ms |
| hover | `--sp-duration-fast` | 100 ms | 0.0571 | 0 | 100 ms |
| control | `--sp-duration-normal` | 200 ms | 0.1237 | 0 | 200 ms |
| overlay | `(none; shares moderate)` | 300 ms | 0.1953 | 0 | 300 ms |
| disclosure | `--sp-duration-moderate` | 300 ms | 0.1953 | 0 | 300 ms |
| reflow | `--sp-duration-slow` | 400 ms | 0.2707 | 0 | 400 ms |
| morph | `--sp-duration-slower` | 600 ms | 0.4301 | 0 | 600 ms |

`pulse` has no site token; it keeps the desktop's 1.6 s period.

Graphite uses the desktop's two durations the same way (`FAST` 120 ms for
press, hover and control; `NORMAL` 180 ms for the rest):

| Spring | Settles in | `duration` (s) |
|---|---|---|
| press | 120 ms | 0.0699 |
| hover | 120 ms | 0.0699 |
| control | 120 ms | 0.0699 |
| overlay | 180 ms | 0.1099 |
| disclosure | 180 ms | 0.1099 |
| reflow | 180 ms | 0.1099 |
| morph | 180 ms | 0.1099 |

## Graphite

Every colour the palette file sets is transcribed exactly: each sRGB byte
triple was converted to OKLCH at four decimals and checked to convert back to
the same bytes. The palette file has no icon, interaction or control colours
and one scrollbar colour; those roles refer to other roles (icons to text,
`icon.accent` to `text.accent`, `control.checked` to `border.focus`,
interactions to `text.primary` and the accent at 0.06 to 0.12, the scrollbar
hover to the thumb at +0.15 alpha). Leading `snug` (1.35) and `relaxed` (1.6),
radius `xs` (2 px), elevation, glyph stroke and the minimum hit target are
not in the desktop scale and are assumed. Graphite's `css` table is the
systemprompt table without the ramp aliases (graphite has no ramps).

## Contrast changes

The site's own colours fail these pairs of core's contrast table. Each was
changed by the smallest lightness step (0.001, chroma and hue kept) that
clears every pair it is in; the site ramp steps are untouched, the role now
holds a literal. The accent changes touch the reserved accent ruling (F-O1).

| Scheme | Role | Site value | Failing pair (ratio, needs) | Now |
|---|---|---|---|---|
| light | `accent.base` | orange 600, `oklch(0.67 0.18 50)` | `text.on_accent` on it 3.17, 4.5; `border.focus`, `control.checked`, `icon.accent` on `surface.sunken` 2.92, 3 | `oklch(0.58 0.18 50)` |
| light | `accent.hover` | orange 500, `oklch(0.72 0.17 52)` | `text.on_accent` on it 2.62, 4.5 | `oklch(0.582 0.17 52)` |
| light | `syntax.variable` (and `syntax.property`) | `oklch(0.60 0.16 55)` | on `diff.removed_bg` 3.62, on `surface.sunken` 3.82, on `surface.raised` 4.16, needs 4.5 | `oklch(0.546 0.16 55)` |
| dark | `accent.base` | orange 500, `oklch(0.72 0.17 52)` | `text.on_accent` on it 2.62, 4.5; `icon.on_accent`, `control.on_checked` 2.62, 3 | `oklch(0.582 0.17 52)` |
| dark | `accent.hover` | orange 400, `oklch(0.75 0.16 52)` | `text.on_accent` on it 2.34, 4.5 | `oklch(0.582 0.16 52)` |
| dark | `accent.active` | orange 600, `oklch(0.67 0.18 50)` | `text.on_accent` on it 3.17, 4.5 | `oklch(0.58 0.18 50)` |
| dark | `surface.selected` | `--sp-sidebar-active-bg`, `oklch(0.34 0.02 52)` | `text.muted` on it 4.41, `status.danger.fg` 4.09, `status.info.fg` 4.44, needs 4.5 | `oklch(0.313 0.02 52)` |

The alternative for the accent fills is dark text on the site's orange
(`text.on_accent` = warm 950 clears 4.5 on every orange fill) with the accent
left as it is; that is a larger lightness change to one role and is left to
the accent ruling.

Graphite: the dark `accent.base` (`#2563eb`, `oklch(0.5461 0.2152 262.8809)`)
measures 2.94 on `surface.raised` against the 3:1 large-text pair for the
accent fill; it is now `oklch(0.5511 0.2152 262.8809)` (`#2665ed`), which
keeps `text.on_accent` on it above 4.5.

## The css alias table

The table must name every `--sp-*` custom property the template's token
files define. The list is produced with (from the repository root):

```sh
grep -ohE '^\s*--sp-[a-z0-9-]+\s*:' \
  storage/files/css/core/{tokens,variables,page-tokens}.css \
  storage/files/css/admin/01-tokens-*.css \
  | sed -E 's/^\s*//; s/\s*:$//' | sort -u
```

and the names the table does not cover with:

```sh
comm -23 <(that command) \
  <(jq -r '.css | keys[]' extensions/ui/themes/systemprompt/theme.json | sort -u)
```

On 2026-11-29 the listing has 535 names. The table maps
210. The other 325 cannot be written with the current
format without bending the data; each group below is a format gap, reported
in the hand-off note with a proposed extension to the core types.

### A. Colours that no role carries (page, chart, rank, badge, sidebar, platform and terminal colours; scheme-dependent pairs; tints mixed with `transparent`)

200 names: `--sp-avatar-tone-0`, `--sp-avatar-tone-1`, `--sp-avatar-tone-10`, `--sp-avatar-tone-11`, `--sp-avatar-tone-2`, `--sp-avatar-tone-3`, `--sp-avatar-tone-4`, `--sp-avatar-tone-5`, `--sp-avatar-tone-6`, `--sp-avatar-tone-7`, `--sp-avatar-tone-8`, `--sp-avatar-tone-9`, `--sp-badge-accent-bg`, `--sp-badge-accent-fg`, `--sp-badge-danger-bg`, `--sp-badge-danger-fg`, `--sp-badge-purple`, `--sp-badge-purple-dim`, `--sp-badge-warning-bg`, `--sp-badge-warning-fg`, `--sp-bg-glass`, `--sp-bg-glass-border`, `--sp-bg-warning`, `--sp-border-primary`, `--sp-brand-green`, `--sp-card-bg-glass`, `--sp-chart-amber`, `--sp-chart-blue`, `--sp-chart-cyan`, `--sp-chart-green`, `--sp-chart-indigo`, `--sp-chart-purple`, `--sp-chart-red`, `--sp-client-black`, `--sp-client-cards-card-bg`, `--sp-client-grey`, `--sp-client-orange`, `--sp-client-sand`, `--sp-client-sand-60`, `--sp-client-teal`, `--sp-client-tints-cta-orange`, `--sp-client-tints-orange-3`, `--sp-client-yellow`, `--sp-color-accent-blue`, `--sp-color-accent-coral`, `--sp-color-accent-mint`, `--sp-color-accent-rose`, `--sp-color-accent-sky`, `--sp-color-background-dark`, `--sp-color-border-primary-10`, `--sp-color-border-primary-15`, `--sp-color-border-primary-20`, `--sp-color-brand-pill-bg`, `--sp-color-chat-bubble-ai`, `--sp-color-chat-bubble-ai-border`, `--sp-color-chat-bubble-user`, `--sp-color-header-bg`, `--sp-color-header-border`, `--sp-color-hero-bg`, `--sp-color-hiw-badge-bg`, `--sp-color-hiw-connected`, `--sp-color-hiw-inline-code-bg`, `--sp-color-hiw-nav-active-bg`, `--sp-color-hiw-nav-active-text`, `--sp-color-hiw-step-number`, `--sp-color-hiw-sync-btn-bg`, `--sp-color-hiw-tool-bg`, `--sp-color-hiw-tool-header`, `--sp-color-hiw-tool-text`, `--sp-color-hiw-warning-bg`, `--sp-color-hiw-warning-border`, `--sp-color-hiw-warning-text`, `--sp-color-mini-terminal-bg`, `--sp-color-mini-terminal-body-end`, `--sp-color-mini-terminal-border`, `--sp-color-mini-terminal-header`, `--sp-color-mini-terminal-title`, `--sp-color-mockup-badge`, `--sp-color-mockup-bg`, `--sp-color-mockup-border`, `--sp-color-mockup-chrome`, `--sp-color-mockup-chrome-border`, `--sp-color-mockup-input`, `--sp-color-mockup-sidebar`, `--sp-color-neutral-300`, `--sp-color-neutral-400`, `--sp-color-neutral-500`, `--sp-color-neutral-600`, `--sp-color-neutral-800`, `--sp-color-neutral-black`, `--sp-color-platform-hackernews`, `--sp-color-platform-linkedin`, `--sp-color-platform-substack`, `--sp-color-platform-terminal`, `--sp-color-platform-terminal-bright`, `--sp-color-platform-x`, `--sp-color-surface-variant`, `--sp-color-text-inverted`, `--sp-drawer-overlay`, `--sp-feed-cyan`, `--sp-feed-gold`, `--sp-feed-indigo`, `--sp-feed-purple`, `--sp-login-glow`, `--sp-nav-label-1`, `--sp-nav-label-2`, `--sp-nav-label-3`, `--sp-nav-label-4`, `--sp-nav-label-5`, `--sp-overlay-heavy`, `--sp-overlay-light`, `--sp-primitive-accent-red`, `--sp-progress-amber-from`, `--sp-progress-amber-to`, `--sp-progress-green-from`, `--sp-progress-green-to`, `--sp-progress-red-from`, `--sp-progress-red-to`, `--sp-rank-1-bg`, `--sp-rank-1-color`, `--sp-rank-1-ladder-bg`, `--sp-rank-10-bg`, `--sp-rank-10-color`, `--sp-rank-10-ladder-bg`, `--sp-rank-2-bg`, `--sp-rank-2-color`, `--sp-rank-3-bg`, `--sp-rank-3-color`, `--sp-rank-3-ladder-bg`, `--sp-rank-4-bg`, `--sp-rank-4-color`, `--sp-rank-5-bg`, `--sp-rank-5-color`, `--sp-rank-5-ladder-bg`, `--sp-rank-6-bg`, `--sp-rank-6-color`, `--sp-rank-7-bg`, `--sp-rank-7-color`, `--sp-rank-7-ladder-bg`, `--sp-rank-8-bg`, `--sp-rank-8-color`, `--sp-rank-9-bg`, `--sp-rank-9-color`, `--sp-rank-tier-1-bg`, `--sp-rank-tier-1-color`, `--sp-rank-tier-10-bg`, `--sp-rank-tier-10-color`, `--sp-rank-tier-2-bg`, `--sp-rank-tier-2-color`, `--sp-rank-tier-3-bg`, `--sp-rank-tier-3-color`, `--sp-rank-tier-4-bg`, `--sp-rank-tier-4-color`, `--sp-rank-tier-5-bg`, `--sp-rank-tier-5-color`, `--sp-rank-tier-6-bg`, `--sp-rank-tier-6-color`, `--sp-rank-tier-7-bg`, `--sp-rank-tier-7-color`, `--sp-rank-tier-8-bg`, `--sp-rank-tier-8-color`, `--sp-rank-tier-9-bg`, `--sp-rank-tier-9-color`, `--sp-rarity-epic-bg`, `--sp-rarity-epic-fg`, `--sp-section-audit`, `--sp-section-audit-dim`, `--sp-section-color`, `--sp-section-dashboard`, `--sp-section-dashboard-dim`, `--sp-section-export`, `--sp-section-export-dim`, `--sp-section-plugins`, `--sp-section-plugins-dim`, `--sp-section-skills`, `--sp-section-skills-dim`, `--sp-section-users`, `--sp-section-users-dim`, `--sp-shadow-a04`, `--sp-shadow-a07`, `--sp-shadow-a10`, `--sp-shadow-color`, `--sp-shimmer-from`, `--sp-shimmer-to`, `--sp-shimmer-via`, `--sp-sidebar-active-color`, `--sp-sidebar-bg`, `--sp-sidebar-brand-glow`, `--sp-sidebar-control-bg`, `--sp-sidebar-control-bg-hover`, `--sp-sidebar-edge-line`, `--sp-sso-brand`, `--sp-sso-brand-hover`, `--sp-syntax-bg`, `--sp-syntax-bg-dark`, `--sp-syntax-fg-dark`, `--sp-terminal-dot-close`, `--sp-terminal-dot-maximize`, `--sp-terminal-dot-minimize`, `--sp-text-on-dark`

### B. Gradients

14 names: `--sp-bg-accent-wash`, `--sp-bg-hero-gradient`, `--sp-bg-main-accent-br`, `--sp-bg-main-accent-tl`, `--sp-bg-main-gradient`, `--sp-bg-surface-gradient`, `--sp-bg-surface-raised-gradient`, `--sp-brand-gradient`, `--sp-brand-gradient-reverse`, `--sp-card-bg-gradient`, `--sp-color-final-cta-gradient`, `--sp-feature-hero-gradient-from`, `--sp-feature-hero-gradient-mid`, `--sp-feature-hero-gradient-to`

### C. Bare channel triplets (`r, g, b`, `h, s%, l%`, a hue number)

22 names: `--sp-brand-glow-hsl`, `--sp-brand-glow-soft-hsl`, `--sp-brand-hue`, `--sp-color-accent-blue-rgb`, `--sp-color-accent-rose-rgb`, `--sp-color-accent-sky-rgb`, `--sp-color-black-rgb`, `--sp-color-error-rgb`, `--sp-color-info-rgb`, `--sp-color-neutral-400-rgb`, `--sp-color-neutral-600-rgb`, `--sp-color-neutral-800-rgb`, `--sp-color-platform-hackernews-rgb`, `--sp-color-platform-linkedin-rgb`, `--sp-color-platform-substack-rgb`, `--sp-color-platform-terminal-rgb`, `--sp-color-platform-x-rgb`, `--sp-color-primary-rgb`, `--sp-color-success-rgb`, `--sp-color-warning-rgb`, `--sp-color-white-rgb`, `--sp-terminal-bg-rgb`

### D. Layout constants (z-index, widths, heights, density, breakpoints)

32 names: `--sp-card-border-width`, `--sp-container-max`, `--sp-density-cell-line`, `--sp-density-cell-x`, `--sp-density-cell-y`, `--sp-density-gap`, `--sp-density-row`, `--sp-density-section`, `--sp-density-tile`, `--sp-density-tile-h`, `--sp-gutter`, `--sp-header-height`, `--sp-scrollbar-width`, `--sp-sidebar-left-width`, `--sp-sidebar-right-width`, `--sp-table-cell-max`, `--sp-z-base`, `--sp-z-content`, `--sp-z-dropdown`, `--sp-z-lightbox`, `--sp-z-mobile-menu`, `--sp-z-modal`, `--sp-z-modal-backdrop`, `--sp-z-navigation`, `--sp-z-panel`, `--sp-z-sidebar`, `--sp-z-sidebar-drawer`, `--sp-z-sidebar-toggle`, `--sp-z-sticky`, `--sp-z-sticky-header`, `--sp-z-toast`, `--sp-z-tooltip`

### E. Notched corners

10 names: `--sp-card-radius`, `--sp-card-radius-main`, `--sp-card-radius-notch`, `--sp-corners-inner-lg`, `--sp-corners-inner-md`, `--sp-corners-inner-sm`, `--sp-corners-lg`, `--sp-corners-md`, `--sp-corners-sm`, `--sp-corners-xl`

### F. Named shadow stacks beyond the five elevation levels

18 names: `--sp-card-shadow`, `--sp-card-shadow-highlight`, `--sp-card-shadow-hover`, `--sp-shadow-accent`, `--sp-shadow-accent-md`, `--sp-shadow-accent-sm`, `--sp-shadow-card`, `--sp-shadow-card-hover`, `--sp-shadow-drawer-panel`, `--sp-shadow-elevated`, `--sp-shadow-float`, `--sp-shadow-focus-inset`, `--sp-shadow-hero`, `--sp-shadow-inner-glow`, `--sp-shadow-inset-sm`, `--sp-shadow-lift`, `--sp-shadow-login-card`, `--sp-text-shadow-badge`

### G. Space and radius steps outside the closed scales

9 names: `--sp-radius-xxl`, `--sp-space-05`, `--sp-space-10`, `--sp-space-15`, `--sp-space-20`, `--sp-space-24`, `--sp-space-32`, `--sp-space-5`, `--sp-space-7`

### H. Fluid type steps and letter spacing

7 names: `--sp-text-2xs`, `--sp-text-4xl`, `--sp-text-kpi`, `--sp-text-md`, `--sp-tracking-normal`, `--sp-tracking-tight`, `--sp-tracking-wide`

### I. Durations, transitions and cubic-bezier easings without a spring

13 names: `--sp-animation-fast`, `--sp-animation-normal`, `--sp-animation-slow`, `--sp-duration-micro`, `--sp-ease-bounce`, `--sp-ease-default`, `--sp-ease-in`, `--sp-ease-in-out`, `--sp-ease-out`, `--sp-ease-spring`, `--sp-transition-fast`, `--sp-transition-normal`, `--sp-transition-slow`

## Intended changes

Where a template name's value today differs from the theme's, the theme wins
(it is the site's value, or the role the name now stands for). The web
cut-over lane checks render-diff against this list. Values are the resolved
sRGB bytes; an alpha follows a slash. Rows whose template value already equals
the theme's are left out. Two changes cover most rows: the template's HSL
brand ramp (`--sp-brand-*`) becomes the site's OKLCH orange ramp, and the
admin's neutral-grey ramp with its red accent (`--sp-primitive-brand-*`,
`--sp-primary-*`, `--sp-accent` = `oklch(0.615 0.245 29)`) becomes the
site's warm ramp and orange accent.

| Name | Template file | Template value | Theme target | Theme value |
|---|---|---|---|---|
| `--sp-accent` | admin/01-tokens-semantic.css | `var(--sp-primitive-accent-red)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-accent-dim` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 10%, transparent)` | role interaction.selected | #e86d00 / 0.1 light, #f58028 / 0.1 dark |
| `--sp-accent-fill` | admin/01-tokens-semantic.css | `oklch(0.535 0.200 29)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-accent-hover` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 88%, var(--sp-primitive-black))` | role accent.hover | #f58028 light, #fb8d41 dark |
| `--sp-accent-strong` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 18%, transparent)` | role selection.background | #e86d00 / 0.2 light, #f58028 / 0.2 dark |
| `--sp-accent-surface` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 6%, var(--sp-bg-surface))` | role accent.subtle | #ffeee2 light, #35190c dark |
| `--sp-accent-text` | admin/01-tokens-semantic.css | `oklch(0.495 0.180 29)` | role text.accent | #933e00 light, #ff9b57 dark |
| `--sp-bg-base` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-100)` | role surface.app | #ffffff light, #1a1512 dark |
| `--sp-bg-canvas` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-50)` | role surface.sunken | #f7f5f2 light, #2b2522 dark |
| `--sp-bg-card-header` | admin/01-tokens-surface.css | `var(--sp-primitive-brand-50)` | role surface.sunken | #f7f5f2 light, #2b2522 dark |
| `--sp-bg-input` | admin/01-tokens-semantic.css | `var(--sp-primitive-white)` | role control.background | #ffffff light, #302a27 dark |
| `--sp-bg-main` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-100)` | role surface.app | #ffffff light, #1a1512 dark |
| `--sp-bg-surface` | admin/01-tokens-semantic.css | `var(--sp-primitive-white)` | role surface.panel | #fcfaf7 light, #26201d dark |
| `--sp-bg-surface-alt` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-50)` | role surface.sunken | #f7f5f2 light, #2b2522 dark |
| `--sp-bg-surface-overlay` | admin/01-tokens-semantic.css | `var(--sp-primitive-white)` | role surface.raised | #ffffff light, #302a27 dark |
| `--sp-bg-surface-raised` | admin/01-tokens-semantic.css | `var(--sp-primitive-white)` | role surface.raised | #ffffff light, #302a27 dark |
| `--sp-bg-tertiary` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-100)` | role surface.hover | #f4f1ee light, #322c29 dark |
| `--sp-border-default` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-200)` | role border.divider | #e8e4df light, #3c3733 dark |
| `--sp-border-strong` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-300)` | role border.strong | #706b66 light, #a39d98 dark |
| `--sp-border-subtle` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-primitive-brand-700) 8%, transparent)` | role border.subtle | #f4f1ee light, #231e1b dark |
| `--sp-brand-100` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 90%)` | ramp orange.100 | #ffe1cc |
| `--sp-brand-200` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 80%)` | ramp orange.200 | #ffbe91 |
| `--sp-brand-300` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 70%)` | ramp orange.300 | #ff9b57 |
| `--sp-brand-400` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 65%)` | ramp orange.400 | #fb8d41 |
| `--sp-brand-50` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 95%)` | ramp orange.50 | #ffeee2 |
| `--sp-brand-500` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 60%)` | ramp orange.500 | #f58028 |
| `--sp-brand-600` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 50%)` | ramp orange.600 | #e86d00 |
| `--sp-brand-700` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 40%)` | ramp orange.700 | #bd5300 |
| `--sp-brand-800` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 30%)` | ramp orange.800 | #933e00 |
| `--sp-brand-900` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 20%)` | ramp orange.900 | #652e0f |
| `--sp-brand-950` | core/variables.css | `hsl(var(--sp-brand-hue), 91%, 10%)` | ramp orange.950 | #35190c |
| `--sp-color-background` | core/variables.css | `#FAFAF9` | role surface.app | #ffffff light, #1a1512 dark |
| `--sp-color-border` | core/variables.css | `#D6D3D1` | role border.divider | #e8e4df light, #3c3733 dark |
| `--sp-color-error` | core/variables.css | `#ef4444` | role status.danger.solid | #ed4042 light, #f66b71 dark |
| `--sp-color-info` | core/variables.css | `#3b82f6` | role status.info.solid | #3f82f0 light, #53a3f2 dark |
| `--sp-color-primary` | core/variables.css | `hsl(28, 91%, 50%)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-color-primary-dark` | core/variables.css | `hsl(28, 91%, 37%)` | role accent.active | #bd5300 light, #e86d00 dark |
| `--sp-color-primary-hover` | core/variables.css | `hsl(28, 91%, 43%)` | role accent.hover | #f58028 light, #fb8d41 dark |
| `--sp-color-success` | core/variables.css | `#22c55e` | role status.success.solid | #00c471 light, #1bd79e dark |
| `--sp-color-surface` | core/variables.css | `#F5F5F4` | role surface.panel | #fcfaf7 light, #26201d dark |
| `--sp-color-surface-dark` | core/variables.css | `#E7E5E4` | role surface.active | #e8e4df light, #4f4945 dark |
| `--sp-color-surface-elevated` | core/variables.css | `#FAFAF9` | role surface.raised | #ffffff light, #302a27 dark |
| `--sp-color-surface-hover` | core/variables.css | `rgba(0, 0, 0, 0.04)` | role interaction.hover | #1a1512 / 0.04 light, #faf8f6 / 0.06 dark |
| `--sp-color-text` | core/variables.css | `#0F172A` | role text.primary | #1a1512 light, #faf8f6 dark |
| `--sp-color-text-disabled` | core/variables.css | `#A8A29E` | role text.disabled | #a39d98 light, #4f4945 dark |
| `--sp-color-text-muted` | core/variables.css | `#A8A29E` | role text.muted | #706b66 light, #a39d98 dark |
| `--sp-color-text-primary` | core/variables.css | `#0F172A` | role text.primary | #1a1512 light, #faf8f6 dark |
| `--sp-color-text-secondary` | core/variables.css | `#475569` | role text.secondary | #4f4945 light, #d6d0cb dark |
| `--sp-color-warning` | core/variables.css | `#fbbf24` | role status.warning.solid | #f7be2b light, #eba002 dark |
| `--sp-danger` | admin/01-tokens-semantic.css | `var(--sp-primitive-red-500)` | role status.danger.solid | #ed4042 light, #f66b71 dark |
| `--sp-danger-dim` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-danger) 12%, transparent)` | role status.danger.bg | #ed4042 / 0.12 light, #f66b71 / 0.12 dark |
| `--sp-danger-strong` | admin/01-tokens-semantic.css | `oklch(0.505 0.140 25)` | role status.danger.fg | #a63c39 light, #f66b71 dark |
| `--sp-duration-fast` | core/tokens.css | `150ms` | spring hover | spring hover, settles in 100ms |
| `--sp-duration-fast` | admin/01-tokens-scale.css | `100ms` | spring hover | spring hover, settles in 100ms |
| `--sp-duration-instant` | admin/01-tokens-scale.css | `50ms` | spring press | spring press, settles in 50ms |
| `--sp-duration-moderate` | admin/01-tokens-scale.css | `300ms` | spring disclosure | spring disclosure, settles in 300ms |
| `--sp-duration-normal` | core/tokens.css | `250ms` | spring control | spring control, settles in 200ms |
| `--sp-duration-normal` | admin/01-tokens-scale.css | `200ms` | spring control | spring control, settles in 200ms |
| `--sp-duration-slow` | admin/01-tokens-scale.css | `400ms` | spring reflow | spring reflow, settles in 400ms |
| `--sp-duration-slower` | admin/01-tokens-scale.css | `600ms` | spring morph | spring morph, settles in 600ms |
| `--sp-focus-ring` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 55%, transparent)` | role border.focus | #e86d00 light, #f58028 dark |
| `--sp-font-body` | core/tokens.css | `'OpenSans', -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif` | font ui | OpenSans, OpenSans Fallback, ... |
| `--sp-font-body` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font ui | OpenSans, OpenSans Fallback, ... |
| `--sp-font-brand` | core/tokens.css | `inherit` | font display | Inter, Inter Fallback, ... |
| `--sp-font-brand` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font display | Inter, Inter Fallback, ... |
| `--sp-font-family` | admin/01-tokens-semantic.css | `"Inter", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif` | font ui | OpenSans, OpenSans Fallback, ... |
| `--sp-font-heading` | core/tokens.css | `'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif` | font display | Inter, Inter Fallback, ... |
| `--sp-font-heading` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font display | Inter, Inter Fallback, ... |
| `--sp-font-mono` | admin/01-tokens-semantic.css | `"Roboto Mono", "SF Mono", "Cascadia Code", "Fira Code", monospace` | font mono | ui-monospace, Cascadia Code, ... |
| `--sp-info` | admin/01-tokens-semantic.css | `var(--sp-primitive-blue-500)` | role status.info.solid | #3f82f0 light, #53a3f2 dark |
| `--sp-info-strong` | admin/01-tokens-semantic.css | `oklch(0.500 0.140 259)` | role status.info.fg | #2d61b1 light, #53a3f2 dark |
| `--sp-interactive` | admin/01-tokens-semantic.css | `var(--sp-primitive-accent-red)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-leading-normal` | admin/01-tokens-scale.css | `1.45` | leading normal | 1.5 |
| `--sp-overlay-medium` | admin/01-tokens-layout.css | `color-mix(in oklch, var(--sp-shadow-color) 50%, transparent)` | role surface.overlay | #1a1512 / 0.5 light, #000000 / 0.6 dark |
| `--sp-primary-100` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-100)` | ramp warm.100 | #f4f1ee |
| `--sp-primary-200` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-200)` | ramp warm.200 | #e8e4df |
| `--sp-primary-300` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-300)` | ramp warm.300 | #d6d0cb |
| `--sp-primary-400` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-400)` | ramp warm.400 | #a39d98 |
| `--sp-primary-50` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-50)` | ramp warm.50 | #faf8f6 |
| `--sp-primary-500` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-500)` | ramp warm.500 | #706b66 |
| `--sp-primary-600` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-600)` | ramp warm.600 | #4f4945 |
| `--sp-primary-700` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-700)` | ramp warm.700 | #3c3733 |
| `--sp-primary-800` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-800)` | ramp warm.800 | #231e1b |
| `--sp-primary-900` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-900)` | ramp warm.900 | #1a1512 |
| `--sp-primary-950` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-950)` | ramp warm.950 | #0b0605 |
| `--sp-primitive-amber-500` | admin/01-tokens-primitives.css | `oklch(0.823 0.157 82)` | ramp amber.500 | #f7be2b |
| `--sp-primitive-blue-500` | admin/01-tokens-primitives.css | `oklch(0.623 0.214 259)` | ramp blue.500 | #3f82f0 |
| `--sp-primitive-brand-100` | admin/01-tokens-primitives.css | `oklch(0.950 0.004 80)` | ramp warm.100 | #f4f1ee |
| `--sp-primitive-brand-200` | admin/01-tokens-primitives.css | `oklch(0.891 0 0)` | ramp warm.200 | #e8e4df |
| `--sp-primitive-brand-300` | admin/01-tokens-primitives.css | `oklch(0.775 0 0)` | ramp warm.300 | #d6d0cb |
| `--sp-primitive-brand-400` | admin/01-tokens-primitives.css | `oklch(0.548 0 0)` | ramp warm.400 | #a39d98 |
| `--sp-primitive-brand-50` | admin/01-tokens-primitives.css | `oklch(0.972 0.006 95)` | ramp warm.50 | #faf8f6 |
| `--sp-primitive-brand-500` | admin/01-tokens-primitives.css | `oklch(0.407 0 0)` | ramp warm.500 | #706b66 |
| `--sp-primitive-brand-600` | admin/01-tokens-primitives.css | `oklch(0.264 0 0)` | ramp warm.600 | #4f4945 |
| `--sp-primitive-brand-700` | admin/01-tokens-primitives.css | `oklch(0.196 0 0)` | ramp warm.700 | #3c3733 |
| `--sp-primitive-brand-800` | admin/01-tokens-primitives.css | `oklch(0.150 0 0)` | ramp warm.800 | #231e1b |
| `--sp-primitive-brand-900` | admin/01-tokens-primitives.css | `oklch(0.117 0 0)` | ramp warm.900 | #1a1512 |
| `--sp-primitive-brand-950` | admin/01-tokens-primitives.css | `oklch(0.072 0 0)` | ramp warm.950 | #0b0605 |
| `--sp-primitive-green-500` | admin/01-tokens-primitives.css | `oklch(0.727 0.194 149)` | ramp green.500 | #00c471 |
| `--sp-primitive-red-500` | admin/01-tokens-primitives.css | `oklch(0.637 0.208 25)` | ramp red.500 | #ed4042 |
| `--sp-primitive-warm-100` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-100)` | ramp warm.100 | #f4f1ee |
| `--sp-primitive-warm-200` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-200)` | ramp warm.200 | #e8e4df |
| `--sp-primitive-warm-300` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-300)` | ramp warm.300 | #d6d0cb |
| `--sp-primitive-warm-400` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-300)` | ramp warm.400 | #a39d98 |
| `--sp-primitive-warm-50` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-50)` | ramp warm.50 | #faf8f6 |
| `--sp-primitive-warm-500` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-400)` | ramp warm.500 | #706b66 |
| `--sp-primitive-warm-600` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-500)` | ramp warm.600 | #4f4945 |
| `--sp-primitive-warm-700` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-600)` | ramp warm.700 | #3c3733 |
| `--sp-primitive-warm-800` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-700)` | ramp warm.800 | #231e1b |
| `--sp-primitive-warm-900` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-700)` | ramp warm.900 | #1a1512 |
| `--sp-primitive-warm-950` | admin/01-tokens-primitives.css | `var(--sp-primitive-brand-900)` | ramp warm.950 | #0b0605 |
| `--sp-radius-lg` | admin/01-tokens-scale.css | `0.875rem` | radius lg | 12px |
| `--sp-radius-md` | admin/01-tokens-scale.css | `0.625rem` | radius md | 8px |
| `--sp-radius-sm` | admin/01-tokens-scale.css | `0.375rem` | radius sm | 4px |
| `--sp-radius-xl` | admin/01-tokens-scale.css | `1.125rem` | radius xl | 16px |
| `--sp-scrollbar-thumb` | admin/01-tokens-surface.css | `var(--sp-warm-300)` | role scrollbar.thumb | #d6d0cb light, #4f4945 dark |
| `--sp-scrollbar-thumb-hover` | admin/01-tokens-surface.css | `var(--sp-warm-400)` | role scrollbar.thumb_hover | #a39d98 light, #706b66 dark |
| `--sp-scrollbar-track` | admin/01-tokens-surface.css | `transparent` | role scrollbar.track | #000000 / 0 |
| `--sp-shadow-lg` | core/tokens.css | `0 10px 20px rgba(0, 0, 0, 0.1)` | shadow lg | elevation lg |
| `--sp-shadow-lg` | admin/01-tokens-shadow.css | `0 10px 25px var(--sp-shadow-a10), 0 4px 10px var(--sp-shadow-a07)` | shadow lg | elevation lg |
| `--sp-shadow-md` | core/tokens.css | `0 4px 8px rgba(0, 0, 0, 0.08)` | shadow md | elevation md |
| `--sp-shadow-md` | admin/01-tokens-shadow.css | `0 4px 8px var(--sp-shadow-a07), 0 2px 4px var(--sp-shadow-a04)` | shadow md | elevation md |
| `--sp-shadow-sm` | core/tokens.css | `0 2px 4px rgba(0, 0, 0, 0.06)` | shadow sm | elevation sm |
| `--sp-shadow-sm` | admin/01-tokens-shadow.css | `0 1px 3px var(--sp-shadow-a07), 0 1px 2px var(--sp-shadow-a04)` | shadow sm | elevation sm |
| `--sp-shadow-xl` | admin/01-tokens-shadow.css | `0 20px 40px var(--sp-shadow-a10), 0 8px 16px var(--sp-shadow-a07)` | shadow xl | elevation xl |
| `--sp-shadow-xs` | admin/01-tokens-shadow.css | `0 1px 2px var(--sp-shadow-a04)` | shadow xs | elevation xs |
| `--sp-sidebar-active-bg` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 8%, transparent)` | role surface.selected | #f7ece5 light, #41352f dark |
| `--sp-sidebar-border` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-200)` | role border.divider | #e8e4df light, #3c3733 dark |
| `--sp-sidebar-hover-bg` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-100)` | role surface.hover | #f4f1ee light, #322c29 dark |
| `--sp-sidebar-scrollbar-thumb` | admin/01-tokens-surface.css | `var(--sp-primitive-brand-300)` | role scrollbar.thumb | #d6d0cb light, #4f4945 dark |
| `--sp-sidebar-text` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-500)` | role text.secondary | #4f4945 light, #d6d0cb dark |
| `--sp-sidebar-text-hover` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-700)` | role text.primary | #1a1512 light, #faf8f6 dark |
| `--sp-sidebar-text-muted` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-400)` | role text.muted | #706b66 light, #a39d98 dark |
| `--sp-success` | admin/01-tokens-semantic.css | `var(--sp-primitive-green-500)` | role status.success.solid | #00c471 light, #1bd79e dark |
| `--sp-success-dim` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-success) 14%, transparent)` | role status.success.bg | #00c471 / 0.14 light, #1bd79e / 0.14 dark |
| `--sp-success-strong` | admin/01-tokens-semantic.css | `oklch(0.480 0.120 149)` | role status.success.fg | #1c6f35 light, #1bd79e dark |
| `--sp-syntax-class` | core/variables.css | `#FFC55B` | role syntax.type_name | #6f3bb2 light, #c9acff dark |
| `--sp-syntax-class` | core/page-tokens.css | `light-dark(oklch(0.48 0.18 300), oklch(0.80 0.12 300))` | role syntax.type_name | #6f3bb2 light, #c9acff dark |
| `--sp-syntax-comment` | core/variables.css | `#A8A29E` | role syntax.comment | #706b66 light, #a39d98 dark |
| `--sp-syntax-comment` | core/page-tokens.css | `light-dark(oklch(0.53 0.01 65), var(--sp-primitive-warm-400))` | role syntax.comment | #706b66 light, #a39d98 dark |
| `--sp-syntax-fg` | core/variables.css | `#FAFAF9` | role syntax.punctuation | #26201d light, #faf8f6 dark |
| `--sp-syntax-fg` | core/page-tokens.css | `light-dark(oklch(0.25 0.01 50), var(--sp-primitive-warm-50))` | role syntax.punctuation | #26201d light, #faf8f6 dark |
| `--sp-syntax-function` | core/variables.css | `#f79938` | role syntax.function | #6f3bb2 light, #c9acff dark |
| `--sp-syntax-function` | core/page-tokens.css | `light-dark(oklch(0.48 0.18 300), oklch(0.80 0.12 300))` | role syntax.function | #6f3bb2 light, #c9acff dark |
| `--sp-syntax-keyword` | core/variables.css | `#f79938` | role syntax.keyword | #cc243d light, #f66b71 dark |
| `--sp-syntax-keyword` | core/page-tokens.css | `light-dark(oklch(0.55 0.20 20), var(--sp-primitive-red-400))` | role syntax.keyword | #cc243d light, #f66b71 dark |
| `--sp-syntax-number` | core/variables.css | `#FDBA74` | role syntax.number | #2559b0 light, #53a3f2 dark |
| `--sp-syntax-number` | core/page-tokens.css | `light-dark(oklch(0.48 0.15 260), var(--sp-primitive-blue-400))` | role syntax.number | #2559b0 light, #53a3f2 dark |
| `--sp-syntax-operator` | core/variables.css | `#f79938` | role syntax.operator | #2559b0 light, #53a3f2 dark |
| `--sp-syntax-operator` | core/page-tokens.css | `light-dark(oklch(0.48 0.15 260), var(--sp-primitive-blue-400))` | role syntax.operator | #2559b0 light, #53a3f2 dark |
| `--sp-syntax-string` | core/variables.css | `#22c55e` | role syntax.string | #18386e light, #8cbaf7 dark |
| `--sp-syntax-string` | core/page-tokens.css | `light-dark(oklch(0.35 0.10 260), oklch(0.78 0.10 255))` | role syntax.string | #18386e light, #8cbaf7 dark |
| `--sp-syntax-variable` | core/variables.css | `#e06c75` | role syntax.variable | #c16300 light, #f6ab6b dark |
| `--sp-syntax-variable` | core/page-tokens.css | `light-dark(oklch(0.60 0.16 55), oklch(0.80 0.12 60))` | role syntax.variable | #c16300 light, #f6ab6b dark |
| `--sp-text-2xl` | admin/01-tokens-scale.css | `1.5rem` | size heading | 28px |
| `--sp-text-3xl` | admin/01-tokens-scale.css | `1.875rem` | size display | 40px |
| `--sp-text-base` | admin/01-tokens-scale.css | `0.875rem` | size body | 15px |
| `--sp-text-disabled` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-300)` | role text.disabled | #a39d98 light, #4f4945 dark |
| `--sp-text-lg` | admin/01-tokens-scale.css | `1.0625rem` | size body_large | 18px |
| `--sp-text-on-accent` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-50)` | role text.on_accent | #ffffff |
| `--sp-text-primary` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-700)` | role text.primary | #1a1512 light, #faf8f6 dark |
| `--sp-text-secondary` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-500)` | role text.secondary | #4f4945 light, #d6d0cb dark |
| `--sp-text-sm` | admin/01-tokens-scale.css | `0.8125rem` | size small | 14px |
| `--sp-text-tertiary` | admin/01-tokens-semantic.css | `oklch(0.520 0 0)` | role text.muted | #706b66 light, #a39d98 dark |
| `--sp-warm-100` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-100)` | ramp warm.100 | #f4f1ee |
| `--sp-warm-200` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-200)` | ramp warm.200 | #e8e4df |
| `--sp-warm-300` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-300)` | ramp warm.300 | #d6d0cb |
| `--sp-warm-400` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-400)` | ramp warm.400 | #a39d98 |
| `--sp-warm-50` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-50)` | ramp warm.50 | #faf8f6 |
| `--sp-warm-500` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-500)` | ramp warm.500 | #706b66 |
| `--sp-warm-600` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-600)` | ramp warm.600 | #4f4945 |
| `--sp-warm-700` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-700)` | ramp warm.700 | #3c3733 |
| `--sp-warm-800` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-800)` | ramp warm.800 | #231e1b |
| `--sp-warm-900` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-900)` | ramp warm.900 | #1a1512 |
| `--sp-warm-950` | admin/01-tokens-semantic.css | `var(--sp-primitive-warm-950)` | ramp warm.950 | #0b0605 |
| `--sp-warning` | admin/01-tokens-semantic.css | `var(--sp-primitive-amber-500)` | role status.warning.solid | #f7be2b light, #eba002 dark |
| `--sp-warning-dim` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-warning) 14%, transparent)` | role status.warning.bg | #f7be2b / 0.14 light, #eba002 / 0.14 dark |
| `--sp-warning-strong` | admin/01-tokens-semantic.css | `oklch(0.500 0.100 82)` | role status.warning.fg | #7f5d09 light, #eba002 dark |
