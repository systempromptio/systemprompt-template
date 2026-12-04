//! The workspace's one top bar, the kit's workspace bar: back to the Drive,
//! the document's name opening its menu (download, the marks), the format
//! badge, where the edits stand, then who else has it open, the icon
//! actions (contents, comments, present, details) and Share, the one
//! primary button, held back with its reason where the reader may not share.

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::drawer_tabs::DrawerTab;
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::menu::MenuItem;
use systemprompt_ui_components::page_head::WorkspaceBar;
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col, el, row};
use systemprompt_ui_components::toolbar::Tool;
use systemprompt_ui_components::{glyphs, typography};

use super::model::WorkspaceDocument;
use super::words::{WorkspaceWords as W, count, one};
use super::{ModeSend, Send, WorkspaceIntent, WorkspaceParts, outline};
use crate::drive::touch_target;
use crate::editor::DocSave;
use crate::look;

pub(super) const BAR_KEY: &str = "workspace-bar";

pub(super) struct Switch<S> {
    pub(super) can_edit: bool,
    pub(super) editing: bool,
    pub(super) send: ModeSend<S>,
}

// Why: past three faces the bar says how many more, as dynapps does.
const FACES: usize = 3;

// Why: under this width, in body-text ems, the name has shrunk to its
// least and the format chip is the first part to go.
const BADGE_EMS: f32 = 48.0;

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

fn saved(t: &Tokens, doc: &WorkspaceDocument, size: SizeClass) -> Option<El> {
    let l = doc.locale;
    let words = match doc.save? {
        DocSave::Saved => W::Saved.text(l).to_owned(),
        DocSave::Saving => W::Saving.text(l).to_owned(),
        DocSave::Unsaved => W::Unsaved.text(l).to_owned(),
        DocSave::Offline { queued } => count(W::Offline, l, queued),
        DocSave::AccessChanged => W::AccessChanged.text(l).to_owned(),
    };
    Some(
        typography::meta(t, size, words)
            .key("workspace-save")
            .role("status")
            .truncate(),
    )
}

fn name_menu<S: 'static>(doc: &WorkspaceDocument, send: Send<S>) -> Vec<MenuItem> {
    let l = doc.locale;
    let mut items = vec![
        MenuItem::new("workspace-name-download", W::Download.text(l))
            .icon(&glyphs::DOWNLOAD)
            .on_select(move |s: &mut S| send(s, WorkspaceIntent::Download)),
    ];
    if doc.can_rename {
        items.push(
            MenuItem::new("workspace-name-rename", W::Rename.text(l))
                .on_select(move |s: &mut S| send(s, WorkspaceIntent::Rename)),
        );
    }
    if doc.can_move {
        items.push(
            MenuItem::new("workspace-name-move", W::Move.text(l))
                .on_select(move |s: &mut S| send(s, WorkspaceIntent::Move)),
        );
    }
    if doc.body.takes_comments() {
        items.push(
            MenuItem::new("workspace-marks-toggle", W::ShowMarks.text(l))
                .checked(doc.panes.marks)
                .on_select(move |s: &mut S| send(s, WorkspaceIntent::ToggleMarks)),
        );
    }
    items
}

fn showing(doc: &WorkspaceDocument, parts: WorkspaceParts<'_>, tab: DrawerTab) -> bool {
    doc.panes.drawer && parts.drawer.is_open() && parts.drawer.tab() == tab
}

// Why: with room for the rail the toggle shows or hides it; without, it
// opens the outline as a flyout and puts it away again.
fn outline_tool(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
) -> Tool<WorkspaceIntent> {
    let room = outline::fits(t, (parts.width, doc.panes.drawer));
    let (shown, intent) = match (room, doc.panes.over) {
        (true, _) => (doc.panes.outline, WorkspaceIntent::ToggleOutline),
        (false, true) => (true, WorkspaceIntent::CloseOutline),
        (false, false) => (false, WorkspaceIntent::OpenOutline),
    };
    let word = if shown {
        W::HideOutline
    } else {
        W::ShowOutline
    };
    Tool::icon(
        "workspace-outline-toggle",
        &glyphs::OUTLINE,
        word.text(doc.locale),
        intent,
    )
    .toggled(shown)
}

fn tools(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
) -> Vec<Tool<WorkspaceIntent>> {
    let l = doc.locale;
    let mut tools = Vec::new();
    if !doc.outline.is_empty() {
        tools.push(outline_tool(t, doc, parts));
    }
    // Why: an open thread shows its count on the button, so a comment left
    // for the reader is seen before the drawer is opened.
    let open = doc.threads.list().iter().filter(|th| !th.resolved).count();
    let comments = Tool::icon(
        "workspace-comments-toggle",
        &glyphs::COMMENT,
        W::Comments.text(l),
        WorkspaceIntent::OpenTab(DrawerTab::Comments),
    )
    .toggled(showing(doc, parts, DrawerTab::Comments));
    tools.push(if open > 0 {
        comments.badge(open.to_string())
    } else {
        comments
    });
    tools.push(Tool::icon(
        "workspace-present",
        &glyphs::PRESENT,
        W::Present.text(l),
        WorkspaceIntent::Present,
    ));
    tools.push(
        Tool::icon(
            "workspace-drawer-toggle",
            &glyphs::DETAILS,
            W::Details.text(l),
            WorkspaceIntent::OpenTab(DrawerTab::Info),
        )
        .toggled(showing(doc, parts, DrawerTab::Info)),
    );
    tools
}

pub(super) fn bar<S: 'static>(
    t: &Tokens,
    doc: &WorkspaceDocument,
    parts: WorkspaceParts<'_>,
    (send, status): (Send<S>, Option<El>),
    layer: &mut Vec<El>,
) -> El {
    let (size, l) = (parts.size, doc.locale);
    let mut bar = WorkspaceBar::new(BAR_KEY, doc.name.clone())
        .locale(l)
        .size_class(size)
        .part_keys("workspace-back", "workspace-title", "workspace-share")
        .back(&glyphs::ARROW_LEFT, WorkspaceIntent::Back)
        .name_menu(name_menu(doc, send), doc.menus.name)
        .primary(W::Share.text(l), WorkspaceIntent::Share)
        .primary_disabled(!doc.can_share)
        .more_open(doc.menus.more);
    if !doc.format.is_empty() && parts.width >= t.kit.ty.ui.size * BADGE_EMS {
        bar = bar.badge(doc.format.clone());
    }
    if let Some(status) = status.or_else(|| saved(t, doc, size)) {
        bar = bar.status(status);
    }
    if let Some(faces) = presence(t, doc, size) {
        bar = bar.faces(faces);
    }
    for tool in tools(t, doc, parts) {
        bar = bar.action(tool);
    }
    let bar = bar.build(
        t,
        layer,
        move |s: &mut S, intent: WorkspaceIntent| send(s, intent),
        (
            move |s: &mut S, _: bool| send(s, WorkspaceIntent::ToggleNameMenu),
            move |s: &mut S, _: bool| send(s, WorkspaceIntent::ToggleMore),
        ),
    );
    let mut head = col()
        .key("workspace-head")
        .label(W::Bar.text(l))
        .w_full()
        .child(bar);
    if !doc.can_share {
        let s = &t.layout.space;
        head = head.child(
            typography::meta(t, size, W::ShareLevel.text(l))
                .key("workspace-share-reason")
                .w_full()
                .px(s.md)
                .py(s.xs)
                .wrap(),
        );
    }
    head
}
