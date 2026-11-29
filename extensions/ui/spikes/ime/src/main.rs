//! F0 spike: one text field, to see what Rune does with an input method's composition.
//! `cargo run -p spike-ime` opens the window; type with IBus or Fcitx (Linux), the Windows
//! IME or a macOS input source and watch the line under the field, which shows the field's
//! open composition (preedit) separately from its committed text.
//! The tests drive the same events the platform hosts deliver (`Runtime::ime`), headlessly.

#![forbid(unsafe_code)]

use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, TextEdit, col, text, text_input};

#[derive(Default)]
pub struct State {
    pub field: TextEdit,
}

fn composition(s: &State) -> String {
    match s.field.preedit() {
        Some((p, _)) => format!("composing: {p}"),
        None => "composing: (nothing)".to_owned(),
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    let field = text_input(&s.field, type_::BODY)
        .key("field")
        .label("Name")
        .single_line()
        .placeholder("Type here, with an input method", t.text_secondary)
        .color(t.text)
        .w(360.0)
        .h(40.0)
        .padding(10.0)
        .radius(8.0)
        .fill(t.card)
        .on_edit(|s: &mut State| &mut s.field);
    col()
        .w_full()
        .h_full()
        .center()
        .gap(12.0)
        .fill(t.bg)
        .child(field)
        .child(text(composition(s)).key("composition").font(type_::LABEL).color(t.text_secondary))
        .child(text(format!("text: {}", s.field.text)).key("committed").font(type_::LABEL).color(t.text))
}

fn main() {
    rune::run(AppSpec::new("IME spike", (480.0, 220.0), State::default, view));
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Ime, Runtime};

    fn focused() -> Runtime<State> {
        let env = Env { system_dark: false, scale: 2.0 };
        let mut rt = Runtime::new(State::default(), view, (480.0, 220.0), env);
        rt.frame(0.0);
        let (x, y) = rt.find("field").expect("the field is laid out");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(1.0 / 60.0);
        assert!(rt.has_focus(), "a click focuses the field");
        rt
    }

    // Why: a Japanese conversion as IBus (Mozc) or Fcitx 5 sends it through winit: Enabled,
    // Why: growing preedits, then a commit that replaces the preedit.
    #[test]
    fn a_cjk_composition_shows_as_preedit_and_commits_once() {
        let mut rt = focused();
        rt.ime(Ime::Enabled);
        rt.ime(Ime::Preedit("に".into(), Some((3, 3)), Vec::new()));
        rt.frame(1.0 / 60.0);
        rt.ime(Ime::Preedit("にほん".into(), Some((9, 9)), Vec::new()));
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.field.preedit().map(|(p, _)| p), Some("にほん"));
        assert_eq!(rt.state.field.text, "", "preedit is not text yet");

        rt.ime(Ime::Commit("日本".into()));
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.field.text, "日本");
        assert_eq!(rt.state.field.preedit(), None);
    }

    #[test]
    fn an_empty_preedit_cancels_the_composition() {
        let mut rt = focused();
        rt.ime(Ime::Preedit("한".into(), Some((3, 3)), Vec::new()));
        rt.frame(1.0 / 60.0);
        rt.ime(Ime::Preedit(String::new(), None, Vec::new()));
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.field.preedit(), None);
        assert_eq!(rt.state.field.text, "");
    }

    // Why: a blur or a window going inactive mid-composition keeps what was shown.
    #[test]
    fn finishing_a_composition_keeps_what_it_showed() {
        let mut rt = focused();
        rt.ime(Ime::Preedit("中文".into(), Some((6, 6)), Vec::new()));
        rt.frame(1.0 / 60.0);
        rt.finish_composition();
        rt.frame(1.0 / 60.0);
        assert_eq!(rt.state.field.text, "中文");
        assert_eq!(rt.state.field.preedit(), None);
    }

    #[test]
    fn the_field_reads_as_a_named_text_box() {
        let rt = focused();
        let tree = rt.accessibility_json().to_string();
        assert!(tree.contains("\"key\":\"field\""), "{tree}");
        assert!(tree.contains("\"name\":\"Name\""), "{tree}");
    }
}
