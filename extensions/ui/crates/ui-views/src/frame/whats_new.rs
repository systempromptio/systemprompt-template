//! What's New: on the first launch after an update, the kit's dialog with
//! the release notes kept when the update was installed, rendered as the
//! transcript renders Markdown. Done closes it; Don't show these again also
//! turns the release-notes setting off. The host decides when it shows.

use crate::frame::update_strings::UpdateWords;
use systemprompt_ui_components::dialog::{ActionKind, Dialog, DialogAction};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::markdown::Markdown;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;

use super::update_strings as words;

/// The release the dialog presents: its version and its notes as Markdown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatsNew {
    pub version: String,
    pub notes: String,
}

/// How the dialog's answers reach the host: Done, Don't show these again,
/// and a link in the notes the system could not open.
#[derive(Debug)]
pub struct WhatsNewHost<S> {
    pub done: fn(&mut S),
    pub mute: fn(&mut S),
    pub link_failed: fn(&mut S, &str),
}

impl<S> Clone for WhatsNewHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for WhatsNewHost<S> {}

// Why: drawn while the host holds a release to present.
pub fn whats_new_dialog<S: 'static>(
    t: &Tokens,
    shown: Option<&WhatsNew>,
    host: WhatsNewHost<S>,
    layer: &mut Vec<El>,
) {
    whats_new_dialog_in(t, shown, host, layer, Locale::En);
}

// Why: as [`whats_new_dialog`], in the person's language.
pub fn whats_new_dialog_in<S: 'static>(
    t: &Tokens,
    shown: Option<&WhatsNew>,
    host: WhatsNewHost<S>,
    layer: &mut Vec<El>,
    locale: Locale,
) {
    let Some(release) = shown else {
        return;
    };
    let title = words::whats_new(locale, &release.version);
    let notes = Markdown::new("whats-new-notes", release.notes.clone())
        .label(title.clone())
        .selectable(true)
        .view(t, host.link_failed);
    let done = host.done;
    let mute = host.mute;
    Dialog::new("whats-new", title)
        .open(true)
        .child(notes)
        .on_close(done)
        .action(
            DialogAction::new("whats-new-mute", UpdateWords::WhatsNewMute.text(locale))
                .on_press(mute),
        )
        .action(
            DialogAction::new("whats-new-done", UpdateWords::WhatsNewDone.text(locale))
                .kind(ActionKind::Primary)
                .on_press(done),
        )
        .build(t, layer);
}
