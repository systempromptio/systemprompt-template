// Every transcript change runs through Rune's motion gate on the virtual
// clock in both brands and schemes: a streamed reply revealing, a tool call
// opening, an approval resolving, and a tool call reversed half way open.

use systemprompt_engine::store::PartBody;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::motion_gate::{self, AllowRow, Job, Recording};
use systemprompt_ui_views::components::theme::rune::{Env, Runtime};

use crate::conv::{DESKTOP, Run, SessionHost, View, fixture, session_view};

const HZ: f64 = 120.0;
// Why: long enough for the slowest motion token any brand declares to land.
const SETTLE: f64 = 2.0;

fn start(host: SessionHost) -> Run<SessionHost> {
    let dark = host.dark;
    let mut r = Run::new(
        Runtime::new(host, session_view as View, DESKTOP, Env::new(dark, 1.0)),
        HZ,
    );
    r.idle(1.0);
    r.step();
    r
}

fn tool_key(host: &SessionHost) -> String {
    host.transcript
        .rows
        .rows
        .iter()
        .find(|r| matches!(r.kind, systemprompt_ui_views::transcript::RowKind::Tool(_)))
        .map(|r| format!("toggle-{}", r.key))
        .expect("a tool row")
}

fn stream(brand: Embedded, dark: bool) -> Recording {
    let (mut convo, state) = fixture::streaming();
    let mut host = SessionHost::new(brand, dark);
    host.transcript = state;
    let mut r = start(host);
    for i in 0..3 {
        if let Some(PartBody::Text { text, .. }) = convo
            .messages
            .last_mut()
            .and_then(|m| m.parts.last_mut())
            .map(|p| &mut p.body)
        {
            text.push_str(&format!(
                " chunk {i} adds a sentence that wraps onto a new line of the reply."
            ));
        }
        let rows = convo.rows();
        r.act("delta", move |rt| {
            rt.update(move |h, tx| {
                tx.animated();
                h.transcript.set_rows(rows);
            })
        });
        r.play(0.25);
    }
    r.play(SETTLE);
    r.rec
}

fn expand(brand: Embedded, dark: bool) -> Recording {
    let host = SessionHost::new(brand, dark);
    let key = tool_key(&host);
    let mut r = start(host);
    r.act("open tool", |rt| Run::tap(rt, &key));
    r.play(SETTLE);
    r.rec
}

// Why: reversed at half the disclosure's travel, the row must turn back
// from where it is, with no jump.
fn expand_reversed(brand: Embedded, dark: bool) -> Recording {
    let host = SessionHost::new(brand, dark);
    let key = tool_key(&host);
    let half = f64::from(host.tokens().motion.disclosure.response()) / 2.0;
    let mut r = start(host);
    let again = key.clone();
    r.act("open tool", move |rt| Run::tap(rt, &key));
    r.play(half);
    r.act("close tool", move |rt| Run::tap(rt, &again));
    r.play(SETTLE);
    r.rec
}

fn resolve(brand: Embedded, dark: bool) -> Recording {
    let (mut convo, state) = fixture::approval();
    let call = state.approvals[0].call.clone();
    let mut host = SessionHost::new(brand, dark);
    host.transcript = state;
    let mut r = start(host);
    let approve = format!("approve-{call}");
    r.act("approve", move |rt| Run::tap(rt, &approve));
    r.play(0.4);
    convo.approvals.clear();
    let rows = convo.rows();
    r.act("server confirms", move |rt| {
        rt.update(move |h, tx| {
            tx.animated();
            h.transcript.confirm(&call);
            h.transcript.set_rows(rows);
        })
    });
    r.play(SETTLE);
    r.rec
}

fn cell(
    name: &str,
    brand: Embedded,
    dark: bool,
    record: fn(Embedded, bool) -> Recording,
) -> (String, Job) {
    let scheme = if dark { "dark" } else { "light" };
    (
        format!("{name}/{}/{scheme}", brand.id()),
        Box::new(move || record(brand, dark)),
    )
}

// Why: after the tap that opens a tool, the pointer rests over the
// selectable reply above it and its hover tint blinks on two cells as the
// row grows under it; the tint is the markdown widget's, not this view's.
const ALLOW: &[AllowRow] = &[AllowRow::new(
    "flash",
    "-md/",
    "tool-expand",
    "markdown hover tint under the resting pointer",
)
.max(4)];

#[test]
fn transcript_motion_gate() {
    let mut cells = Vec::new();
    for brand in Embedded::ALL {
        for dark in [false, true] {
            cells.push(cell("stream-reveal", brand, dark, stream));
            cells.push(cell("tool-expand", brand, dark, expand));
            cells.push(cell("tool-expand-reversed", brand, dark, expand_reversed));
            cells.push(cell("approval-resolve", brand, dark, resolve));
        }
    }
    motion_gate::gate_rows(cells, ALLOW);
}
