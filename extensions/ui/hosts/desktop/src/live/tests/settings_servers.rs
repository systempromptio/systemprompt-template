//! Settings' MCP servers: opening the section reads them from the engine,
//! each named as the instance's or the project's with its state, a server
//! whose state changes while the section is open is read again, a read that
//! fails is the section's failure until Try again reads it once more, and
//! the rows offer no action the engine lacks.

use systemprompt_engine::mcp::{ServerStatus, StatusMap};
use systemprompt_engine::run::EngineEvent;
use systemprompt_ui_views::governance::PageLoad;
use systemprompt_ui_views::settings::{
    CatalogSource, ServerState, SettingsIntent, SettingsSection,
};

use super::super::settings::apply;
use super::super::settings_servers::{ServersEffect, ServersEvent, ServersFailure, server_rows};
use super::super::{Effect, Event, LiveApp};
use super::signed_in;

const PROJECT: &str = "/work/acme";

fn statuses(search: ServerStatus) -> StatusMap {
    let mut map = StatusMap::new();
    map.insert("docs".to_owned(), ServerStatus::Connected { tools: 4 });
    map.insert("search".to_owned(), search);
    map
}

fn read(app: &mut LiveApp, map: &StatusMap) {
    let rows = server_rows(map, &["docs".to_owned()]);
    app.on(Event::Servers(ServersEvent::Read {
        project: PROJECT.into(),
        result: Ok(rows),
    }));
}

fn opened() -> LiveApp {
    let mut app = signed_in();
    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::Servers),
    );
    assert_eq!(app.section_load(), Some(PageLoad::Loading));
    assert!(app
        .take_effects()
        .iter()
        .any(|e| matches!(e, Effect::Servers(ServersEffect::Read { project }) if project.as_os_str() == PROJECT)));
    read(&mut app, &statuses(ServerStatus::Connecting));
    app
}

#[test]
fn opening_the_section_lists_each_server_with_its_source_and_state() {
    let app = opened();
    assert_eq!(app.section_load(), None);
    let servers = app.settings_catalog().servers;
    assert_eq!(servers.len(), 2);
    assert_eq!(servers[0].source, CatalogSource::Instance);
    assert_eq!(servers[0].state, ServerState::Connected { tools: 4 });
    assert_eq!(servers[1].source, CatalogSource::Project);
    assert_eq!(servers[1].state, ServerState::Connecting);
}

#[test]
fn a_failure_keeps_only_the_first_line_of_its_cause_and_a_sign_in_is_named() {
    let failed = server_rows(
        &statuses(ServerStatus::Failed {
            error: "spawn npx failed\nat line 2".to_owned(),
        }),
        &[],
    );
    assert_eq!(
        failed[1].state,
        ServerState::Failed {
            cause: "spawn npx failed".to_owned()
        }
    );
    let auth = server_rows(&statuses(ServerStatus::NeedsAuth), &[]);
    assert_eq!(auth[1].state, ServerState::NeedsSignIn);
}

#[test]
fn a_state_change_while_the_section_is_open_reads_the_servers_again() {
    let mut app = opened();
    app.on(Event::Engine(vec![EngineEvent::McpChanged {
        directory: PROJECT.into(),
    }]));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Servers(ServersEffect::Read { .. })))
    );
    read(&mut app, &statuses(ServerStatus::Connected { tools: 2 }));
    assert_eq!(
        app.settings_catalog().servers[1].state,
        ServerState::Connected { tools: 2 }
    );

    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::About),
    );
    app.take_effects();
    app.on(Event::Engine(vec![EngineEvent::McpChanged {
        directory: PROJECT.into(),
    }]));
    assert!(
        !app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Servers(_))),
        "another section reads nothing"
    );
    app.on(Event::Engine(vec![EngineEvent::McpChanged {
        directory: "/work/other".into(),
    }]));
    assert_eq!(app.take_effects().len(), 0);
}

#[test]
fn a_read_that_fails_is_the_sections_failure_until_try_again_reads_again() {
    let mut app = signed_in();
    apply(
        &mut app,
        SettingsIntent::OpenSection(SettingsSection::Servers),
    );
    app.take_effects();
    let failure = ServersFailure::Unread(PROJECT.to_owned());
    app.on(Event::Servers(ServersEvent::Read {
        project: PROJECT.into(),
        result: Err(failure.clone()),
    }));
    assert_eq!(
        app.section_load(),
        Some(PageLoad::Failed {
            cause: failure.to_string()
        })
    );
    apply(&mut app, SettingsIntent::RetryLoad);
    assert_eq!(app.section_load(), Some(PageLoad::Loading));
    assert!(
        app.take_effects()
            .iter()
            .any(|e| matches!(e, Effect::Servers(ServersEffect::Read { .. })))
    );
}

#[test]
fn a_read_for_another_project_is_dropped() {
    let mut app = opened();
    let rows = server_rows(&StatusMap::new(), &[]);
    app.on(Event::Servers(ServersEvent::Read {
        project: "/work/other".into(),
        result: Ok(rows),
    }));
    assert_eq!(app.settings_catalog().servers.len(), 2);
}
