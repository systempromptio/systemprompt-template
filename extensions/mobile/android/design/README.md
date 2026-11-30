# design

The theme and the components every screen is drawn from, as the `:design`
module. The iOS project's `Design/` group is its counterpart: the same names,
the same split. Every feature module and the app depend on it; it depends on
Compose alone, never on a feature or on the bindings. The Inter font files
live in its `src/main/res/font`.

## Tokens

| File | What it holds |
|---|---|
| `ColourTokens.kt` | Every Material 3 colour role, the brand mark's pair and the run statuses (running, waiting, succeeded, failed, denied), as ARGB, read from the colour resources themegen generates in `extensions/ui/generated/android` (light in `values/`, dark in `values-night/`), which `build.gradle.kts` adds as a resource directory. |
| `TypeTokens.kt` | The type scale, display to label, as data (`TypeStep`), set in Inter, the web product's typeface, bundled under `design/src/main/res/font` (SIL OFL 1.1). |
| `LayoutTokens.kt` | `Spacing` (the web's `--sp-space-*`), `Sizes`, `ShapeTokens` (the brand's asymmetric corners: the top-end corner is cut tighter, after `--sp-corners-*`) and `Elevation`. |
| `ContrastPair.kt` | Every foreground and background pair a component draws; `src/test/.../design/ColourTokensTest.kt` checks each meets WCAG AA in both themes, over the generated files, and that their digest is the one in the generated CSS. |

The colour values are never typed here: change the theme
(`extensions/ui/themes/`) or themegen's mapping table and run
`just ui-themegen`.

`AppTheme { }` puts the colours, the typography and the shapes into
`MaterialTheme` and the rest into `LocalAppTokens`, read as
`AppTheme.spacing`, `AppTheme.sizes`, `AppTheme.shapes` and
`AppTheme.tokens`. It also sets the system bar icons for the theme; the
window itself is edge to edge (`enableEdgeToEdge`), and the launch and splash
theme in `app/src/main/res` uses the same generated `theme_background` and
`theme_brand` resources.

## Components

`AppButton` (primary, secondary, text; loading), `AppIconButton`,
`AppTextField` (label, helper, error), `AppCard`, `SectionHeader`,
`ListRow` and `IconTile`, `StatusChip`, `Banner` (offline, sync error),
`AppTopBar`, `AppBottomBar`, `EmptyState`, `LoadingSkeleton`,
`ErrorState` (with retry), `ToggleChip` (a filter value, on or off), `FilterPill` (the same at the height of one text line, for a row of list filters),
`SegmentedTabs` (one of a few views), `ServedText` (text as an instance served it), `Notice` (information, or a critical warning such
as a changed key), `Fingerprint` (a key fingerprint in a fixed-width face),
`AgentAvatar`, `BrandMark`, `ApprovalSheet` and
`ApprovalSheetContent`, `LabelledValue` (a fact as its label and value),
`PullToRefresh`, `MessageBubble` (one chat message on the side of who wrote
it, with a label above and a footer below; mine on `primaryContainer`,
theirs on `surfaceContainerHigh`), and the line icons in `AppIcons` (the
composer's `Send`, `Microphone`, `Camera`, `Photo` and `Attach`, and
`Tool` for tool activity among them). `AppTextField` wraps up to
`FieldOptions.maxLines` lines (a message composer) and can leave its label
unshown (`labelVisible = false`), when it still announces it. `DesignCatalogue`
draws every one in every state for a theme.

## Rules for feature code

1. No raw colours. A colour comes from `MaterialTheme.colorScheme` or
   `AppTheme.tokens`. A new role is added to themegen's Android table, then
   to `ColourTokens`, and its pair to `contrastPairs()`.
2. No raw dp. Gaps and padding come from `AppTheme.spacing`, fixed sizes
   from `AppTheme.sizes`, corners from `AppTheme.shapes`.
3. No Material defaults for the components listed above: use `AppButton`,
   not `Button`; `AppTextField`, not `OutlinedTextField`; and so on.
4. Text uses a `MaterialTheme.typography` style; no ad hoc sizes.
5. Anything tappable is at least `AppTheme.spacing.touchTarget` (48dp), every
   icon that acts has a content description, and no text is given a fixed
   height, so a font scale of 2.0 wraps instead of clipping.
6. Loading is a `LoadingSkeleton`, never a bare spinner; a failure offers a
   retry.
