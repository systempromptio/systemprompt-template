use systemprompt_ui_components::palette::{
    self, CommandPalette, PaletteEntry, PaletteEvents, PaletteState,
};
use systemprompt_ui_components::theme::rune::{Cx, El, Key, col};
use systemprompt_ui_components::theme::rune_kit::root;

use crate::{by_role, click_named, field, key, node, runtime, tokens};

struct State {
    palette: PaletteState,
    entries: Vec<PaletteEntry>,
    intent: Option<String>,
}

fn entries(n: usize) -> Vec<PaletteEntry> {
    let mut all = vec![
        PaletteEntry::new("session.new", "New session", "Sessions").keybind("Ctrl+N"),
        PaletteEntry::new("model.switch", "Switch model", "Models"),
        PaletteEntry::new("settings.open", "Open settings", "App").keybind("Ctrl+,"),
    ];
    all.extend((0..n).map(|i| {
        PaletteEntry::new(
            format!("filler.{i}"),
            format!("Filler command {i}"),
            "Filler",
        )
    }));
    all
}

fn state(n: usize) -> State {
    State {
        palette: PaletteState::default(),
        entries: entries(n),
        intent: None,
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tokens(cx);
    let mut layer = Vec::new();
    let events = PaletteEvents {
        access: |s: &mut State| &mut s.palette,
        intent: Box::new(|s: &mut State, id: &str| s.intent = Some(id.to_owned())),
    };
    let el = CommandPalette::new("palette", "Commands", &s.entries)
        .build(t, &s.palette, events, &mut layer);
    root(col().child(el), layer)
}

fn opened(n: usize) -> systemprompt_ui_components::theme::rune::Runtime<State> {
    let mut rt = runtime(state(n), view);
    click_named(&mut rt, "Commands");
    assert!(rt.state.palette.is_open(), "the trigger opens the palette");
    rt
}

#[test]
fn typing_ranks_the_best_match_first_and_return_emits_its_intent() {
    let mut rt = opened(0);
    for c in ["s", "w", "m"] {
        key(&mut rt, Key::Text(c.into()));
    }
    assert!(by_role(&rt.accessibility_json(), "list-box").is_some());
    key(&mut rt, Key::Enter);
    assert_eq!(rt.state.intent.as_deref(), Some("model.switch"));
    assert!(!rt.state.palette.is_open(), "a choice closes the palette");
}

#[test]
fn escape_closes_it_and_focus_returns_to_the_opener() {
    let mut rt = opened(0);
    key(&mut rt, Key::Escape);
    assert!(!rt.state.palette.is_open());
    let at = rt
        .elements()
        .into_iter()
        .find(|e| e.focused)
        .expect("focus lands somewhere after Escape");
    assert_eq!(
        at.label.as_deref(),
        Some("Commands"),
        "focus went to {at:?}"
    );
}

#[test]
fn a_long_list_mounts_only_the_rows_that_show() {
    let rt = opened(2000);
    let mounted = rt
        .elements()
        .iter()
        .filter(|e| {
            e.key
                .as_deref()
                .is_some_and(|k| k.starts_with("palette-option-"))
        })
        .count();
    assert!(
        mounted > 0 && mounted < 100,
        "{mounted} rows mounted for 2003 entries"
    );
}

#[test]
fn open_from_a_handler_shows_every_entry_as_an_option() {
    let mut s = state(0);
    palette::open(&mut s.palette);
    let rt = runtime(s, view);
    let tree = rt.accessibility_json();
    let row = node(&tree, "palette-option-session.new");
    assert_eq!(field(row, "role"), Some("list-box-option"), "{row:#}");
    assert_eq!(field(row, "description"), Some("Sessions \u{b7} Ctrl+N"));
}
