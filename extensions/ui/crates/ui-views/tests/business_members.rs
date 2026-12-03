// The Members destination drawn from a plain model: each state says itself
// in place of the rows, a row hands the host Message and the selection, the
// group bar starts a group only with a selection, Compact is one column, and
// every intent has its palette entry in every language.

use systemprompt_ui_views::business::{
    DirectoryRow, GroupDraft, MembersEdits, MembersHost, MembersIntent, MembersLoad, MembersModel,
    PartyKind, members_bindings_in, members_page,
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

fn member(id: &str, name: &str, kind: PartyKind, selected: bool) -> DirectoryRow {
    DirectoryRow {
        id: RowRef(format!("user:{id}")),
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
        people: vec![
            member("u1", "Ana", PartyKind::Person, chosen > 0),
            member("u2", "Ben", PartyKind::Person, chosen > 1),
        ],
        agents: vec![DirectoryRow {
            id: RowRef("agent:scribe".to_owned()),
            name: "Scribe".to_owned(),
            handle: "scribe".to_owned(),
            kind: PartyKind::Agent,
            selected: false,
        }],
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
        assert!(!has(&rt, "member-user:u1"));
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
fn no_people_no_agents_and_no_match_are_three_different_lines_in_each_language() {
    let want = [
        (
            Locale::En,
            "No other people on this instance yet.",
            "No agents you can message yet.",
            "No members match.",
        ),
        (
            Locale::Es,
            "Todavía no hay otras personas en esta instancia.",
            "Todavía no hay agentes a los que puedas escribir.",
            "Ningún miembro coincide.",
        ),
        (
            Locale::Fr,
            "Personne d'autre n'est encore sur cette instance.",
            "Aucun agent à qui écrire pour le moment.",
            "Aucun membre ne correspond.",
        ),
        (
            Locale::Nl,
            "Nog geen andere mensen op deze instance.",
            "Nog geen agents om een bericht te sturen.",
            "Geen leden gevonden.",
        ),
    ];
    for (locale, no_people, no_agents, no_match) in want {
        let bare = MembersModel { locale, ..ready(0) };
        let none = MembersModel {
            people: Vec::new(),
            agents: Vec::new(),
            ..bare.clone()
        };
        let rt = app(none.clone());
        assert_eq!(
            find(&rt, "members-people-empty").label.as_deref(),
            Some(no_people)
        );
        assert_eq!(
            find(&rt, "members-agents-empty").label.as_deref(),
            Some(no_agents)
        );
        let searched = MembersModel {
            searching: true,
            ..none
        };
        let rt = app(searched);
        for key in ["members-people-empty", "members-agents-empty"] {
            assert_eq!(find(&rt, key).label.as_deref(), Some(no_match));
        }
    }
}

#[test]
fn a_search_with_no_match_keeps_the_group_bar_while_a_selection_is_held() {
    let model = MembersModel {
        people: Vec::new(),
        agents: Vec::new(),
        searching: true,
        ..ready(2)
    };
    let rt = app(model);
    assert!(has(&rt, "members-group") && has(&rt, "members-start-group"));
    assert!(has(&rt, "members-people-empty") && has(&rt, "members-agents-empty"));
}

#[test]
fn people_and_agents_are_two_labelled_groups_and_only_agents_wear_the_badge() {
    let rt = app(ready(0));
    assert!(has(&rt, "members-people-title") && has(&rt, "members-agents-title"));
    assert!(has(&rt, "member-user:u1") && has(&rt, "member-agent:scribe"));
    assert!(has(&rt, "member-agent:scribe-agent"));
    assert!(!has(&rt, "member-user:u1-agent"));
}

#[test]
fn a_group_with_no_rows_says_so_in_its_own_place() {
    let mut model = ready(0);
    model.agents.clear();
    let rt = app(model);
    assert!(has(&rt, "members-agents-empty") && !has(&rt, "members-people-empty"));
}

#[test]
fn a_row_hands_the_host_message_and_names_the_member_on_the_button() {
    let mut rt = app(ready(0));
    click(&mut rt, "member-message-user:u2");
    click(&mut rt, "member-message-agent:scribe");
    assert_eq!(
        rt.state.intents,
        [
            MembersIntent::Message(RowRef("user:u2".to_owned())),
            MembersIntent::Message(RowRef("agent:scribe".to_owned()))
        ]
    );
    assert_eq!(
        find(&rt, "member-message-user:u2").label.as_deref(),
        Some("Message Ben")
    );
}

#[test]
fn a_dm_being_opened_holds_the_other_message_buttons() {
    let mut model = ready(0);
    model.opening = Some(RowRef("user:u1".to_owned()));
    let mut rt = app(model);
    click(&mut rt, "member-message-user:u2");
    assert!(rt.state.intents.is_empty(), "a second open waits");
}

#[test]
fn the_selection_toggles_and_starts_a_group_only_when_something_is_chosen() {
    let mut idle = app(ready(0));
    assert!(!has(&idle, "members-group"));
    click(&mut idle, "member-user:u1-select");
    assert_eq!(
        idle.state.intents,
        [MembersIntent::ToggleSelect(RowRef("user:u1".to_owned()))]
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
fn a_group_name_the_server_would_refuse_says_why() {
    let mut model = ready(1);
    model.group.bad_name = true;
    let rt = app(model);
    assert!(
        find(&rt, "members-group-problem")
            .label
            .is_some_and(|l| l.contains("1 to 40"))
    );
}

#[test]
fn refresh_reaches_the_host() {
    let mut rt = app(ready(0));
    click(&mut rt, "members-refresh");
    assert_eq!(rt.state.intents, [MembersIntent::Refresh]);
}

#[test]
fn compact_is_one_column() {
    let (class, dims) = sizes()[0];
    let rt = app_at(ready(2), (class, dims), false);
    let places: Vec<(f32, f32)> = ["member-user:u1", "member-user:u2", "member-agent:scribe"]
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
                state(MembersLoad::Denied),
                state(MembersLoad::Offline),
            ] {
                assert_state(&app_at(model, (class, dims), dark), class);
            }
        }
    }
}

#[test]
fn every_intent_is_on_a_key_or_in_the_palette_in_every_language() {
    for locale in [Locale::En, Locale::Es, Locale::Fr, Locale::Nl] {
        let row = Some(RowRef("user:u1".to_owned()));
        let made: Vec<MembersIntent> = members_bindings_in(locale)
            .iter()
            .inspect(|b| {
                assert!(
                    !matches!(b.reach, Reach::Palette(title) if title.is_empty()),
                    "a palette entry is named"
                );
            })
            .filter_map(|b| b.intent(row.clone()))
            .collect();
        assert!(made.contains(&MembersIntent::Message(RowRef("user:u1".to_owned()))));
        assert!(made.contains(&MembersIntent::ToggleSelect(RowRef("user:u1".to_owned()))));
        assert!(made.contains(&MembersIntent::Refresh));
        assert!(made.contains(&MembersIntent::CreateGroup));
    }
}
