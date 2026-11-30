# iOS host

The Rust side of the iOS host: a `staticlib` (plus `rlib` for its tests and
for other crates' iOS entries) that the Swift shell links. It mounts any Rune
app state and view on a `CAMetalLayer` through Rune's
`embed::LayerHost` (`host::mount`) and answers the shell through a C ABI
(`abi`, `abi_text`, `abi_out`; header `extensions/ui/spikes/ios/RuneSpike/RuneHost.h`):
frames, touch, keyboard text and marked text, focus and the focused field,
the accessibility list and its actions, system settings in, haptics and URL
requests out. `sp_ui_spike_create` mounts the gate spike's view
(`spike.rs`); another app adds its own create entry over `abi::create`.

The text, focus and accessibility logic works on a plain `Runtime` and is
tested headless on every target (`src/tests.rs`). The Xcode project that
packages it is `extensions/ui/spikes/ios`, built by
`scripts/ui/ios-spike.sh`; the result is in `docs/ui/ios-spike.md`.
