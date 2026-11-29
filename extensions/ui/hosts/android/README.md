# Android host

The Rust side of the Android host: a `cdylib` that Rune's Kotlin activity
(`dev.rune.RuneActivity`) loads by name (`systemprompt_ui_android`). It shows
one spike view, a text field, a button and a line echoing what was typed, in
the installed theme. The Gradle project that packages it is
`extensions/ui/spikes/android`; the result is in `docs/ui/android-spike.md`.
