//! The extras joined to the live window: the welcome followed as the page
//! changes, the projects followed as the list and the ledger arrive, the
//! welcome's key and every extras' entry in the command palette.

use std::time::Duration;

use systemprompt_identifiers::engine::ProjectId;
use systemprompt_ui_views::components::locale::Catalogue;
use systemprompt_ui_views::components::palette::PaletteEntry;
use systemprompt_ui_views::components::theme::rune::{Chord, KeyEvent};
use systemprompt_ui_views::frame::projects::{
    ProjectLoad, ProjectOrder, ProjectOrderIntent, project_order_bindings,
};
use systemprompt_ui_views::home::hero::hero_bindings_in;
use systemprompt_ui_views::home::hero::typing::CHAR_MS;
use systemprompt_ui_views::transcript::{Binding, Reach, RowRef};
use systemprompt_ui_views::update::update_flow_bindings_in;

use super::super::toasts::words::HostWords;
use super::super::{Effect, LiveApp, Page};
use super::{
    ExtrasHost, ProjectMove, ShellExtras, hero_intent, named, project_host, projects_of,
    random_unit, typing_now,
};

const HERO: &str = "Hero:";
const PROJECTS: &str = "Projects:";
const UPDATE: &str = "UpdateFlow:";

impl ExtrasHost for LiveApp {
    fn extras(&mut self) -> &mut ShellExtras {
        &mut self.shell_extras
    }

    fn focus_composer(&mut self) {
        self.push(Effect::FocusInput);
    }

    fn open_project(&mut self, project: &ProjectId) {
        let directory = self
            .sessions
            .roots()
            .iter()
            .find(|s| &s.project_id == project)
            .map(|s| std::path::Path::new(&s.directory).display().to_string());
        if let Some(directory) = directory {
            self.choose_project(&directory);
        }
    }

    fn save_order(&mut self, change: &ProjectMove) {
        self.edit_ledger(|l| change.on(l));
    }

    fn add_project(&mut self) {
        self.push(Effect::ChooseProject);
    }

    fn retry_projects(&mut self) {
        self.list_sessions();
    }
}

// Why: the welcome shows over the empty session, signed in, with nothing
// open; each settle follows it so a showing picks its phrase once.
pub fn follow_hero(app: &mut LiveApp) {
    let shown = app.gate.is_none() && app.open.is_none() && app.page == Page::Session;
    let named = named(&app.accounts);
    app.shell_extras.hero.follow(shown, named, random_unit());
    // Why: the welcome types on the clock, not on an event: while it types
    // a wake one keystroke on redraws it, and its settle wakes it again.
    if typing_now(&app.shell_extras, (app.locale, &app.accounts)) {
        let gap = Duration::from_secs_f64(CHAR_MS / 1000.0);
        app.push(Effect::WakeToasts(gap));
    }
}

// Why: the projects the list names, noted in the ledger once it is read
// (never before, so the saved order is not written over) and sorted by it.
pub fn follow_projects(app: &mut LiveApp) {
    let Some(account) = app.accounts.active.clone() else {
        return;
    };
    let projects = projects_of(app.sessions.roots());
    if app.instances.loaded {
        let shown: Vec<ProjectId> = projects.iter().map(|p| p.id.clone()).collect();
        app.edit_ledger(|l| l.note_projects(&account, &shown));
    }
    let ledger = app.instances.ledger.clone();
    app.shell_extras.projects.show(&ledger, &account, projects);
}

fn chorded<I: Clone>(bindings: &[Binding<I>], ev: &KeyEvent) -> Option<I> {
    bindings.iter().find_map(|b| match b.reach {
        Reach::Chord(spec) if Chord::parse(spec).is_ok_and(|c| c.matches(ev)) => b.intent(None),
        Reach::Chord(_) | Reach::Palette(_) => None,
    })
}

// Why: the welcome's own chord, only while it shows; the project list's
// keys are the list's, taken while it holds focus.
pub fn shell_key(app: &mut LiveApp, ev: &KeyEvent) -> bool {
    if app.shell_extras.hero.showing().is_none() {
        return false;
    }
    chorded(&hero_bindings_in(app.locale), ev).is_some_and(|intent| {
        hero_intent(app, intent);
        true
    })
}

// Why: the project a targeted move acts on from the palette: the open
// session's.
fn open_project_row(app: &LiveApp) -> Option<RowRef> {
    let session = app.open.as_ref()?.session.as_ref()?;
    Some(RowRef(session.project_id.to_string()))
}

fn listed<I: Clone>(
    bindings: &[Binding<I>],
    focused: Option<&RowRef>,
    (prefix, group): (&str, &str),
) -> Vec<PaletteEntry> {
    bindings
        .iter()
        .enumerate()
        .filter_map(|(at, b)| match b.reach {
            Reach::Palette(title) => b
                .intent(focused.cloned())
                .map(|_| PaletteEntry::new(format!("{prefix}{at}"), title, group)),
            Reach::Chord(_) => None,
        })
        .collect()
}

// Why: Add is always offered; Retry only after a failed read; the «other»
// row's entry only while it is listed; a move only with projects to move.
const fn project_offered(order: &ProjectOrder, intent: &ProjectOrderIntent) -> bool {
    match intent {
        ProjectOrderIntent::Add => true,
        ProjectOrderIntent::Retry => {
            matches!(order.load, ProjectLoad::Failed(_) | ProjectLoad::Offline)
        },
        ProjectOrderIntent::OpenOther => order.other.is_some(),
        _ => !order.projects.is_empty(),
    }
}

#[must_use]
pub fn palette_entries(app: &LiveApp) -> Vec<PaletteEntry> {
    let locale = app.locale;
    let general = HostWords::GroupGeneral.text(locale);
    let view = HostWords::GroupView.text(locale);
    let row = open_project_row(app);
    let mut all = Vec::new();
    if app.shell_extras.hero.showing().is_some() {
        all.extend(listed(&hero_bindings_in(locale), None, (HERO, general)));
    }
    let order = &app.shell_extras.projects.order;
    all.extend(
        listed(
            &project_order_bindings(locale),
            row.as_ref(),
            (PROJECTS, view),
        )
        .into_iter()
        .filter(|entry| {
            chosen(
                &project_order_bindings(locale),
                &entry.id,
                PROJECTS,
                row.clone(),
            )
            .is_some_and(|intent| project_offered(order, &intent))
        }),
    );
    let update: Vec<PaletteEntry> = update_flow_bindings_in(locale)
        .iter()
        .enumerate()
        .filter_map(|(at, b)| match b.reach {
            Reach::Palette(title) => b
                .intent(None)
                .filter(|intent| app.update_offers(intent))
                .map(|_| PaletteEntry::new(format!("{UPDATE}{at}"), title, general)),
            Reach::Chord(_) => None,
        })
        .collect();
    all.extend(update);
    all
}

fn chosen<I: Clone>(
    bindings: &[Binding<I>],
    id: &str,
    prefix: &str,
    row: Option<RowRef>,
) -> Option<I> {
    let at: usize = id.strip_prefix(prefix)?.parse().ok()?;
    bindings.get(at)?.intent(row)
}

// Why: a chosen extras' entry, run as its control runs it; false when the
// entry is not the extras'.
pub fn run_palette(app: &mut LiveApp, id: &str) -> bool {
    let locale = app.locale;
    if let Some(intent) = chosen(&hero_bindings_in(locale), id, HERO, None) {
        hero_intent(app, intent);
    } else if let Some(intent) = chosen(
        &project_order_bindings(locale),
        id,
        PROJECTS,
        open_project_row(app),
    ) {
        (project_host::<LiveApp>().send)(app, intent);
    } else if let Some(intent) = chosen(&update_flow_bindings_in(locale), id, UPDATE, None) {
        if app.update_offers(&intent) {
            app.update_flow_intent(intent);
        }
    } else {
        return false;
    }
    true
}
