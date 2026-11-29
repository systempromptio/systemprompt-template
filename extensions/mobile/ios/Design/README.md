# Design

The theme and the components every screen is drawn from. The colours are
themegen's: `Colours.xcassets` (light and dark appearances) and
`ThemeDigest.swift` in `extensions/ui/generated/ios`, which
`Mobile.xcodeproj` lists by reference as the Generated group of the app
target, so nothing is copied. `AppTheme.swift` reads those colour sets. iOS
has no theme of its own. The Android project's `design/` directory is its
counterpart: the same names, the same split.

Design code never imports a feature. This file is excluded from the app target
in `Mobile.xcodeproj`.
