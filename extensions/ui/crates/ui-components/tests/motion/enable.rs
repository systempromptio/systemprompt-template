use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::theme::rune::motion_gate::{self, AllowRow, Job, Run};
use systemprompt_ui_components::theme::rune::{Cx, El, col};

use crate::{record, scheme_tokens};

// A send action that is the quiet disabled box with no draft and the filled
// primary with one, as a composer draws it.
#[derive(Default)]
struct Draft {
    ready: bool,
}

fn view(s: &Draft, cx: &mut Cx<Draft>) -> El {
    let t = scheme_tokens(cx);
    let kind = if s.ready {
        ButtonKind::Primary
    } else {
        ButtonKind::Secondary
    };
    col().padding(t.layout.space.xl).child(
        ButtonProps::new("send", "Send")
            .kind(kind)
            .disabled(!s.ready)
            .view(t, |_: &mut Draft| {}),
    )
}

fn toggle() -> Job {
    Box::new(|| {
        record(Draft::default(), view, |r: &mut Run<Draft>| {
            r.act("draft appears", |rt| {
                rt.update(|s, tx| {
                    tx.animated();
                    s.ready = true;
                });
            });
            r.play(1.0);
            r.act("draft cleared", |rt| {
                rt.update(|s, tx| {
                    tx.animated();
                    s.ready = false;
                });
            });
            r.play(1.0);
        })
    })
}

const ALLOW: &[AllowRow] = &[];

#[test]
fn enabling_a_button_cross_fades_its_dim_and_fill_on_one_token() {
    motion_gate::gate_rows(vec![("button/enable".into(), toggle())], ALLOW);
}
