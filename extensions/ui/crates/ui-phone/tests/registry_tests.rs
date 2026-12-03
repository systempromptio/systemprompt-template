// The destination registry against the shell: every route of the stack has
// one line, every line is a route the stack has, sign-in and the pushed
// details have no drawer entry, and each drawer entry's label is the label
// the drawer draws for it.

use std::collections::{BTreeSet, HashSet};

use systemprompt_identifiers::{CallId, ScheduledJobId};
use systemprompt_ui_phone::registry::{self, DRAWER, NO_ENTRY};
use systemprompt_ui_phone::view::TOGGLE_KEY;
use systemprompt_ui_phone::{Destination, Screen, parse_route};

use crate::support::{COMPACT, context, find, run, settle, signed_in, tap};

fn every_screen() -> Vec<Screen> {
    vec![
        Screen::SignIn,
        Screen::Home,
        Screen::Approvals,
        Screen::Approval(CallId::new("a1")),
        Screen::Runs,
        Screen::Run(context(1)),
        Screen::StartRun,
        Screen::Schedules,
        Screen::NewSchedule,
        Screen::Schedule(ScheduledJobId::new("s1")),
        Screen::Chat,
        Screen::Inbox,
        Screen::Notice("n1".to_owned()),
        Screen::Governance,
        Screen::Decision("d1".to_owned()),
        Screen::Brain,
        Screen::Fact("f1".to_owned()),
        Screen::Documents,
        Screen::Document("d1".to_owned()),
        Screen::Preferences,
        Screen::Remote,
    ]
}

#[test]
fn every_line_is_an_entry_with_a_route_a_label_and_its_screens() {
    assert_eq!(
        registry::malformed(),
        0,
        "every line has three tab-separated fields"
    );
    let mut seen = BTreeSet::new();
    for entry in registry::entries() {
        assert!(seen.insert(entry.route), "{} is listed twice", entry.route);
        assert!(
            !entry.route.is_empty()
                && entry
                    .route
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c == '_'),
            "{} is not [a-z_]+",
            entry.route
        );
        assert!(!entry.label.is_empty(), "{} has no label", entry.route);
        let screens = entry.screens().count();
        if entry.route == DRAWER {
            assert_eq!(screens, 0, "the drawer line draws no screen");
        } else {
            assert!(screens > 0, "{} draws no screen", entry.route);
        }
    }
    assert!(
        registry::entry(DRAWER).is_some(),
        "the drawer line is there"
    );
}

#[test]
fn the_registry_names_exactly_the_routes_of_the_stack() {
    let mut routes = BTreeSet::new();
    for screen in every_screen() {
        assert!(
            registry::of_screen(&screen).is_some(),
            "{screen:?} has no line"
        );
        routes.insert(registry::route(&screen));
    }
    let lines: BTreeSet<&str> = registry::entries()
        .map(|entry| entry.route)
        .filter(|route| *route != DRAWER)
        .collect();
    assert_eq!(lines, routes, "the lines and the stack's routes agree");
}

#[test]
fn every_drawer_root_opens_by_its_registered_route() {
    let roots = Destination::ALL
        .into_iter()
        .map(Destination::screen)
        .chain([Screen::Home, Screen::Remote]);
    for screen in roots {
        assert_eq!(
            parse_route(registry::route(&screen)),
            Some((screen.clone(), None)),
            "{screen:?}"
        );
    }
}

#[test]
fn only_a_screen_the_drawer_opens_has_a_drawer_label() {
    let roots: HashSet<Screen> = Destination::ALL
        .into_iter()
        .map(Destination::screen)
        .chain([Screen::Home, Screen::Remote])
        .collect();
    for screen in every_screen() {
        let label = registry::of_screen(&screen).map(|entry| entry.label);
        if roots.contains(&screen) {
            assert_ne!(label, Some(NO_ENTRY), "{screen:?} is in the drawer");
        } else {
            assert_eq!(label, Some(NO_ENTRY), "{screen:?} is not in the drawer");
        }
    }
}

#[test]
fn the_drawer_draws_each_entry_with_its_registered_label() {
    let (state, _) = signed_in(COMPACT);
    let mut rt = run(state, COMPACT, false);
    assert_eq!(
        find(&rt, TOGGLE_KEY).label.as_deref(),
        registry::entry(DRAWER).map(|entry| entry.label)
    );
    tap(&mut rt, TOGGLE_KEY);
    settle(&mut rt);
    for destination in Destination::ALL {
        assert_eq!(
            find(&rt, destination.key()).label.as_deref(),
            registry::of_destination(destination).map(|entry| entry.label),
            "{}",
            destination.key()
        );
    }
    assert_eq!(
        find(&rt, "new-chat").label.as_deref(),
        registry::of_screen(&Screen::Home).map(|entry| entry.label),
        "home is the new chat"
    );
}

#[test]
fn the_chat_route_names_the_agent_picker_over_home() {
    assert_eq!(
        parse_route(registry::route(&Screen::Chat)),
        Some((Screen::Home, Some(Screen::Chat)))
    );
    assert_eq!(parse_route("chat/anything"), None);
}
