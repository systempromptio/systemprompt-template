// The Members destination drawn from a plain model: each state says itself
// in place of the rows, a row hands the host Message and the selection, the
// group bar starts a group only with a selection, Compact is one column, and
// every intent has its palette entry in every language.

use systemprompt_ui_views::business::{
    GroupDraft, GroupProblem, MemberKind, MemberRow, MembersEdits, MembersHost, MembersIntent,
    MembersLoad, MembersModel, members_bindings_in, members_page,
};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::frame::work::Place;
use systemprompt_ui_views::transcript::{Reach, RowRef};

use crate::views_support::{BRAND, REGULAR, assert_state, find, has, run, settle, sizes, tokens};

struct App {
    model: MembersModel,
    search: TextEdit,
    name: TextEdit,
    intents: Vec<MembersIntent>,
    class: SizeClass,
    dark: bool,
}

fn send(app: &mut App, intent: MembersIntent) {
    app.intents.push(intent);
}

const fn search(app: &mut App) -> &mut TextEdit {
    &mut app.search
}

const fn group_name(app: &mut App) -> &mut TextEdit {
    &mut app.name
}

fn view(app: &App, _: &mut Cx<App>) -> El {
    let host = MembersHost {
        send,
        search,
        group_name,
    };
    let edits = MembersEdits {
        search: &app.search,
        group: &app.name,
    };
    members_page(tokens(BRAND, app.dark), &app.model, edits, host, app.class)
}

fn app_at(model: MembersModel, (class, dims): (SizeClass, (f32, f32)), dark: bool) -> Runtime<App> {
    run(
        App {
            model,
            search: TextEdit::default(),
            name: TextEdit::default(),
            intents: Vec::new(),
            class,
            dark,
        },
        view,
        dims,
        dark,
    )
}

fn app(model: MembersModel) -> Runtime<App> {
    app_at(model, (SizeClass::Regular, REGULAR), false)
}

fn click(rt: &mut Runtime<App>, key: &str) {
    let (x, y) = rt
        .find(key)
        .unwrap_or_else(|| panic!("{key} is not laid out"));
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    settle(rt);
}

fn member(id: &str, name: &str, kind: MemberKind, selected: bool) -> MemberRow {
    MemberRow {
        id: RowRef(id.to_owned()),
        name: name.to_owned(),
        handle: format!("@{id}"),
        kind,
        selected,
    }
}

fn ready(chosen: u32) -> MembersModel {
    MembersModel {
        place: Place::Pane,
        load: MembersLoad::Ready,
        members: vec![
            member("u1", "Ana", MemberKind::Person, chosen > 0),
            member("u2", "Ben", MemberKind::Person, chosen > 1),
            member("u3", "Visitor", MemberKind::Anonymous, false),
        ],
        group: GroupDraft {
            chosen,
            ..GroupDraft::default()
        },
        ..MembersModel::default()
    }
}

fn state(load: MembersLoad) -> MembersModel {
    MembersModel {
        load,
        ..MembersModel::default()
    }
}

#[test]
fn each_state_says_itself_in_place_of_the_rows() {
    for (load, key) in [
        (MembersLoad::Loading, "members-loading"),
        (MembersLoad::Empty, "members-empty"),
        (MembersLoad::Denied, "members-denied"),
        (MembersLoad::Offline, "members-offline"),
        (
            MembersLoad::Failed {
                cause: "no answer".to_owned(),
            },
            "members-failed-read",
        ),
    ] {
        let rt = app(state(load));
        assert!(has(&rt, key), "{key}");
        assert!(!has(&rt, "member-u1"));
    }
}

#[test]
fn the_denied_page_names_the_account_and_offers_no_retry() {
    let rt = app(state(MembersLoad::Denied));
    assert!(
        find(&rt, "members-denied")
            .label
            .is_some_and(|l| l.contains("cannot see the members"))
    );
    assert!(!has(&rt, "members-offline-retry") && !has(&rt, "members-retry"));
}

#[test]
fn an_offline_or_failed_read_hands_the_host_a_retry() {
    let mut rt = app(state(MembersLoad::Offline));
    click(&mut rt, "members-offline-retry");
    let failed = MembersLoad::Failed {
        cause: "no answer".to_owned(),
    };
    let mut again = app(state(failed));
    click(&mut again, "members-retry");
    assert_eq!(rt.state.intents, [MembersIntent::Retry]);
    assert_eq!(again.state.intents, [MembersIntent::Retry]);
}

#[test]
fn the_empty_directory_is_said_in_each_language() {
    let want = [
        (Locale::En, "No members match."),
        (Locale::Es, "Ningún miembro coincide."),
        (Locale::Fr, "Aucun membre ne correspond."),
        (Locale::Nl, "Geen leden gevonden."),
    ];
    for (locale, empty) in want {
        let model = MembersModel {
            locale,
            load: MembersLoad::Empty,
            ..MembersModel::default()
        };
        assert_eq!(
            find(&app(model), "members-empty").label.as_deref(),
            Some(empty)
        );
    }
}

#[test]
fn a_member_row_shows_the_kind_as_a_quiet_label_and_hands_the_host_message() {
    let mut rt = app(ready(0));
    assert_eq!(find(&rt, "member-u1-kind").label.as_deref(), Some("Person"));
    assert_eq!(find(&rt, "member-u3-kind").label.as_deref(), Some("Guest"));
    click(&mut rt, "member-message-u2");
    assert_eq!(
        rt.state.intents,
        [MembersIntent::Message(RowRef("u2".to_owned()))]
    );
    assert!(
        find(&rt, "member-message-u2")
            .label
            .is_some_and(|l| l == "Message Ben")
    );
}

#[test]
fn a_dm_being_opened_holds_the_other_message_buttons() {
    let mut model = ready(0);
    model.opening = Some(RowRef("u1".to_owned()));
    let mut rt = app(model);
    click(&mut rt, "member-message-u2");
    assert!(rt.state.intents.is_empty(), "a second open waits");
}

#[test]
fn the_selection_toggles_and_starts_a_group_only_when_something_is_chosen() {
    let mut idle = app(ready(0));
    assert!(!has(&idle, "members-group"));
    click(&mut idle, "member-u1-select");
    assert_eq!(
        idle.state.intents,
        [MembersIntent::ToggleSelect(RowRef("u1".to_owned()))]
    );
    let mut rt = app(ready(2));
    assert!(find(&rt, "members-group").label.is_some());
    click(&mut rt, "members-clear");
    click(&mut rt, "members-start-group");
    assert_eq!(
        rt.state.intents,
        [MembersIntent::ClearSelection, MembersIntent::CreateGroup]
    );
}

#[test]
fn a_group_that_cannot_start_says_why() {
    for (problem, words) in [
        (GroupProblem::BadName, "1 to 40"),
        (GroupProblem::NeedsMore, "at least two"),
    ] {
        let mut model = ready(1);
        model.group.problem = Some(problem);
        let rt = app(model);
        assert!(
            find(&rt, "members-group-problem")
                .label
                .is_some_and(|l| l.contains(words))
        );
    }
}

#[test]
fn search_refresh_and_load_more_reach_the_host() {
    let mut model = ready(0);
    model.more = true;
    let mut rt = app(model);
    for key in ["members-search-go", "members-refresh", "members-more"] {
        click(&mut rt, key);
    }
    assert_eq!(
        rt.state.intents,
        [
            MembersIntent::Search,
            MembersIntent::Refresh,
            MembersIntent::LoadMore
        ]
    );
}

#[test]
fn a_quiet_failure_stays_above_the_rows() {
    let mut model = ready(0);
    model.failed = Some("not allowed".to_owned());
    let rt = app(model);
    assert!(has(&rt, "member-u1"));
    assert!(
        find(&rt, "members-failed")
            .label
            .is_some_and(|l| l.contains("not allowed"))
    );
}

#[test]
fn compact_is_one_column() {
    let (class, dims) = sizes()[0];
    let rt = app_at(ready(2), (class, dims), false);
    let places: Vec<(f32, f32)> = ["member-u1", "member-u2", "member-u3"]
        .into_iter()
        .map(|key| {
            rt.find(key)
                .unwrap_or_else(|| panic!("{key} is not laid out"))
        })
        .collect();
    for pair in places.windows(2) {
        assert!((pair[0].0 - pair[1].0).abs() < 1.0, "rows share one column");
        assert!(pair[1].1 > pair[0].1, "each row sits below the last");
    }
    assert!(places[0].0 < dims.0, "the column fits the width");
}

#[test]
fn every_state_passes_the_checks_at_each_size_in_both_schemes() {
    for (class, dims) in sizes() {
        for dark in [false, true] {
            for model in [
                ready(2),
                state(MembersLoad::Loading),
                state(MembersLoad::Empty),
                state(MembersLoad::Denied),
                state(MembersLoad::Offline),
            ] {
                assert_state(&app_at(model, (class, dims), dark), class);
            }
        }
    }
}

#[test]
fn every_intent_has_a_palette_entry_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let row = Some(RowRef("u1".to_owned()));
        let made: Vec<MembersIntent> = members_bindings_in(locale)
            .iter()
            .inspect(|b| assert!(matches!(b.reach, Reach::Palette(title) if !title.is_empty())))
            .filter_map(|b| b.intent(row.clone()))
            .collect();
        assert_eq!(made.len(), 8);
        assert!(made.contains(&MembersIntent::Message(RowRef("u1".to_owned()))));
        assert!(made.contains(&MembersIntent::ToggleSelect(RowRef("u1".to_owned()))));
    }
}
