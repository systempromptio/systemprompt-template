Output of `tools/themegen`; never edit by hand (`just ui-themegen`
regenerates, `scripts/check-themegen.sh` fails on any difference).

| Path | Contents |
|---|---|
| `web/` | Staging copy of the web token files, mirroring `storage/files/css/`; the web cut-over copies it there |
| `web/LAYOUT-NAMES.json` | Layout constants themegen never writes, with the file that defines each today |
| `android/` | Every colour the Android design module draws (`values/`, `values-night/`), the theme's contrast waivers resolved to colours, and the theme digest string; a resource directory of `:design` |
| `ios/` | `Colours.xcassets` with light and dark appearances, and `ThemeDigest.swift` |
