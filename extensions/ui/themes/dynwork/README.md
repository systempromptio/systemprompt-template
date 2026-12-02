# DynWork

DynWork's look (Dynapps) as one more brand declaration. The default brand is
unchanged; this theme is chosen like graphite.

| Group | Source in the DynWork checkout (`dynwork/packages/ui`) |
|---|---|
| Colour roles, extras, shadows, gradient | `tokens/tokens.json` (light and dark, the neutral black dark) |
| Type, radius, space, metrics | `tokens/tokens.json` and the kit overrides in `overrides/*.css` |
| Motion | `tokens/tokens.json` motion group and `motion/motion.css` |
| Fonts | `fonts/`: Readex Pro and JetBrains Mono, both variable TrueType |

## Role mapping

The `--dw-*` tokens map onto the roles as DynWork maps them onto OpenCode's
`--v2-*`: `surface.app` is `--dw-bg` (the window), `surface.panel` is
`--dw-surface` (each shell region is a card on it), `surface.raised` is
`--dw-card`, `surface.sunken` is `--dw-chip`, `surface.hover` is
`--dw-hover`, `surface.selected` is `--dw-surface` (the sidebar's active
pill) and `surface.overlay` is `--dw-backdrop`. Text primary, secondary and
disabled are `--dw-text`, `--dw-text-2` and `--dw-text-3`; muted is
`--dw-text-2`, as `--v2-text-text-muted` is. The accent is violet
`#951CF3`; `accent.active` has no DynWork token and is the violet mixed 15%
toward Midnight. `status.info` has no DynWork token and reads the violet.
DynWork has no syntax palette: the syntax roles read its text and status
colours.

Values the roles do not carry are extras: `dw-midnight`, `dw-inverse-bg` and
`dw-inverse-fg` (the user's bubble and the toasts, which invert in dark),
`dw-user-bubble`, `dw-toast`, the channel label colours, `dw-online`, and the
shadow colours the named `shadows` read. The brand gradient is
`brand-gradient`: 45 degrees, `#7B00DC` 0%, `#F13C42` 60%, `#FF911F` 100%.

## Weight

DynWork sets weight 400 everywhere and takes hierarchy from size and colour;
only the sidebar's active row and section labels use 500. `medium`,
`semibold` and `bold` are therefore all 500.

## Motion

Each DynWork duration is a critically damped spring of that length: press
0.14 s, hover 0.18 s, control 0.22 s (the switch), overlay 0.24 s (menus),
disclosure 0.26 s (expand), reflow 0.30 s (panels), morph 0.35 s (theme).
The overshooting curves (spring, pop, press, switch) are cubic Beziers that
declare their bounce. Every `--dw-anim-*` is a named transition of a
duration and an easing. `pulse` is the thinking mark's 2.4 s turn.

## Contrast waivers

DynWork's own values fall short of the contrast table in places (the light
status colours on their tints, the decorative `--dw-border`, the violet on the
dark card). Each is waived with the ratio measured and the reason; none of
them is altered, so the theme draws what DynWork draws.

## Fonts

`fonts/ReadexPro` and `fonts/JetBrainsMono` are copies of DynWork's
`fonts/ReadexPro.ttf` and `fonts/JetBrainsMono.ttf`. Both are published under
the SIL Open Font License 1.1; each directory holds the licence as `OFL`,
copied unchanged from DynWork's `OFL-ReadexPro.txt` and
`OFL-JetBrainsMono.txt`.
