# Theme sources

One declaration per brand, `<brand>/theme.json`, read by the theme
types (`ThemeDecl`, crate `systemprompt-theme-decl`). Colours are OKLCH; every
role is set in both the light and the dark scheme. `themegen` (wave 2)
turns these files into the web, Android and iOS token files.

| Theme | Source it was transcribed from |
|---|---|
| `systemprompt` | The public site's tokens: `storage/files/css/core/{tokens-primitives,tokens,page-tokens,fonts}.css` in the site repository |
| `graphite` | `extensions/harness/theme/src/palettes/graphite.rs` (since deleted: this file is now graphite's only source), `extensions/harness/theme/src/scale.rs` and `extensions/harness/shared/src/motion.rs` |

`tools/themegen/tests/themes.rs` loads every `*/theme.json` here, resolves
it and runs the contrast pair table in both schemes (gate G3); a pair the
theme waives passes and is printed with its measured ratio. Its `alias`
module checks the css alias table against the stylesheets (see below).

## Colour themes

`colour/<id>.json` are colour themes, not brands: a light and a dark scheme
of colour roles that ui-theme lays over the installed brand at run time
(`set_colour_theme`), keeping the brand's fonts, mark, radii and spacing.
They hold no `theme.json`, so themegen and its tests, which read only
`<dir>/theme.json`, never generate web, Android or iOS output from them.
`colour/_seeds/<id>.json` are the seed palettes, taken from the community
schemes in opencode's `packages/ui/src/theme/themes`;
`scripts/ui/theme-import.py` derives every role from a seed, moves each
foreground until the contrast table clears, and writes the theme and
ui-theme's `src/colour_set.rs`. `--check` measures the emitted files.

## Fonts

`systemprompt/fonts/{OpenSans,Inter}` are copies of the site's files. Both
families are published under the SIL Open Font License 1.1; each directory
holds the family's licence as `OFL`, copied unchanged from the family's
`OFL.txt` as the `@betteroffice/fonts` 0.4.0 package ships it
(`LICENSES/OFL-OpenSans.txt`, `LICENSES/OFL-Inter.txt`). The files carry no
extension because the repository hygiene gate refuses a tracked `.txt`
under `extensions/`.

## How the systemprompt roles were chosen

Every role whose value the site defines is the site's value, checked byte for
byte against the site CSS in both schemes (`light-dark()` first and second
argument, `[data-theme="dark"]` overrides). Roles the site has no token for
were filled as follows:

| Role | Value | Why |
|---|---|---|
| `surface.sunken` | site `--sp-color-surface-alt` | the site's recessed ground |
| `surface.hover` | site `--sp-sidebar-hover-bg` | the site's only hover ground |
| `surface.selected` | site `--sp-sidebar-active-bg`, both schemes | the site's only selected ground |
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

Non-colour groups: the seven fixed type sizes are the site's `clamp()`
ranges (a toolkit reads the upper bound); space is the site's 4 px based
scale; radius is uniform per step; elevation is the site's `:root` shadows
in light and its `[data-theme="dark"]` shadows in `elevation_dark` (the site
has no dark `xs`, so dark `xs` repeats light). Metrics (controls 32 / 40 /
48 px, rows 32 / 40 px from the admin density tokens, 44 px minimum hit
target) and glyphs (14 / 16 / 20 px, stroke 2) have no site token and are
assumed.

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

## The accent split (ruling F-D12)

The accent is split by use. `accent.base` is the brand orange (orange 600
light, orange 500 dark) and decorates: borders, focus rings, icons and
highlights. `accent.fill` is orange 700 in both schemes, the surface that
carries `text.on_accent` (4.75:1). `text.accent` is orange 800 light and
orange 300 dark, for accent-coloured text. `control.checked` is the fill in
light; in dark it stays the brand and `control.on_checked` is
`surface.app`, because orange 700 measures 2.96:1 as a border on the dark
raised surface. The pairs still waived on `accent.base`, `accent.hover` and
`accent.active` are the public site's primary button, which keeps the site's
values.

The type sizes and `leading.normal` are the console's fixed data-tier scale
(14 px body, 1.45 leading), not the site's fluid scale; the site keeps its own
token file, and `tests/alias` lists those names as parity exceptions.

## Contrast waivers

The accent, `text.on_accent`, the dark `surface.selected` and
`syntax.variable` are the site's own values (ruling F-O5 pending). The site's
colours fall short of core's contrast table in the pairs below; each is a
waiver in `theme.json` with the measured ratio rounded down to two decimals
as its floor, the reason "the site ships this pair; ruling F-O5 pending" and
the date 2026-11-29. A waiver whose pair later passes, or measures under its
floor, fails validation, so the list only shrinks.

| Scheme | Foreground | Background | Floor |
|---|---|---|---|
| light | `text.on_accent` | `accent.base` | 3.17 |
| light | `text.on_accent` | `accent.hover` | 2.62 |
| light | `border.focus` | `surface.sunken` | 2.91 |
| light | `icon.accent` | `surface.sunken` | 2.91 |
| light | `syntax.variable` | `surface.sunken` | 3.81 |
| light | `syntax.variable` | `surface.raised` | 4.15 |
| light | `syntax.variable` | `diff.added_bg` | 3.8 |
| light | `syntax.variable` | `diff.removed_bg` | 3.62 |
| light | `syntax.property` | `surface.sunken` | 3.81 |
| light | `syntax.property` | `surface.raised` | 4.15 |
| light | `syntax.property` | `diff.added_bg` | 3.8 |
| light | `syntax.property` | `diff.removed_bg` | 3.62 |
| dark | `text.muted` | `surface.selected` | 4.41 |
| dark | `status.danger.fg` | `surface.selected` | 4.09 |
| dark | `status.info.fg` | `surface.selected` | 4.44 |
| dark | `text.on_accent` | `accent.base` | 2.62 |
| dark | `text.on_accent` | `accent.hover` | 2.33 |
| dark | `text.on_accent` | `accent.active` | 3.17 |

`syntax.property` refers to `syntax.variable`, so it is waived on the same
grounds. The site sets `--sp-syntax-variable` for code, so the earlier
lightness fix to it is gone.

Graphite: the dark `accent.base` (`#2563eb`, `oklch(0.5461 0.2152 262.8809)`)
measures 2.94 on `surface.raised` against the 3:1 large-text pair for the
accent fill; it is `oklch(0.5511 0.2152 262.8809)` (`#2665ed`), which keeps
`text.on_accent` on it above 4.5. Graphite has no site to match, so it keeps
the fix and needs no waiver.

## The css alias table

The table names 545 `--sp-*` properties: every name the template's token
files define (`storage/files/css/core/{tokens,variables,page-tokens}.css` and
`storage/files/css/admin/01-tokens-*.css`, 535 names) and every name the
site's token files define (`storage/files/css/core/{tokens-primitives,tokens,page-tokens,fonts}.css`
in the site repository, copied unchanged into `tools/themegen/tests/site/`),
except the layout constants below. `tests/themes.rs` (module `alias`) proves
both mechanically:

- `table_covers_every_template_token` reads those stylesheets and fails on a
  name the table lacks, so a token added to the CSS later fails the test, and
  on a layout constant in the table.
- `site_tokens_keep_the_site_values` computes each site token in each scheme
  as the browser does (`var()` substituted, `light-dark()` picked,
  `[data-theme="dark"]` overriding `:root`) and requires the generated
  text to equal it after normalising whitespace, quotes and number formatting
  (rem as px at 16 px, at most four decimals), or to give the same sRGB bytes
  and alpha. Its exception list holds the names that cannot match:

| Name | Why |
|---|---|
| `--sp-card-bg-gradient` | the site interpolates in oklch (`linear-gradient(in oklch ...)`); a declared gradient has no interpolation space |
| `--sp-color-final-cta-gradient` | the same, in the dark scheme |

How each group is declared:

| Group | Declared as |
|---|---|
| Colours no role carries (page, chart, rank, badge, sidebar, platform, terminal, client) | `extras`, per scheme (287 keys, including one per scheme-dependent shadow layer) |
| Gradients | `gradients`, per scheme; `--sp-bg-main-accent-tl` and `-br` (the template's `none`) are a two-stop transparent gradient, and the gradient names whose value is a plain colour alias that colour |
| Channel triplets (`-rgb`, `-hsl`, `--sp-brand-hue`) | `channels` of the colour of the same name where its bytes equal the triplet, otherwise of an extra holding the triplet's own colour |
| Corners | `corners` (the site's notched sets in px, `xl` from the template's rule over the theme's radius) and `radius_extra` (`xxl`, `card-radius-main`, `card-radius-notch`) |
| Shadows | `elevation` and `elevation_dark` for the five levels, `shadows` for the eighteen named stacks |
| Space and type | `space_extra`, `type.extra_sizes` (fluid where the site writes `clamp()`), `type.tracking` |
| Motion | `motion.durations`, `motion.easings`, `motion.transitions` beside the springs |

A name the site defines carries the site's value. A name only the template
defines carries the template's expression evaluated over the theme: a
reference to a token the table maps follows that mapping (so the admin's
`--sp-accent` mixes and `oklch(from ...)` tones use the site's orange), and a
hex, `rgb()` or `hsl()` literal is written in OKLCH at four decimals,
checked to give back the same bytes. The template has no dark rules, so a
template-only literal is the same in both schemes.

### Layout constants (hand-written, not theme data)

These do not vary by brand or scheme and stay in the template's hand-written
layout CSS; the tests leave them out by the same rule (`--sp-z-*`,
`--sp-bp-*`, `--sp-density-*` and eight fixed names):

`--sp-bp-lg`, `--sp-bp-md`, `--sp-bp-sm`, `--sp-bp-xl`, `--sp-card-border-width`, `--sp-container-max`, `--sp-density-cell-line`, `--sp-density-cell-x`, `--sp-density-cell-y`, `--sp-density-gap`, `--sp-density-row`, `--sp-density-section`, `--sp-density-tile`, `--sp-density-tile-h`, `--sp-gutter`, `--sp-header-height`, `--sp-scrollbar-width`, `--sp-sidebar-left-width`, `--sp-sidebar-right-width`, `--sp-table-cell-max`, `--sp-z-base`, `--sp-z-behind`, `--sp-z-content`, `--sp-z-dropdown`, `--sp-z-dropdown-menu`, `--sp-z-header`, `--sp-z-lightbox`, `--sp-z-mobile-menu`, `--sp-z-modal`, `--sp-z-modal-backdrop`, `--sp-z-navigation`, `--sp-z-panel`, `--sp-z-panel-overlay`, `--sp-z-sidebar`, `--sp-z-sidebar-drawer`, `--sp-z-sidebar-nav`, `--sp-z-sidebar-toggle`, `--sp-z-sticky`, `--sp-z-sticky-header`, `--sp-z-toast`, `--sp-z-tooltip`, `--sp-z-zero`

## Intended changes

Where a template name's value differs from the theme's, the theme wins (it is
the site's value, or the role the name now stands for). The rows below are
the names the table mapped before the extended format; the names it added
since follow the rule above. Values are resolved sRGB bytes from
`css_table`; an alpha follows a slash.

| Name | Template file | Template value | Theme target | Theme value |
|---|---|---|---|---|
| `--sp-accent` | admin/01-tokens-semantic.css | `var(--sp-primitive-accent-red)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-accent-dim` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 10%, transparent)` | role interaction.selected | #e86d00 / 0.1 light, #f58028 / 0.1 dark |
| `--sp-accent-fill` | admin/01-tokens-semantic.css | `oklch(0.535 0.200 29)` | role accent.fill | #bf5200 light and dark |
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
| `--sp-duration-fast` | core/tokens.css | `150ms` | spring hover | `100ms` |
| `--sp-duration-fast` | admin/01-tokens-scale.css | `100ms` | spring hover | `100ms` |
| `--sp-duration-instant` | admin/01-tokens-scale.css | `50ms` | spring press | `50ms` |
| `--sp-duration-moderate` | admin/01-tokens-scale.css | `300ms` | spring disclosure | `300ms` |
| `--sp-duration-normal` | core/tokens.css | `250ms` | spring control | `200ms` |
| `--sp-duration-normal` | admin/01-tokens-scale.css | `200ms` | spring control | `200ms` |
| `--sp-duration-slow` | admin/01-tokens-scale.css | `400ms` | spring reflow | `400ms` |
| `--sp-duration-slower` | admin/01-tokens-scale.css | `600ms` | spring morph | `600ms` |
| `--sp-focus-ring` | admin/01-tokens-semantic.css | `color-mix(in oklch, var(--sp-accent) 55%, transparent)` | role border.focus | #e86d00 light, #f58028 dark |
| `--sp-font-body` | core/tokens.css | `'OpenSans', -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif` | font ui | `OpenSans, "OpenSans Fallback", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif` |
| `--sp-font-body` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font ui | `OpenSans, "OpenSans Fallback", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif` |
| `--sp-font-brand` | core/tokens.css | `inherit` | font display | `Inter, "Inter Fallback", system-ui, sans-serif` |
| `--sp-font-brand` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font display | `Inter, "Inter Fallback", system-ui, sans-serif` |
| `--sp-font-family` | admin/01-tokens-semantic.css | `"Inter", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif` | font ui | `OpenSans, "OpenSans Fallback", system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif` |
| `--sp-font-heading` | core/tokens.css | `'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', 'Helvetica Neue', Arial, sans-serif` | font display | `Inter, "Inter Fallback", system-ui, sans-serif` |
| `--sp-font-heading` | admin/01-tokens-semantic.css | `var(--sp-font-family)` | font display | `Inter, "Inter Fallback", system-ui, sans-serif` |
| `--sp-font-mono` | admin/01-tokens-semantic.css | `"Roboto Mono", "SF Mono", "Cascadia Code", "Fira Code", monospace` | font mono | `ui-monospace, "Cascadia Code", "Fira Code", monospace` |
| `--sp-info` | admin/01-tokens-semantic.css | `var(--sp-primitive-blue-500)` | role status.info.solid | #3f82f0 light, #53a3f2 dark |
| `--sp-info-strong` | admin/01-tokens-semantic.css | `oklch(0.500 0.140 259)` | role status.info.fg | #2d61b1 light, #53a3f2 dark |
| `--sp-interactive` | admin/01-tokens-semantic.css | `var(--sp-primitive-accent-red)` | role accent.base | #e86d00 light, #f58028 dark |
| `--sp-leading-normal` | admin/01-tokens-scale.css | `1.45` | leading normal | `1.5` |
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
| `--sp-radius-lg` | admin/01-tokens-scale.css | `0.875rem` | radius lg | `12px` |
| `--sp-radius-md` | admin/01-tokens-scale.css | `0.625rem` | radius md | `8px` |
| `--sp-radius-sm` | admin/01-tokens-scale.css | `0.375rem` | radius sm | `4px` |
| `--sp-radius-xl` | admin/01-tokens-scale.css | `1.125rem` | radius xl | `16px` |
| `--sp-scrollbar-thumb` | admin/01-tokens-surface.css | `var(--sp-warm-300)` | role scrollbar.thumb | #d6d0cb light, #4f4945 dark |
| `--sp-scrollbar-thumb-hover` | admin/01-tokens-surface.css | `var(--sp-warm-400)` | role scrollbar.thumb_hover | #a39d98 light, #706b66 dark |
| `--sp-scrollbar-track` | admin/01-tokens-surface.css | `transparent` | role scrollbar.track | #000000 / 0 |
| `--sp-shadow-lg` | core/tokens.css | `0 10px 20px rgba(0, 0, 0, 0.1)` | shadow lg | `0 10px 25px oklch(0.2 0.01 50 / 0.06), 0 4px 10px oklch(0.2 0.01 50 / 0.04)` light, `0 10px 25px oklch(0 0 0 / 0.4), 0 4px 10px oklch(0 0 0 / 0.25)` dark |
| `--sp-shadow-lg` | admin/01-tokens-shadow.css | `0 10px 25px var(--sp-shadow-a10), 0 4px 10px var(--sp-shadow-a07)` | shadow lg | `0 10px 25px oklch(0.2 0.01 50 / 0.06), 0 4px 10px oklch(0.2 0.01 50 / 0.04)` light, `0 10px 25px oklch(0 0 0 / 0.4), 0 4px 10px oklch(0 0 0 / 0.25)` dark |
| `--sp-shadow-md` | core/tokens.css | `0 4px 8px rgba(0, 0, 0, 0.08)` | shadow md | `0 4px 6px oklch(0.2 0.01 50 / 0.04), 0 2px 4px oklch(0.2 0.01 50 / 0.06)` light, `0 4px 6px oklch(0 0 0 / 0.3), 0 2px 4px oklch(0 0 0 / 0.2)` dark |
| `--sp-shadow-md` | admin/01-tokens-shadow.css | `0 4px 8px var(--sp-shadow-a07), 0 2px 4px var(--sp-shadow-a04)` | shadow md | `0 4px 6px oklch(0.2 0.01 50 / 0.04), 0 2px 4px oklch(0.2 0.01 50 / 0.06)` light, `0 4px 6px oklch(0 0 0 / 0.3), 0 2px 4px oklch(0 0 0 / 0.2)` dark |
| `--sp-shadow-sm` | core/tokens.css | `0 2px 4px rgba(0, 0, 0, 0.06)` | shadow sm | `0 1px 3px oklch(0.2 0.01 50 / 0.04), 0 1px 2px oklch(0.2 0.01 50 / 0.06)` light, `0 1px 3px oklch(0 0 0 / 0.3), 0 1px 2px oklch(0 0 0 / 0.2)` dark |
| `--sp-shadow-sm` | admin/01-tokens-shadow.css | `0 1px 3px var(--sp-shadow-a07), 0 1px 2px var(--sp-shadow-a04)` | shadow sm | `0 1px 3px oklch(0.2 0.01 50 / 0.04), 0 1px 2px oklch(0.2 0.01 50 / 0.06)` light, `0 1px 3px oklch(0 0 0 / 0.3), 0 1px 2px oklch(0 0 0 / 0.2)` dark |
| `--sp-shadow-xl` | admin/01-tokens-shadow.css | `0 20px 40px var(--sp-shadow-a10), 0 8px 16px var(--sp-shadow-a07)` | shadow xl | `0 20px 40px oklch(0.2 0.01 50 / 0.08), 0 8px 16px oklch(0.2 0.01 50 / 0.04)` light, `0 20px 40px oklch(0 0 0 / 0.5), 0 8px 16px oklch(0 0 0 / 0.3)` dark |
| `--sp-shadow-xs` | admin/01-tokens-shadow.css | `0 1px 2px var(--sp-shadow-a04)` | shadow xs | `0 1px 2px oklch(0.3 0.02 50 / 0.06)` |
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
| `--sp-text-2xl` | admin/01-tokens-scale.css | `1.5rem` | size heading | `clamp(1.4rem, 1.2rem + 1vw, 1.75rem)` |
| `--sp-text-3xl` | admin/01-tokens-scale.css | `1.875rem` | size display | `clamp(1.75rem, 1.4rem + 1.75vw, 2.5rem)` |
| `--sp-text-base` | admin/01-tokens-scale.css | `0.875rem` | size body | `clamp(0.875rem, 0.82rem + 0.28vw, 0.9375rem)` |
| `--sp-text-disabled` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-300)` | role text.disabled | #a39d98 light, #4f4945 dark |
| `--sp-text-lg` | admin/01-tokens-scale.css | `1.0625rem` | size body_large | `clamp(1rem, 0.93rem + 0.35vw, 1.125rem)` |
| `--sp-text-on-accent` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-50)` | role text.on_accent | #ffffff |
| `--sp-text-primary` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-700)` | role text.primary | #1a1512 light, #faf8f6 dark |
| `--sp-text-secondary` | admin/01-tokens-semantic.css | `var(--sp-primitive-brand-500)` | role text.secondary | #4f4945 light, #d6d0cb dark |
| `--sp-text-sm` | admin/01-tokens-scale.css | `0.8125rem` | size small | `clamp(0.8rem, 0.75rem + 0.25vw, 0.875rem)` |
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
