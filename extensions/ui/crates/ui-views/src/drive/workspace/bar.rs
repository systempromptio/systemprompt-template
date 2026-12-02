//! The workspace's bar: back to the Drive, the document's name, who else
//! has it open, the toggles for the index, the marks and the drawer,
//! Present, Share, and the read or edit switch, Edit held back with its
//! reason where the reader may not edit.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::chip::{Chip, ChipTone};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::typography;

use super::model::WorkspaceDocument;
use super::words::{WorkspaceWords as W, count, one};
use super::{DocModeIntent, ModeSend, Send, WorkspaceIntent};
use crate::drive::touch_target;
use crate::look;

const BAR_KEY: &str = "workspace-bar";
const MODE_KEY: &str = "workspace-mode";

/// The live mode switch: whether Edit is offered and whether it is on.
pub(super) struct Switch<S> {
    pub(super) can_edit: bool,
    pub(super) editing: bool,
    pub(super) send: ModeSend<S>,
}

// Why: past three faces the bar says how many more, as dynapps does.
const FACES: usize = 3;

pub(super) fn action<S: 'static>(
    t: &Tokens,
    (key, label, kind): (&str, &str, ButtonKind),
    (disabled, size): (bool, SizeClass),
    (send, intent): (Send<S>, WorkspaceIntent),
) -> El {
    ButtonProps::new(key.to_owned(), label.to_owned())
        .kind(kind)
        .size(ButtonSize::Small)
        .disabled(disabled)
        .view(t, move |state: &mut S| send(state, intent.clone()))
        .min_h(look::control_height(t, size).max(touch_target(t, size)))
}

const fn toggle(shown: bool) -> ButtonKind {
    if shown {
        ButtonKind::Secondary
    } else {
        ButtonKind::Ghost
    }
}

fn presence(t: &Tokens, doc: &WorkspaceDocument, size: SizeClass) -> Option<El> {
    if doc.presence.is_empty() {
        return None;
    }
    let names: Vec<&str> = doc.presence.iter().map(|p| p.name.as_str()).collect();
    let label = one(W::HereNow, doc.locale, ("names", &names.join(", ")));
    let mut faces = row()
        .key("workspace-presence")
        .role("group")
        .label(label)
        .gap(t.layout.space.xxs)
        .center_y()
        .children(doc.presence.iter().take(FACES).map(|p| {
            el().key(format!("face-{}", p.id.as_str()))
                .child(Avatar::new(p.id.as_str(), p.name.clone()).build(t))
        }));
    let more = doc.presence.len().saturating_sub(FACES);
    if more > 0 {
        faces = faces
            .child(typography::meta(t, size, count(W::MoreHere, doc.locale, more)).a11y_hidden());
    }
    Some(faces)
}

// Why: editing is a later phase: Read is the mode, Edit is shown held
// back with its reason beside it, so the reader knows it is coming.
fn mode<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass) -> El {
    let edit = ButtonProps::new(MODE_KEY, W::ModeEdit.text(locale))
        .kind(ButtonKind::Ghost)
        .size(ButtonSize::Small)
        .disabled(true)
        .view(t, |_: &mut S| {})
        .min_h(look::control_height(t, size).max(touch_target(t, size)));
    let read = Chip::new("workspace-mode-read", W::ModeRead.text(locale))
        .tone(ChipTone::Info)
        .size_class(size)
        .build(t);
    row()
        .key("workspace-mode-group")
        .role("group")
        .label(W::Mode.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(read)
        .child(edit)
        .child(
            typography::meta(t, size, W::EditLater.text(locale))
                .key("workspace-mode-reason")
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .wrap(),
        )
}

// Why: Read and Edit as two buttons, the one in force filled; Edit is
// disabled, with its reason beside it, below edit access.
fn live_mode<S: 'static>(t: &Tokens, locale: Locale, size: SizeClass, switch: &Switch<S>) -> El {
    let send = switch.send;
    let height = look::control_height(t, size).max(touch_target(t, size));
    let read = ButtonProps::new("workspace-mode-read", W::ModeRead.text(locale))
        .kind(toggle(!switch.editing))
        .size(ButtonSize::Small)
        .view(t, move |s: &mut S| send(s, DocModeIntent::Read))
        .min_h(height);
    let edit = ButtonProps::new(MODE_KEY, W::ModeEdit.text(locale))
        .kind(toggle(switch.editing))
        .size(ButtonSize::Small)
        .disabled(!switch.can_edit)
        .view(t, move |s: &mut S| send(s, DocModeIntent::Edit))
        .min_h(height);
    let mut group = row()
        .key("workspace-mode-group")
        .role("group")
        .label(W::Mode.text(locale))
        .w_full()
        .gap(t.layout.space.xs)
        .center_y()
        .child(read)
        .child(edit);
    if !switch.can_edit {
        group = group.child(
            typography::meta(t, size, W::EditLevel.text(locale))
                .key("workspace-mode-reason")
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none)
                .wrap(),
        );
    }
    group
}

fn toggles<S: 'static>(t: &Tokens, doc: &WorkspaceDocument, size: SizeClass, send: Send<S>) -> El {
    let locale = doc.locale;
    let p = doc.panes;
    let mut tools = row()
        .key("workspace-tools")
        .gap(t.layout.space.xs)
        .center_y();
    if !doc.outline.is_empty() {
        let word = if p.outline {
            W::HideOutline
        } else {
            W::ShowOutline
        };
        tools = tools.child(action(
            t,
            (
                "workspace-outline-toggle",
                word.text(locale),
                toggle(p.outline),
            ),
            (false, size),
            (send, WorkspaceIntent::ToggleOutline),
        ));
    }
    if doc.body.takes_comments() {
        let word = if p.marks { W::HideMarks } else { W::ShowMarks };
        tools = tools.child(action(
            t,
            ("workspace-marks-toggle", word.text(locale), toggle(p.marks)),
            (false, size),
            (send, WorkspaceIntent::ToggleMarks),
        ));
    }
    let word = if p.drawer {
        W::HideDrawer
    } else {
        W::ShowDrawer
    };
    tools
        .child(action(
            t,
            (
                "workspace-drawer-toggle",
                word.text(locale),
                toggle(p.drawer),
            ),
            (false, size),
            (send, WorkspaceIntent::ToggleDrawer),
        ))
        .child(action(
            t,
            (
                "workspace-present",
                W::Present.text(locale),
                ButtonKind::Secondary,
            ),
            (false, size),
            (send, WorkspaceIntent::Present),
        ))
        .child(action(
            t,
            (
                "workspace-share",
                W::Share.text(locale),
                ButtonKind::Primary,
            ),
            (!doc.can_share, size),
            (send, WorkspaceIntent::Share),
        ))
}

pub(super) fn bar<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    size: SizeClass,
    (send, switch): (Send<S>, Option<Switch<S>>),
) -> El {
    let s = &t.layout.space;
    let locale = doc.locale;
    let title = typography::item_title(t, size, doc.name.clone())
        .key("workspace-title")
        .role("heading")
        .level(1)
        .truncate();
    let mut top = row()
        .key("workspace-title-row")
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(action(
            t,
            (
                "workspace-back",
                W::BackToDrive.text(locale),
                ButtonKind::Ghost,
            ),
            (false, size),
            (send, WorkspaceIntent::Back),
        ))
        .child(row().grow(1.0).shrink().min_w(s.none).child(title));
    if let Some(faces) = presence(t, doc, size) {
        top = top.child(faces);
    }
    // Why: the toolbar keeps one line at every width; the reason Share is
    // held back is a line of its own under it, outside the toolbar.
    let under = row()
        .key("workspace-actions")
        .role("toolbar")
        .label(W::Bar.text(locale))
        .w_full()
        .gap(s.sm)
        .center_y()
        .child(toggles(t, doc, size, send))
        .child(el().grow(1.0));
    let mut bar = col()
        .key(BAR_KEY)
        .w_full()
        .px(s.md)
        .py(s.sm)
        .gap(s.sm)
        .child(top)
        .child(under);
    if !doc.can_share {
        bar = bar.child(
            typography::meta(t, size, W::ShareLevel.text(locale))
                .key("workspace-share-reason")
                .w_full()
                .wrap(),
        );
    }
    bar.child(switch.map_or_else(
        || mode::<S>(t, locale, size),
        |sw| live_mode(t, locale, size, &sw),
    ))
}
