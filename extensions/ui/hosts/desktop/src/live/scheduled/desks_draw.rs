//! Scheduled's runs, run and plans pages, and the proposal cards above its
//! list, each drawn by its own view over the window's state.

use systemprompt_ui_views::components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_views::components::glyphs;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::theme::Tokens;
use systemprompt_ui_views::components::theme::rune::{El, TextEdit, col};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::plans::{PlanDockHost, PlansPanelHost, plan_dock, plans_panel_in};
use systemprompt_ui_views::scheduled::ScheduledIntent;
use systemprompt_ui_views::scheduled::list::{PageLink, page_links};
use systemprompt_ui_views::scheduled::proposals::{ProposalFields, routine_proposal_card};
use systemprompt_ui_views::scheduled::runs::{RunViewHost, run_viewer, runs_panel};
use systemprompt_ui_views::scheduled::strings::{ScheduledWords, word};

use super::super::LiveApp;
use super::words::ScheduledHostWords as W;
use super::{desks, intent};

fn back(t: &Tokens, app: &LiveApp, key: &'static str) -> El {
    ButtonProps::new(key, word(app.locale, ScheduledWords::Back))
        .kind(ButtonKind::Ghost)
        .glyph(&glyphs::CHEVRON_LEFT)
        .view(t, |s: &mut LiveApp| intent(s, ScheduledIntent::Back))
}

fn page(t: &Tokens, key: &'static str, top: El, body: El) -> El {
    col()
        .key(key)
        .w_full()
        .gap(t.layout.space.md)
        .child(top)
        .child(body)
}

const SWITCH_KEY: &str = "scheduled-switch-row";

// Why: the two pages the list leads to that its own view has no press for;
// they sit under the page title as two links, since neither page is the one
// showing.
pub(super) fn heads(t: &Tokens, app: &LiveApp, size: SizeClass) -> El {
    let link = |key, label, press| PageLink { key, label, press };
    page_links(
        t,
        (SWITCH_KEY, W::PagesGroup.text(app.locale)),
        &[
            link("scheduled-show-runs", W::ShowRuns.text(app.locale), |s| {
                desks::show_runs(s, None);
            }),
            link(
                "scheduled-show-plans",
                W::ShowPlans.text(app.locale),
                desks::show_plans,
            ),
        ],
        size,
    )
}

const fn name(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.cards.name
}

const fn instructions(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.cards.instructions
}

const fn reason(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.cards.reason
}

pub(super) fn cards(t: &Tokens, app: &LiveApp, size: SizeClass) -> Vec<El> {
    let cards = &app.desks.cards;
    let fields = ProposalFields {
        name: &cards.name,
        instructions: &cards.instructions,
        reason: &cards.reason,
        name_lens: name,
        instructions_lens: instructions,
        reason_lens: reason,
        send: desks::proposal,
    };
    cards
        .cards
        .iter()
        .map(|card| routine_proposal_card(t, card, &fields, size))
        .collect()
}

pub(super) fn runs(app: &LiveApp, t: &Tokens, size: SizeClass) -> El {
    let panel = runs_panel(t, &app.desks.runs.panel, desks::runs_panel, size);
    page(
        t,
        "scheduled-runs-page",
        back(t, app, "scheduled-runs-back"),
        panel,
    )
}

const fn reply(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.runs.reply
}

pub(super) fn run(app: &LiveApp, t: &'static Tokens, size: SizeClass) -> El {
    let host = RunViewHost {
        reply: &app.desks.runs.reply,
        reply_lens: reply,
        send: desks::run_view,
        transcript: None,
    };
    run_viewer(t, &app.desks.runs.view, &host, size)
}

const fn own(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.plans.own
}

const fn revise(s: &mut LiveApp) -> &mut TextEdit {
    &mut s.desks.plans.revise
}

pub(super) fn plans(app: &LiveApp, t: &Tokens, size: SizeClass) -> El {
    let host = PlanDockHost {
        own: &app.desks.plans.own,
        own_lens: own,
        send: desks::plan_dock,
    };
    let mut body = col().w_full().gap(t.layout.space.md);
    if let Some(dock) = plan_dock(t, &app.desks.plans.dock, &host, size) {
        body = body.child(dock);
    }
    let panel = PlansPanelHost {
        revise: &app.desks.plans.revise,
        revise_lens: revise,
        send: desks::plans_panel,
    };
    body = body.child(plans_panel_in(t, &app.desks.plans.panel, &panel, size));
    page(
        t,
        "scheduled-plans-page",
        back(t, app, "scheduled-plans-back"),
        body,
    )
}
