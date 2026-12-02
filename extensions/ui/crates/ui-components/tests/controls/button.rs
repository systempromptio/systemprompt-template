use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::theme::rune::{Cx, El, row};

use super::harness::{Harness, can_click, has_state, name, role, tokens};

#[derive(Default)]
struct Presses {
    save: u32,
    cancel: u32,
    delete: u32,
    sync: u32,
}

fn view(_: &Presses, cx: &mut Cx<Presses>) -> El {
    let t = tokens(cx);
    row()
        .gap(t.layout.space.sm)
        .child(
            ButtonProps::new("save", "Save")
                .kind(ButtonKind::Primary)
                .view(t, |s: &mut Presses| s.save += 1),
        )
        .child(ButtonProps::new("cancel", "Cancel").view(t, |s: &mut Presses| s.cancel += 1))
        .child(
            ButtonProps::new("delete", "Delete")
                .kind(ButtonKind::Danger)
                .disabled(true)
                .view(t, |s: &mut Presses| s.delete += 1),
        )
        .child(
            ButtonProps::new("sync", "Sync")
                .busy(true)
                .view(t, |s: &mut Presses| s.sync += 1),
        )
}

fn every_kind_and_size(_: &(), cx: &mut Cx<()>) -> El {
    let t = tokens(cx);
    let mut r = row().gap(t.layout.space.xs);
    for (k, kind) in [
        ButtonKind::Primary,
        ButtonKind::Secondary,
        ButtonKind::Ghost,
        ButtonKind::Danger,
    ]
    .into_iter()
    .enumerate()
    {
        for (s, size) in [ButtonSize::Small, ButtonSize::Medium, ButtonSize::Large]
            .into_iter()
            .enumerate()
        {
            r = r.child(
                ButtonProps::new(format!("b{k}{s}"), format!("Button {k} {s}"))
                    .kind(kind)
                    .size(size)
                    .view(t, |(): &mut ()| {}),
            );
        }
    }
    r
}

#[test]
fn a_button_is_named_and_presses_in_both_schemes() {
    for dark in [false, true] {
        let mut h = Harness::new(Presses::default(), view, dark);
        let save = h.node("save");
        assert_eq!(role(&save), "button", "{save:#}");
        assert_eq!(name(&save), "Save");
        assert!(can_click(&save));
        assert!(!has_state(&save, "disabled"));
        h.click("save");
        assert_eq!(h.rt.state.save, 1);
    }
}

#[test]
fn a_disabled_button_says_so_and_does_not_press() {
    let mut h = Harness::new(Presses::default(), view, false);
    let delete = h.node("delete");
    assert_eq!(role(&delete), "button");
    assert!(has_state(&delete, "disabled"), "{delete:#}");
    assert!(!can_click(&delete));
    h.click("delete");
    assert_eq!(h.rt.state.delete, 0);
}

#[test]
fn a_busy_button_keeps_its_label_shows_a_spinner_and_drops_the_press() {
    let mut h = Harness::new(Presses::default(), view, false);
    let sync = h.node("sync");
    assert_eq!(name(&sync), "Sync");
    assert!(h.busy("sync"), "busy is set on the node");
    assert!(
        !has_state(&sync, "disabled"),
        "busy is not disabled: {sync:#}"
    );
    assert!(h.has_element("spinner"));
    h.click("sync");
    assert_eq!(h.rt.state.sync, 0);
    assert!(!h.busy("save"));
}

#[test]
fn hover_shows_on_the_button_under_the_pointer() {
    let mut h = Harness::new(Presses::default(), view, false);
    assert!(!h.hovered("cancel"));
    h.hover("cancel");
    assert!(h.hovered("cancel"));
    assert!(!h.hovered("save"));
}

#[test]
fn tab_follows_the_visual_order_and_skips_the_disabled_button() {
    let mut h = Harness::new(Presses::default(), view, false);
    let order = h.focus_order(&["save", "cancel", "delete", "sync"], 3);
    assert_eq!(order, ["save", "cancel", "sync"], "{order:?}");
    assert!(h.focus_visible("sync"));
}

#[test]
fn a_focused_button_presses_from_the_keyboard() {
    let mut h = Harness::new(Presses::default(), view, false);
    h.tab();
    assert!(h.focus_within("save"));
    h.space();
    assert_eq!(h.rt.state.save, 1);
}

#[test]
fn every_kind_and_size_is_a_named_button() {
    let h = Harness::new((), every_kind_and_size, false);
    for k in 0..4 {
        for s in 0..3 {
            let n = h.node(&format!("b{k}{s}"));
            assert_eq!(role(&n), "button");
            assert_eq!(name(&n), format!("Button {k} {s}"));
        }
    }
}
