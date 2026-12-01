//! The runs list on the grouped ground: which runs it shows as one compact
//! choice of All, Active and Finished, the start form or the press that
//! opens it (or why a run cannot be started here), and the runs as avatar
//! rows with their state as a small mark. One run is [`detail`].

mod detail;
mod form;
mod start;

use systemprompt_ui_components::avatar::Avatar;
use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::grouped::GroupedRow;
use systemprompt_ui_components::notice::InlineNotice;
use systemprompt_ui_components::theme::rune::{El, Haptic, TextStyle, col, row, text};

use super::Ctx;
use super::approvals::tone_mark;
use super::states::{Empty, carded, grouped_page};
use crate::clock::{absolute, relative};
use crate::model::{RunRow, RunScope};
use crate::route::Screen;
use crate::state::{Intent, PhoneState};

pub use detail::detail;
pub(super) use form::agents;

fn run_row(c: &Ctx<'_>, run: &RunRow) -> El {
    let id = run.id.clone();
    let mut words = format!(
        "{}, {}, {} by {}, updated {}",
        run.title,
        run.state,
        run.mode,
        run.agent,
        absolute(run.updated_at)
    );
    if run.pending > 0 {
        words.push_str(&format!(", {} waiting for approval", run.pending));
    }
    let mut entry = GroupedRow::new(format!("run-{}", run.id), run.title.clone())
        .subtitle(format!("{} · {} · {}", run.state, run.agent, run.mode))
        .leading(Avatar::new(run.agent.clone(), run.agent.clone()).build(c.t))
        .meta(relative(c.now, run.updated_at))
        .label(words);
    if let Some(mark) = tone_mark(c, "state", run.tone, &run.state) {
        entry = entry.trailing(mark);
    }
    entry
        .chevron()
        .on_press(move |s: &mut PhoneState| s.open_run(id.clone()))
        .build(c.t)
}

fn segment(c: &Ctx<'_>, scope: RunScope, chosen: bool) -> El {
    let t = c.t;
    let p = &t.phone;
    let font = if chosen {
        TextStyle {
            weight: t.headings.title.weight,
            ..t.kit.ty.ui
        }
    } else {
        t.kit.ty.ui
    };
    let mut el = row()
        .key(format!("filter-{}", scope.label().to_lowercase()))
        .role("radio")
        .label(scope.label())
        .checked(chosen)
        .grow(1.0)
        .min_h(c.size.hit_target(t))
        .center()
        .radius(t.layout.control_radius)
        .focusable(true)
        // Why: the track is already the pressed tone, so a press shows as
        // the raised tone the chosen segment takes.
        .press_fill(p.raised)
        .child(text(scope.label()).font(font).color(p.text).a11y_hidden());
    if chosen {
        el = el.fill(p.raised).border(t.layout.hairline, p.hairline);
    }
    systemprompt_ui_components::motion::pressable(t, systemprompt_ui_components::focus::ring(t, el))
        .on_press_tx(move |s: &mut PhoneState, tx| {
            if !chosen {
                tx.haptic(Haptic::Selection);
            }
            s.filter_runs(scope);
        })
}

fn scopes(c: &Ctx<'_>, s: &PhoneState) -> El {
    let sp = &c.t.layout.space;
    row()
        .key("run-filter")
        .role("radiogroup")
        .label("Show runs")
        .w_full()
        .padding(sp.xxs)
        .gap(sp.xxs)
        .radius(c.t.layout.control_radius)
        .fill(c.t.phone.pressed)
        .children(
            RunScope::ALL
                .into_iter()
                .map(|scope| segment(c, scope, s.runs.scope == scope)),
        )
}

fn starting(c: &Ctx<'_>, s: &PhoneState) -> Vec<El> {
    if let Some(why) = &s.runs.start_blocked {
        return vec![
            InlineNotice::new("start-blocked", why.clone())
                .size_class(c.size)
                .build(c.t),
        ];
    }
    if s.start_draft.open {
        return start::start_form(c, s);
    }
    vec![super::touch(
        ButtonProps::new("start-run", "Start a run")
            .size(super::control(c.size))
            .kind(ButtonKind::Secondary)
            .view(c.t, PhoneState::open_start),
        c,
    )]
}

fn empty(c: &Ctx<'_>, scope: RunScope) -> Empty {
    let (title, next) = match scope {
        RunScope::All => (
            "No runs yet.",
            "Runs started here, on the instance or from the desktop appear here.",
        ),
        RunScope::Active | RunScope::Finished => {
            ("No runs match this filter.", "Choose All to see every run.")
        },
    };
    Empty {
        what: "runs",
        title,
        next,
        leading: Some(Avatar::default_side(c.t)),
    }
}

pub fn list(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.runs;
    let rows = model.rows.iter().map(|run| run_row(c, run)).collect();
    let empty = empty(c, model.scope);
    let mut children = starting(c, s);
    children.push(scopes(c, s));
    children.push(col().key("run-rows").w_full().children(carded(
        c,
        &model.phase,
        rows,
        &empty,
        &Screen::Runs,
    )));
    if model.has_more && model.phase.shows_rows() {
        children.push(super::touch(
            ButtonProps::new("more-runs", "Show older runs")
                .size(super::control(c.size))
                .kind(ButtonKind::Ghost)
                .view(c.t, |s: &mut PhoneState| s.send(Intent::MoreRuns)),
            c,
        ));
    }
    grouped_page(c, s, "runs-list", "Runs", children)
}
