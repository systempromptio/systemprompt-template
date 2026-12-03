// A session's edits as the frame draws them: the Changes section of the
// details panel, a changed file's diff page with its folds and Back, the
// revert confirmation and the reverted strip's Restore, and the rename
// dialog. Each press sends its intent; nothing here changes the session.

use std::sync::OnceLock;

use systemprompt_screens::governance::SyncLine;
use systemprompt_ui_views::components::theme::current;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Env, Runtime, TextEdit, col};
use systemprompt_ui_views::frame::{
    ChangedFile, DetailFacts, DiffHost, DiffPage, DiffRow, FrameIntent, details_panel_with,
    diff_page, rename_dialog_in, revert_dialog, reverted_strip,
};

use crate::common::{BRAND, DESKTOP, Host, Run, apply, assert_labelled, find, has, run};

fn facts() -> DetailFacts {
    DetailFacts {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        project: Some("acme".to_owned()),
        model: None,
        mode: None,
        tokens: None,
        cost_microdollars: None,
        todos: Vec::new(),
        governance: SyncLine::SignedOut,
        record: None,
    }
}

fn files() -> Vec<ChangedFile> {
    vec![ChangedFile {
        path: "src/lib.rs".to_owned(),
        added: 3,
        removed: 1,
    }]
}

fn changes_view(host: &Host, _: &mut Cx<Host>) -> El {
    let listed = files();
    details_panel_with(host.tokens(), &facts(), Some(&listed), host.size, apply)
}

fn unchanged_view(host: &Host, _: &mut Cx<Host>) -> El {
    details_panel_with(host.tokens(), &facts(), Some(&[]), host.size, apply)
}

fn unread_view(host: &Host, _: &mut Cx<Host>) -> El {
    details_panel_with(host.tokens(), &facts(), None, host.size, apply)
}

// Why: twelve unchanged lines between two edits, so the middle run folds.
fn page() -> &'static DiffPage {
    static PAGE: OnceLock<DiffPage> = OnceLock::new();
    PAGE.get_or_init(|| {
        let mut patch = String::from(
            "--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1,14 +1,14 @@\n-old first\n+new first\n",
        );
        for n in 0..12 {
            patch.push_str(&format!(" same {n}\n"));
        }
        patch.push_str("-old last\n+new last\n");
        DiffPage::new("src/lib.rs", &patch, false)
    })
}

#[expect(clippy::unnecessary_wraps, reason = "a hook signature")]
fn read(_: &Host) -> Option<&DiffPage> {
    Some(page())
}

fn diff_view(host: &Host, _: &mut Cx<Host>) -> El {
    diff_page(
        host.tokens(),
        page(),
        DiffHost { read, send: apply },
        host.size,
    )
}

fn edits_view(host: &Host, _: &mut Cx<Host>) -> El {
    let t = host.tokens();
    let mut layer = Vec::new();
    // Why: the host closes the confirmation once it is answered, as the
    // live window does, so the strip under it takes presses again.
    let asking = !host
        .intents
        .iter()
        .any(|i| matches!(i, FrameIntent::ConfirmRevert | FrameIntent::CancelRevert));
    revert_dialog(t, asking, apply, &mut layer);
    col()
        .w_full()
        .h_full()
        .child(reverted_strip(t, host.size, apply))
        .children(layer)
}

struct Naming {
    name: TextEdit,
    intents: Vec<FrameIntent>,
}

const fn naming_field(s: &mut Naming) -> &mut TextEdit {
    &mut s.name
}

fn naming_send(s: &mut Naming, intent: FrameIntent) {
    s.intents.push(intent);
}

fn rename_view(s: &Naming, _: &mut Cx<Naming>) -> El {
    let mut layer = Vec::new();
    rename_dialog_in(
        current().tokens(false),
        (Some(&s.name), naming_field),
        naming_send,
        &mut layer,
        systemprompt_ui_views::components::locale::Locale::En,
    );
    col().w_full().h_full().children(layer)
}

#[test]
fn the_changes_list_each_file_with_its_counts_and_open_its_diff() {
    let mut rt = run(Host::new(BRAND, false), changes_view, DESKTOP);
    assert_labelled(&rt);
    assert_eq!(find(&rt, "changes-title").role, "heading");
    let row = find(&rt, "change-src/lib.rs");
    assert_eq!(row.label.as_deref(), Some("src/lib.rs, 3 added, 1 removed"));
    Run::tap(&mut rt, "change-src/lib.rs");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            host.intents
                .contains(&FrameIntent::OpenChange("src/lib.rs".to_owned())),
            "{:?}",
            host.intents
        );
    });
}

#[test]
fn no_changes_is_one_muted_line_and_an_unread_list_is_left_out() {
    let rt = run(Host::new(BRAND, false), unchanged_view, DESKTOP);
    assert!(has(&rt, "no-changes"));
    let rt = run(Host::new(BRAND, true), unread_view, DESKTOP);
    assert!(!has(&rt, "changes-title"));
    assert!(!has(&rt, "changes"));
}

#[test]
fn a_diff_page_numbers_and_signs_its_lines_folds_the_unchanged_and_goes_back() {
    assert!(
        page()
            .rows
            .iter()
            .any(|r| matches!(r, DiffRow::Folded { hidden, .. } if *hidden == 6))
    );
    let mut rt = run(Host::new(BRAND, false), diff_view, DESKTOP);
    assert_eq!(find(&rt, "diff-path").role, "heading");
    assert!(has(&rt, "diff-stat"));
    let labels: Vec<String> = rt.elements().into_iter().filter_map(|e| e.label).collect();
    assert!(
        labels.iter().any(|l| l == "Added, line 1: new first"),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|l| l == "Removed, line 1: old first"),
        "{labels:?}"
    );
    assert!(has(&rt, "diff-fold-0"));
    Run::tap(&mut rt, "diff-fold-0");
    rt.frame(0.0);
    Run::tap(&mut rt, "diff-back");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert!(
            host.intents.contains(&FrameIntent::ExpandFold(0)),
            "{:?}",
            host.intents
        );
        assert!(
            host.intents.contains(&FrameIntent::CloseChange),
            "{:?}",
            host.intents
        );
    });
}

#[test]
fn opening_a_fold_lays_its_lines_out() {
    let mut opened = page().clone();
    opened.expand(0);
    assert!(
        !opened
            .rows
            .iter()
            .any(|r| matches!(r, DiffRow::Folded { .. }))
    );
    assert_ne!(opened.version, page().version);
}

#[test]
fn the_revert_confirmation_and_the_reverted_strip_send_their_intents() {
    let mut rt = run(Host::new(BRAND, false), edits_view, DESKTOP);
    assert_eq!(find(&rt, "reverted-strip").role, "status");
    assert!(has(&rt, "revert-session-dialog"));
    Run::tap(&mut rt, "revert-confirm");
    rt.frame(0.0);
    rt.update(|host, _| assert_eq!(host.intents, [FrameIntent::ConfirmRevert]));
    let mut rt = run(Host::new(BRAND, false), edits_view, DESKTOP);
    Run::tap(&mut rt, "revert-cancel");
    rt.frame(0.0);
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    Run::tap(&mut rt, "reverted-restore");
    rt.frame(0.0);
    rt.update(|host, _| {
        assert_eq!(
            host.intents,
            [FrameIntent::CancelRevert, FrameIntent::Unrevert]
        );
    });
}

#[test]
fn the_rename_dialog_holds_the_name_and_saves_or_cancels() {
    let naming = Naming {
        name: TextEdit::new("Session 1"),
        intents: Vec::new(),
    };
    let mut rt = Runtime::new(naming, rename_view, DESKTOP, Env::new(false, 2.0));
    rt.frame(0.0);
    let keys: Vec<String> = rt.elements().into_iter().filter_map(|e| e.key).collect();
    for want in [
        "rename-session-dialog",
        "rename-field",
        "rename-save",
        "rename-cancel",
    ] {
        assert!(keys.iter().any(|k| k == want), "no {want} in {keys:?}");
    }
    Run::tap(&mut rt, "rename-save");
    rt.frame(0.0);
    Run::tap(&mut rt, "rename-cancel");
    rt.frame(0.0);
    rt.update(|s, _| {
        assert!(
            s.intents.contains(&FrameIntent::ConfirmRename),
            "{:?}",
            s.intents
        );
        assert!(
            s.intents.contains(&FrameIntent::CancelRename),
            "{:?}",
            s.intents
        );
    });
}
