// One test binary for settings: its host, its sections and states at every
// size and brand, the editor's validation, saves and rollbacks, the
// shortcut sheet and the keyboard path.

mod settings_host;
mod settings_locale;
mod settings_panes;
mod settings_prefs;
mod settings_sections;
mod settings_states;
mod settings_updates;
#[expect(
    dead_code,
    reason = "shared with the other view test binaries, which use the rest"
)]
mod views_support;
