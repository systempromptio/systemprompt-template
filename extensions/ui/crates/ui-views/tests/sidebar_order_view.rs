// The sidebar's project order: the saved order's pure updates, the list in
// every read state at every size, brand and scheme, a drag showing the drop
// line and landing there, Alt with an arrow moving the focused project, the
// intents' moves, and the bindings reaching every intent.

use systemprompt_identifiers::engine::{IdClock, ProjectId};
use systemprompt_ui_views::components::drag_list::DragState;
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::projects::{
    PROJECT_LIST_KEY, ProjectHost, ProjectLoad, ProjectOrder, ProjectOrderIntent, ProjectPlace,
    SidebarProject, added, move_project, project_list, project_order_bindings, sorted,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::{
    BRAND, REGULAR, assert_state, assert_still, find, focused, has, matrix, run, settle, sizes,
    tokens,
};

struct App {
    brand: Embedded,
    dark: bool,
    size: SizeClass,
    order: ProjectOrder,
    saved: Vec<Vec<ProjectId>>,
    intents: Vec<ProjectOrderIntent>,
}

fn ids(n: usize) -> Vec<ProjectId> {
    let clock = IdClock::new();
    (0..n).map(|_| ProjectId::mint(&clock)).collect()
}

fn projects(ids: &[ProjectId]) -> Vec<SidebarProject> {
    let names = ["Website", "Mobile", "Billing", "Research"];
    ids.iter()
        .zip(names)
        .enumerate()
        .map(|(i, (id, name))| SidebarProject {
            id: id.clone(),
            name: name.to_owned(),
            sessions: i + 1,
        })
        .collect()
}

fn app(load: ProjectLoad, size: SizeClass) -> (App, Vec<ProjectId>) {
    let all = ids(3);
    let order = ProjectOrder {
        locale: Locale::En,
        load,
        projects: projects(&all),
        other: Some(4),
        selected: all.first().cloned(),
        reduced_motion: true,
        drag: DragState::default(),
    };
    let app = App {
        brand: BRAND,
        dark: false,
        size,
        order,
        saved: Vec::new(),
        intents: Vec::new(),
    };
    (app, all)
}

const fn drag(app: &mut App) -> &mut DragState {
    &mut app.order.drag
}

fn moved(app: &mut App, from: usize, to: usize) {
    if let Some(order) = app.order.reorder(from, to) {
        app.saved.push(order);
    }
}

fn send(app: &mut App, intent: ProjectOrderIntent) {
    if let Some(order) = app.order.apply(&intent) {
        app.saved.push(order);
    }
    app.intents.push(intent);
}

fn pressed(app: &mut App, index: usize) {
    if let Some(intent) = app.order.open_at(index) {
        send(app, intent);
    }
}

const HOST: ProjectHost<App> = ProjectHost {
    drag,
    moved,
    send,
    pressed,
};

fn view(app: &App, _: &mut Cx<App>) -> El {
    let t = tokens(app.brand, app.dark);
    let mut layer = Vec::new();
    let list = project_list(t, &app.order, app.size, HOST, &mut layer);
    root(list, layer)
}

fn item(id: &ProjectId) -> String {
    format!("project-order-item-{id}")
}

fn names(rt: &mut Runtime<App>) -> Vec<String> {
    crate::views_support::read(rt, |a| {
        a.order.projects.iter().map(|p| p.name.clone()).collect()
    })
}

#[test]
fn sidebar_order_new_projects_join_the_end_and_saved_ones_lead() {
    let all = ids(4);
    let saved = vec![all[2].clone(), all[0].clone()];
    let next = added(&saved, &all).unwrap_or_default();
    assert_eq!(
        next,
        vec![
            all[2].clone(),
            all[0].clone(),
            all[1].clone(),
            all[3].clone()
        ]
    );
    assert_eq!(added(&next, &all), None, "a full order gains nothing");
    let shown = sorted(&saved, projects(&all));
    let order: Vec<ProjectId> = shown.iter().map(|p| p.id.clone()).collect();
    assert_eq!(
        order,
        vec![
            all[2].clone(),
            all[0].clone(),
            all[1].clone(),
            all[3].clone()
        ]
    );
}

#[test]
fn sidebar_order_moves_and_steps_keep_hidden_projects_in_place() {
    let all = ids(4);
    let moved = move_project(&all, &all[0], &all[2], ProjectPlace::After);
    assert_eq!(
        moved,
        Some(vec![
            all[1].clone(),
            all[2].clone(),
            all[0].clone(),
            all[3].clone()
        ])
    );
    assert_eq!(
        move_project(&all, &all[0], &all[0], ProjectPlace::Before),
        None
    );
    assert_eq!(
        move_project(&all, &all[0], &all[1], ProjectPlace::Before),
        None,
        "no move, no save"
    );
}

#[test]
fn sidebar_order_every_state_draws_at_every_size_brand_and_scheme() {
    let loads = [
        ProjectLoad::Loading,
        ProjectLoad::Ready,
        ProjectLoad::Offline,
        ProjectLoad::Refused,
        ProjectLoad::Failed("The service did not answer.".to_owned()),
    ];
    for (brand, dark) in matrix() {
        for (size, window) in sizes() {
            for load in &loads {
                let (mut state, all) = app(load.clone(), size);
                state.brand = brand;
                state.dark = dark;
                let rt = run(state, view, window, dark);
                assert_still(&rt);
                assert_state(&rt, size);
                assert_eq!(find(&rt, PROJECT_LIST_KEY).role, "group");
                assert_eq!(find(&rt, "sidebar-projects-heading").role, "heading");
                match load {
                    ProjectLoad::Loading => {
                        assert_eq!(find(&rt, "projects-loading").role, "status");
                    },
                    ProjectLoad::Ready => {
                        assert!(has(&rt, &item(&all[0])));
                        assert!(has(&rt, "project-other"));
                    },
                    ProjectLoad::Offline => {
                        assert!(has(&rt, "projects-offline"));
                        assert!(has(&rt, &item(&all[0])), "the last read stays");
                    },
                    ProjectLoad::Refused => assert!(has(&rt, "projects-refused")),
                    ProjectLoad::Failed(_) => {
                        assert!(has(&rt, "projects-failed"));
                        assert!(has(&rt, "projects-retry"));
                    },
                }
            }
        }
    }
}

#[test]
fn sidebar_order_an_empty_read_says_so() {
    let (mut state, _) = app(ProjectLoad::Ready, SizeClass::Regular);
    state.order.projects.clear();
    state.order.other = None;
    let rt = run(state, view, REGULAR, false);
    assert!(has(&rt, "projects-empty"));
}

#[test]
fn sidebar_order_rows_are_named_for_a_screen_reader() {
    let (state, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    let rt = run(state, view, REGULAR, false);
    assert_eq!(
        find(&rt, &item(&all[1])).label.as_deref(),
        Some("Mobile, 2 sessions")
    );
    assert_eq!(
        find(&rt, "project-other").label.as_deref(),
        Some("Other sessions, 4 sessions")
    );
    let (mut es, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    es.order.locale = Locale::Es;
    let rt = run(es, view, REGULAR, false);
    assert_eq!(
        find(&rt, &item(&all[1])).label.as_deref(),
        Some("Mobile, 2 sesiones")
    );
}

#[test]
fn sidebar_order_a_drag_shows_the_drop_line_and_saves_the_order() {
    let (state, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    let mut rt = run(state, view, REGULAR, false);
    let first = find(&rt, &item(&all[0])).rect;
    let second = find(&rt, &item(&all[1])).rect;
    let pitch = second[1] - first[1];
    let (x, y) = (first[0] + first[2] / 2.0, first[1] + first[3] / 2.0);
    rt.pointer_down(x, y);
    for i in 1..=8u8 {
        rt.pointer_move(x, (pitch * 2.0).mul_add(f32::from(i) / 8.0, y));
        rt.frame(1.0 / 60.0);
    }
    assert!(
        has(&rt, "project-order-drop"),
        "the drop line shows where it lands"
    );
    rt.pointer_up(x, pitch.mul_add(2.0, y));
    settle(&mut rt);
    assert_eq!(names(&mut rt), ["Mobile", "Billing", "Website"]);
    let saved = crate::views_support::read(&mut rt, |a| a.saved.clone());
    assert_eq!(
        saved,
        vec![vec![all[1].clone(), all[2].clone(), all[0].clone()]]
    );
    assert!(!has(&rt, "project-order-drop"));
}

#[test]
fn sidebar_order_alt_with_an_arrow_moves_the_focused_project() {
    let (state, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    let mut rt = run(state, view, REGULAR, false);
    let target = item(&all[0]);
    for _ in 0..40 {
        if focused(&rt).as_deref() == Some(target.as_str()) {
            break;
        }
        crate::views_support::press(&mut rt, Key::Tab);
    }
    assert_eq!(focused(&rt).as_deref(), Some(target.as_str()));
    let held = Mods {
        alt: true,
        ..Mods::default()
    };
    rt.key(KeyEvent {
        key: Key::Down,
        mods: held,
    });
    settle(&mut rt);
    assert_eq!(names(&mut rt), ["Mobile", "Website", "Billing"]);
}

#[test]
fn sidebar_order_intents_move_by_the_row_they_carry() {
    let (mut state, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    let row = RowRef(all[2].to_string());
    assert_eq!(
        state
            .order
            .apply(&ProjectOrderIntent::MoveFirst(row.clone()))
            .map(|o| o.len()),
        Some(3)
    );
    assert_eq!(state.order.order()[0], all[2]);
    assert_eq!(
        state
            .order
            .apply(&ProjectOrderIntent::MoveEarlier(row.clone())),
        None,
        "the top stays"
    );
    assert!(
        state
            .order
            .apply(&ProjectOrderIntent::MoveLast(row.clone()))
            .is_some()
    );
    assert_eq!(
        state.order.apply(&ProjectOrderIntent::MoveLater(row)),
        None,
        "the end stays"
    );
    assert_eq!(state.order.apply(&ProjectOrderIntent::Retry), None);
}

#[test]
fn sidebar_order_a_press_opens_the_project_and_the_bindings_cover_every_intent() {
    let (state, all) = app(ProjectLoad::Ready, SizeClass::Regular);
    let mut rt = run(state, view, REGULAR, false);
    let (x, y) = rt.find(&format!("project-{}", all[1])).unwrap_or_default();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.0);
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert_eq!(
        sent,
        vec![ProjectOrderIntent::Open(RowRef(all[1].to_string()))]
    );
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        assert_eq!(project_order_bindings(locale).len(), 13);
    }
}

#[test]
fn sidebar_order_a_faint_add_project_row_ends_the_list() {
    use systemprompt_ui_views::components::theme::rune::motion_gate::Run;
    use systemprompt_ui_views::frame::projects::PROJECT_ADD_ROW_KEY;
    let (state, _) = app(ProjectLoad::Ready, SizeClass::Regular);
    let mut rt = run(state, view, REGULAR, false);
    let add = find(&rt, PROJECT_ADD_ROW_KEY);
    let other = find(&rt, "project-other");
    assert!(add.rect[1] > other.rect[1], "the add row comes last");
    assert_eq!(add.label.as_deref(), Some("Add project"));
    let faint = tokens(BRAND, false).kit.c.text_faint;
    assert!(
        rt.elements().iter().any(|e| e.text_color == Some(faint)
            && e.rect[1] >= add.rect[1]
            && e.rect[1] < add.rect[1] + add.rect[3]),
        "the add row reads in the faint ink"
    );
    Run::tap(&mut rt, PROJECT_ADD_ROW_KEY);
    rt.frame(0.0);
    let sent = crate::views_support::read(&mut rt, |a| a.intents.clone());
    assert_eq!(sent, vec![ProjectOrderIntent::Add]);
}
