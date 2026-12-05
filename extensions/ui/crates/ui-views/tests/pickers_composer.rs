// The composer's two lists: the session's commands after "/" and the
// project's files after "@", each a popup hung from the draft field inside
// the window (rule N8), never a modal over a scrim, with every row drawn
// and Enter choosing the active one.

use std::path::PathBuf;

use systemprompt_models::session::run::CommandInfo;
use systemprompt_ui_views::components::theme::rune::Key;
use systemprompt_ui_views::composer::INPUT_KEY;
use systemprompt_ui_views::pickers::{
    PickerIntent, PickerKind, PickerList, command_items, file_items,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::dp::{BRAND, DESKTOP, DpHost, find, has, press, run_at, settle};

fn commands() -> PickerList {
    let info = |name: &str, builtin| CommandInfo {
        name: name.to_owned(),
        description: Some(format!("About {name}")),
        builtin,
    };
    PickerList::Ready(command_items(
        &[info("compact", true), info("review", false)],
        &[],
    ))
}

fn files() -> PickerList {
    let paths: Vec<PathBuf> = ["src/main.rs", "README.md"]
        .iter()
        .map(PathBuf::from)
        .collect();
    PickerList::Ready(file_items(&paths, &[]))
}

fn opened(kind: PickerKind, list: PickerList) -> DpHost {
    let mut host = DpHost::new(BRAND, false, DESKTOP);
    host.list = list;
    host.picker.open(kind, INPUT_KEY);
    host
}

#[test]
fn each_list_is_a_popup_on_the_draft_field_inside_the_window() {
    for (kind, list, rows) in [
        (PickerKind::Command, commands(), ["compact", "review"]),
        (PickerKind::File, files(), ["src/main.rs", "README.md"]),
    ] {
        let mut rt = run_at(opened(kind, list), DESKTOP);
        settle(&mut rt);
        for id in rows {
            assert!(
                has(&rt, &format!("picker-option-{id}")),
                "{kind:?}: {id} listed"
            );
        }
        assert!(!has(&rt, "picker-scrim"), "{kind:?} dims nothing behind it");
        let panel = find(&rt, "picker-panel");
        let field = find(&rt, INPUT_KEY);
        assert!(panel.rect[1] >= 0.0, "{kind:?} stays inside the window");
        assert!(
            panel.rect[1] + panel.rect[3] <= field.rect[1] + 1.0,
            "{kind:?} stands above the draft"
        );
    }
}

#[test]
fn enter_chooses_the_active_command() {
    let mut rt = run_at(opened(PickerKind::Command, commands()), DESKTOP);
    settle(&mut rt);
    press(&mut rt, Key::Enter);
    rt.update(|h, _| {
        assert_eq!(
            h.p_intents,
            [PickerIntent::Choose(RowRef("compact".to_owned()))]
        );
        assert!(!h.picker.is_open());
    });
}
