//! The Drive browser's thumbnails asked for as its cards stand: the first
//! screenful of the listing first, two asks at a time, a card answered with
//! none asked again later, and the rest of the listing only once those are
//! answered. The asks run in [`super::thumb_run`]; what they answer lands
//! in the window's thumbnails, which the cards draw from.

use std::time::Instant;

use systemprompt_drive::client::DriveThumbnail;
use systemprompt_identifiers::DocumentId;

use super::super::super::destinations::drive::is_open;
use super::super::super::{Effect, LiveApp};
use super::run::DriveUiEffect;
use super::slots::thumb_key;
use crate::platform::thumbs::{Card, ThumbKey};

// Why: the cards drawn on screen at once. The browser's grid reports no
// scroll to the host, so the first rows of the listing stand for what shows
// and the rest ask when these have their answers.
pub(super) const ON_SCREEN: usize = 12;

fn cards(app: &LiveApp) -> Vec<(Card, DocumentId)> {
    app.drive
        .section
        .shown()
        .iter()
        .filter(|entry| !entry.is_folder())
        .filter_map(|entry| {
            app.drive
                .actions
                .items
                .iter()
                .find(|item| item.id.as_str() == entry.id.0)
        })
        .enumerate()
        .map(|(at, item)| {
            let card = Card {
                key: thumb_key(item),
                shown: at < ON_SCREEN,
            };
            (card, item.id.clone())
        })
        .collect()
}

// Why: run after every change with the rest of the Drive's follow: asks for
// what the listing's cards still lack while the browser shows, and arms one
// wake for the next retry or timeout.
pub(super) fn want(app: &mut LiveApp) {
    if app.drive.open.is_some() || !is_open(app) {
        return;
    }
    let held = cards(app);
    let row: Vec<Card> = held.iter().map(|(card, _)| card.clone()).collect();
    let now = Instant::now();
    let asked = app.drive.ui.thumbs.next_asks(now, &row);
    for key in asked {
        let Some((_, document)) = held.iter().find(|(card, _)| card.key == key) else {
            continue;
        };
        app.push(Effect::DriveUi(DriveUiEffect::Thumb {
            key,
            document: document.clone(),
        }));
    }
    if let Some(after) = app.drive.ui.thumbs.arm(now) {
        app.push(Effect::DriveUi(DriveUiEffect::ThumbWait { after }));
    }
}

pub(super) fn heard(app: &mut LiveApp, key: ThumbKey, answer: Option<&DriveThumbnail>) {
    app.drive.ui.thumbs.heard(key, answer, Instant::now());
    want(app);
}

pub(super) fn due(app: &mut LiveApp) {
    app.drive.ui.thumbs.woke();
    want(app);
}

// Why: the thumbnails answered since the last change land in the cards that
// still want them.
pub(super) fn answered(app: &mut LiveApp) {
    let ui = &mut app.drive.ui;
    for (id, _, thumb) in &app.drive.actions.thumbnails {
        let Some(item) = app.drive.actions.items.iter().find(|i| &i.id == id) else {
            continue;
        };
        let key = thumb_key(item);
        if ui.thumbs.wanted(&key) {
            // Why: discard-ok: the decoded image is kept and read back by key.
            drop(ui.thumbs.answered(key, thumb));
        }
    }
}
