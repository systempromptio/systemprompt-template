// The MCP servers and the agents and skills sections at Compact and
// Regular: each server with its source and state (a failure's cause on its
// own line), the agents as a choice of the default with its save in flight
// and refused, the subagents and the skills, and each list's muted empty
// line.

use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::settings::{SaveState, ServerState, SettingsCatalog, SettingsSection};

use crate::settings_host::{SettingsApp, view};
use crate::views_support::{BRAND, COMPACT, REGULAR, assert_state, assert_still, find, has, run};

const SIZES: [(SizeClass, (f32, f32)); 2] =
    [(SizeClass::Compact, COMPACT), (SizeClass::Regular, REGULAR)];

fn opened(size: SizeClass, section: SettingsSection) -> SettingsApp {
    let mut app = SettingsApp::new(BRAND, false, size);
    app.section = Some(section);
    app
}

#[test]
fn every_server_reads_its_name_source_and_state() {
    for (size, window) in SIZES {
        let rt = run(opened(size, SettingsSection::Servers), view, window, false);
        assert_still(&rt);
        assert_state(&rt, size);
        assert_eq!(find(&rt, "servers").role, "list");
        let docs = find(&rt, "server-docs");
        assert_eq!(docs.role, "listitem");
        assert_eq!(
            docs.label.as_deref(),
            Some("docs, Instance, Connected, 4 tools")
        );
        assert_eq!(
            find(&rt, "server-tickets").label.as_deref(),
            Some("tickets, Instance, Needs sign-in")
        );
        assert_eq!(
            find(&rt, "server-local").label.as_deref(),
            Some("local, Project, Could not start: the command npx was not found")
        );
        assert!(
            has(&rt, "server-local-cause"),
            "a failure says its cause on one line"
        );
        assert!(!has(&rt, "server-docs-cause"));
        let name = find(&rt, "server-local-name").rect;
        let cause = find(&rt, "server-local-cause").rect;
        assert!(
            (cause[0] - name[0]).abs() < 0.5 && cause[1] >= name[1] + name[3],
            "the cause hangs under the name, on its leading edge"
        );
        assert_eq!(
            find(&rt, "server-search-state").label.as_deref(),
            Some("Connecting")
        );
    }
}

#[test]
fn a_server_whose_state_changes_is_drawn_in_its_new_state() {
    for (size, window) in SIZES {
        let mut app = opened(size, SettingsSection::Servers);
        app.catalog.servers[3].state = ServerState::Connected { tools: 1 };
        let rt = run(app, view, window, false);
        assert_eq!(
            find(&rt, "server-search").label.as_deref(),
            Some("search, Project, Connected, 1 tool")
        );
    }
}

#[test]
fn no_servers_is_one_muted_line() {
    for (size, window) in SIZES {
        let mut app = opened(size, SettingsSection::Servers);
        app.catalog = SettingsCatalog::default();
        let rt = run(app, view, window, false);
        assert_eq!(find(&rt, "servers-empty").role, "status");
        assert!(!has(&rt, "servers"));
    }
}

#[test]
fn the_leading_agents_are_a_choice_of_the_default_with_subagents_and_skills_below() {
    for (size, window) in SIZES {
        let rt = run(opened(size, SettingsSection::Agents), view, window, false);
        assert_still(&rt);
        assert_state(&rt, size);
        assert_eq!(find(&rt, "agents").role, "radiogroup");
        let build = find(&rt, "agent-build");
        assert_eq!(build.role, "radio");
        assert_eq!(
            build.label.as_deref(),
            Some("build, Built in, The build agent")
        );
        assert_eq!(find(&rt, "agent-reviewer").role, "radio");
        assert_eq!(find(&rt, "subagents").role, "list");
        assert_eq!(find(&rt, "agent-explore").role, "listitem");
        assert_eq!(
            find(&rt, "skill-release").label.as_deref(),
            Some("release, Instance, Cut a release the way this team does")
        );
    }
}

#[test]
fn choosing_the_default_agent_shows_its_save_and_a_refusal_says_why() {
    for (size, window) in SIZES {
        let mut app = opened(size, SettingsSection::Agents);
        app.saves.set("default-agent", SaveState::Saving);
        let rt = run(app, view, window, false);
        assert_eq!(find(&rt, "default-agent-saving").role, "status");

        let mut app = opened(size, SettingsSection::Agents);
        app.saves.set(
            "default-agent",
            SaveState::Refused {
                cause: "the settings file could not be written".to_owned(),
            },
        );
        let rt = run(app, view, window, false);
        assert!(has(&rt, "default-agent-refused"));
        assert!(!has(&rt, "default-agent-saving"));
    }
}

#[test]
fn no_agents_and_no_skills_are_muted_lines() {
    for (size, window) in SIZES {
        let mut app = opened(size, SettingsSection::Agents);
        app.catalog = SettingsCatalog::default();
        let rt = run(app, view, window, false);
        assert_eq!(find(&rt, "agents-empty").role, "status");
        assert_eq!(find(&rt, "skills-empty").role, "status");
        assert!(!has(&rt, "subagents"));
    }
}
