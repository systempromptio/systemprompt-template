Output of `tools/themegen`; never edit by hand (`just ui-themegen`
regenerates, `scripts/check-themegen.sh` fails on any difference).

| Path | Contents |
|---|---|
| `web/` | Staging copy of the web token files, mirroring `storage/files/css/`; the web cut-over copies it there |
| `web/LAYOUT-NAMES.json` | Layout constants themegen never writes, with the file that defines each today |
| `android/` | The Android design module's theme resources (below); a resource directory of `:design` |
| `ios/` | `Colours.xcassets` with light and dark appearances, and `ThemeDigest.swift` |

## Android resources

`:design` reads `android/` as a whole `res` source directory, so every
file here is an ordinary Android resource and a new one needs no Gradle
change. Every name starts with `theme_`, which keeps it clear of the
module's own resources. Each XML file carries the theme id and digest in its
header; the font and licence files are copies and are checked byte for byte.

| Name | Meaning |
|---|---|
| `R.color.theme_<slot>` (`values/colors.xml`, `values-night/`) | The Material slots and app colours, light and dark, each commented with its theme role |
| `R.array.theme_waivers` | The theme's contrast waivers for the pairs the phone draws: `fg bg floor fgHex bgHex` |
| `R.string.theme_digest` | The theme digest (gate G9) |
| `R.color.theme_role_<group>_<key>` (`theme_neutrals.xml`, light and night) | Every surface (app, panel, raised, sunken, hover, active, selected, overlay), text (primary, secondary, muted, disabled) and border (subtle, strong, divider) role by its own name |
| `R.color.theme_neutral_<step>` | The warm neutral ramp, 50 to 950, the same in both schemes; only for a theme that declares a `warm` ramp (graphite does not) |
| `R.dimen.theme_type_<style>_size` | Font size in sp for caption, small, body, body_large, title, heading, display, mono |
| `R.dimen.theme_type_<style>_line_height` | Line height in sp (size times the style's leading) |
| `R.integer.theme_type_<style>_weight` | Font weight, 100 to 900 |
| `R.dimen.theme_type_<style>_tracking` | Letter spacing in em, a float dimen (`ResourcesCompat.getFloat`) |
| `R.string.theme_type_<style>_font` | The face the style is set in: `body`, `heading` or `mono` |
| `R.dimen.theme_type_extra_<name>_size` | The site's extra sizes (2xs, md, 4xl, kpi) in sp |
| `R.integer.theme_font_weight_<step>`, `R.dimen.theme_leading_<step>`, `R.dimen.theme_tracking_<name>` | The scales the styles pick from |
| `R.font.theme_font_body`, `theme_font_heading`, `theme_font_brand` | Font families of the bundled faces (body OpenSans, heading and brand Inter for systemprompt); absent where the theme bundles none |
| `R.font.theme_font_<family>_<weight>` | The bundled .ttf files, e.g. `theme_font_open_sans_semi_bold` |
| `R.raw.theme_font_<family>_ofl` | The SIL Open Font Licence of each bundled family, shipped with it |
| `raw/theme_keep.xml` | `tools:keep` for every licence above: no code reads them, so lint's UnusedResources would flag them |
| `R.string.theme_font_<face>_system` | The Android generic family for body, heading, brand and mono, used where no font is bundled; mono is always the system `monospace` |
| `R.dimen.theme_radius_<step>` | Uniform corner radius in dp: none, xs, sm, md, lg, xl, full and the site's extra radii (card_radius_main, card_radius_notch, xxl) |
| `R.dimen.theme_corners_<set>_{top_start,top_end,bottom_end,bottom_start}` | The notched corner sets (sm, md, lg, xl, inner_sm, inner_md, inner_lg) as four radii in dp, start and end following layout direction |
| `R.dimen.theme_space_<step>` | The space scale in dp (none to xxxl, and the site's numbered extras such as `theme_space_05`) |
| `R.dimen.theme_control_{sm,md,lg}`, `theme_row`, `theme_row_tall`, `theme_min_hit_target` | Control heights, row heights and the minimum hit target in dp |

In Compose: `FontFamily(Font(R.font.theme_font_open_sans_regular, FontWeight.W400), ...)`;
`integerResource(R.integer.theme_type_body_weight)`; an sp dimen read with
`dimensionResource` comes back already scaled by the font scale, so turn it
into a `TextUnit` with `with(LocalDensity.current) { dimensionResource(R.dimen.theme_type_body_size).toSp() }`;
and `RoundedCornerShape(topStart = dimensionResource(R.dimen.theme_corners_md_top_start), ...)`.

Elevation is not emitted. Compose draws a shadow from one elevation in dp
with the platform's ambient and spot light; it takes no offset, blur or
spread and cannot layer two shadows, so the theme's two-layer warm shadows
cannot be drawn faithfully. The app keeps tonal elevation (the surface roles
above) until a faithful drawing exists.
