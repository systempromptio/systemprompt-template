# Cutting a harness release

The desktop harness updates itself from the instance it is signed in to. The instance's gateway reads GitHub
releases tagged `harness-v<version>` (`gateway.harness_releases`) and serves them on
`GET /v1/harness/latest?platform=<slug>` and `GET /v1/harness/download/<slug>`; the app (core crate
`systemprompt-update`) verifies the download's size and SHA-256 and installs it.

## 1. Prepare

1. The harness version is the `[workspace.package] version` of `extensions/ui/Cargo.toml` (the binary's
   `CARGO_PKG_VERSION`, embedded in the Windows resources and the Info.plist) and of `extensions/harness/Cargo.toml`
   (sp-brand's `VERSION`). Both must equal the tag's version; the release job refuses otherwise.
2. Add a `## <version>` section to `extensions/harness/CHANGELOG.md`. `scripts/harness/release/notes.sh <version>`
   prints it; that text becomes the release body and the notes the app shows before it installs.

## 2. Tag

```bash
git tag harness-v0.70.0
git push origin harness-v0.70.0
```

The tag starts `.github/workflows/harness.yml`: the Windows, macOS and Linux jobs build and pack as on every
push, upload their packed file and `release-manifest.json`, and the `release` job (tags only, the one job with
`contents: write`) checks the versions, checks each file against its manifest's SHA-256 and runs
`gh release create harness-v<version>` in this repository.

## 3. What the release holds

| Platform slug   | Asset                                | Packed by                               |
|-----------------|--------------------------------------|-----------------------------------------|
| `windows`       | `sp-harness-windows-setup.exe`       | `packaging/harness/windows/package.ps1` |
| `macos`         | `sp-harness-macos.zip`               | `packaging/harness/macos/bundle.sh`     |
| `linux-x86_64`  | `sp-harness-linux-x86_64.tar.gz`     | `packaging/harness/linux/package.sh`    |

Plus `SHA256SUMS` (one line per asset, under the asset name; the gateway reads each digest from it) and
`release-manifest-<slug>.json` (`version`, `channel`, `platform`, `file`, `asset`, `sha256`, `size`).
The packers name their local files with the version (`sp-harness-0.70.0-windows-x64-setup.exe`); the release
publishes them under the fixed asset name, because the gateway maps each slug to one file name. A canary or dev
channel build carries its own scheme (`sp-harness-canary-...`); this job publishes the internal channel only.

What each asset is to the updater:

- **windows**: the per-user NSIS installer. The app starts it with `/S /UPDATE=1 /RELAUNCH=1` and quits; the
  installer waits up to 60 s for `harness.exe` to close, installs into the directory the uninstall entry records,
  refreshes the shortcut and `DisplayVersion`, starts the app and writes
  `%LOCALAPPDATA%\<vendor>\<product>\update-result.json` (`{"version": "...", "ok": true|false, "code": n}`;
  0 installed, 1 install failed, 2 the app was still running so nothing changed and the installer exits 2).
- **macos**: the `.app` zipped with `ditto`. The updater checks it with `codesign --verify` and `spctl
  --assess`; an ad-hoc signed bundle fails Gatekeeper's assessment, so macOS self-update works once the Developer
  ID and notarisation secrets exist.
- **linux-x86_64**: `sp-harness-<version>-linux-x86_64/{harness, <app id>.desktop, <app id>.png}`. The updater
  unpacks it and swaps in the file named `harness`.

## Signing

Builds are unsigned until the owner supplies signing identities. The workflow's signing steps are skipped while
their secrets are absent:

- Windows Authenticode: `WINDOWS_SIGN_CERT` (base64 PFX), `WINDOWS_SIGN_PASSWORD`.
- macOS Developer ID and notarisation: `MACOS_SIGN_CERT` (base64 .p12), `MACOS_SIGN_PASSWORD`,
  `MACOS_SIGN_IDENTITY`, `MACOS_NOTARY_APPLE_ID`, `MACOS_NOTARY_PASSWORD`, `MACOS_NOTARY_TEAM_ID`.

A signing step changes the file after it was packed, so it ends with `refresh-manifest.sh`, which recomputes the
manifest's digest and size.

## The instance's configuration

In the instance's gateway config (`services/` YAML, under `gateway:`):

```yaml
gateway:
  harness_releases:
    repo: systempromptio/systemprompt-template
    tag_prefix: harness-v
    assets:
      windows: sp-harness-windows-setup.exe
      macos: sp-harness-macos.zip
      linux-x86_64: sp-harness-linux-x86_64.tar.gz
```

`token_secret` names a secret holding a GitHub token, needed only when the repository is private; `min_version`,
`max_version`, `pinned_version` and `channels` are described with `HarnessReleasesSpec` in core
(`crates/shared/manifest/src/services/gateway/config/harness.rs`). This repository tags no `linux-aarch64`
build, so that slug is left out and the feed refuses it.

## Testing an update locally

Core's scripted instance serves a file as the harness release, with no GitHub release and no gateway config:

```bash
# here: pack a build (any of the three packers) and write its notes
scripts/harness/release/notes.sh 0.70.0 >/tmp/harness-notes.md
# in the core checkout
cargo run -p systemprompt-scripted-instance -- --port 8899 \
  --harness-release 0.70.1=/path/to/dist/sp-harness-0.70.0-windows-x64-setup.exe \
  --harness-release-notes /tmp/harness-notes.md
```

It prints one JSON line with `base_url` and a `pat`; `/v1/harness/latest` then answers version `0.70.1` with
the file's size and SHA-256. Point a harness at `base_url` (signed in with that token) whose own version is lower
than the served one, and use its update command: on Windows the installer runs in update mode, the app restarts and
reports the new version from `update-result.json`. To try the installer alone:

```powershell
& .\dist\sp-harness-0.70.0-windows-x64-setup.exe /S /UPDATE=1 /RELAUNCH=1
Get-Content "$env:LOCALAPPDATA\systemprompt\systemprompt Harness\update-result.json"
```

Run it while the app is open and keep it open past 60 s to see the locked path: exit code 2 and `"ok": false`.
`crates/tests/scripted-instance-tests/src/release_tests.rs` in core drives the same feed from the update crate.
