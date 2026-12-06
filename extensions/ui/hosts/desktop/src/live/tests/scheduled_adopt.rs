//! The hand-over of the routines this device kept before it was attached:
//! the first sync pass with an account registers each one with the instance
//! once, a second pass sends nothing more, and the page lists each routine
//! once (`DynWork`'s server-plugin routines service test, "the hand-over").

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Mutex;

use systemprompt_routines::model::{
    DeviceId, OpenFields, RoutineDefinition, RoutineId, RoutineInstructions, SyncAccountId,
};
use systemprompt_routines::store::{
    ChangesPage, LocalEdit, PutRoutineBody, RemoteRow, StoredRoutines, SyncAnswer, SyncCall,
    SyncDevice, SyncExchange, SyncPass, SyncReport, apply_edit, sync_pass,
};
use systemprompt_ui_views::frame::FrameIntent;
use tokio::runtime::Builder;

use super::super::scheduled::{ID, ScheduledEvent};
use super::super::{Event, intents};
use super::signed_in;

const NOW: i64 = 1_767_225_600_000;
const UPDATED: &str = "2026-01-01T00:00:00.000Z";

#[derive(Default)]
struct Instance {
    rows: Mutex<BTreeMap<String, RemoteRow>>,
    puts: Mutex<Vec<String>>,
}

const fn answer(status: u16, body: Vec<u8>) -> SyncAnswer {
    SyncAnswer { status, body }
}

impl Instance {
    fn changes(&self) -> Option<SyncAnswer> {
        let page = {
            let rows = self.rows.lock().ok()?;
            ChangesPage {
                routines: rows.values().cloned().collect(),
                cursor: format!("c{}", rows.len()),
                more: false,
            }
        };
        Some(answer(200, serde_json::to_vec(&page).ok()?))
    }

    fn put(&self, call: &SyncCall) -> Option<SyncAnswer> {
        let id = call.path.strip_prefix("/routines/")?.to_owned();
        let body: PutRoutineBody = serde_json::from_slice(call.body.as_deref()?).ok()?;
        let mut rows = self.rows.lock().ok()?;
        let revision = rows.get(&id).map_or(1, |row| row.revision + 1);
        let row = RemoteRow {
            id: RoutineId::try_new(id.clone()).ok()?,
            revision,
            owner_device: Some(body.owner_device.to_string()),
            owner_name: Some(body.owner_name),
            definition: serde_json::to_value(&body.definition).ok(),
            deleted: false,
            updated_at: UPDATED.to_owned(),
        };
        rows.insert(id.clone(), row.clone());
        drop(rows);
        self.puts.lock().ok()?.push(id);
        Some(answer(200, serde_json::to_vec(&row).ok()?))
    }

    fn puts(&self) -> Vec<String> {
        self.puts.lock().map(|p| p.clone()).unwrap_or_default()
    }
}

impl SyncExchange for Instance {
    fn exchange<'life0, 'async_trait>(
        &'life0 self,
        call: SyncCall,
    ) -> Pin<Box<dyn Future<Output = Option<SyncAnswer>> + Send + 'async_trait>>
    where
        'life0: 'async_trait,
        Self: 'async_trait,
    {
        let answered = match call.method {
            "GET" => self.changes(),
            "PUT" => self.put(&call),
            _ => Some(answer(404, Vec::new())),
        };
        Box::pin(async move { answered })
    }
}

fn definition(name: &str) -> RoutineDefinition {
    RoutineDefinition {
        name: name.to_owned(),
        instructions: RoutineInstructions::Prompt {
            text: "Summarise the inbox".to_owned(),
        },
        agent: None,
        model: None,
        schedule: None,
        enabled: true,
        options: BTreeMap::new(),
        template: None,
        once: None,
        event: None,
        check: None,
        retry: None,
        extra: OpenFields::new(),
    }
}

fn kept_before_attach() -> StoredRoutines {
    let mut store = StoredRoutines::default();
    for (key, name) in [
        ("rtn_morning", "Morning brief"),
        ("rtn_weekly", "Weekly report"),
    ] {
        let id = RoutineId::try_new(key).unwrap_or_else(|e| panic!("{e}"));
        let edit = LocalEdit::Create {
            id,
            definition: definition(name),
        };
        apply_edit(&mut store, edit, NOW, None).unwrap_or_else(|e| panic!("{e}"));
    }
    store
}

fn attach(store: &mut StoredRoutines, instance: &Instance) -> SyncReport {
    let account = SyncAccountId::try_new("acct-1").unwrap_or_else(|e| panic!("{e}"));
    let device = SyncDevice {
        id: DeviceId::try_new("device-1").unwrap_or_else(|e| panic!("{e}")),
        name: "Desk".to_owned(),
    };
    let mut pass = SyncPass {
        state: store,
        account,
        device,
        now: NOW,
    };
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap_or_else(|e| panic!("{e}"));
    runtime
        .block_on(sync_pass(&mut pass, instance))
        .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn the_first_attach_registers_each_kept_routine_once() {
    let instance = Instance::default();
    let mut store = kept_before_attach();
    let report = attach(&mut store, &instance);
    assert!(!report.offline);
    let mut puts = instance.puts();
    puts.sort();
    assert_eq!(puts, ["rtn_morning", "rtn_weekly"]);
    assert!(store.outbox().is_empty(), "{:?}", store.outbox());
    for kept in &store.routines {
        assert_eq!(kept.revision, Some(1), "{}", kept.id);
        assert_eq!(
            kept.account.as_ref().map(SyncAccountId::as_str),
            Some("acct-1")
        );
    }
}

#[test]
fn a_second_attach_keeps_what_was_adopted_and_sends_nothing() {
    let instance = Instance::default();
    let mut store = kept_before_attach();
    attach(&mut store, &instance);
    let again = attach(&mut store, &instance);
    assert_eq!(again.sent, 0);
    assert_eq!(instance.puts().len(), 2);
    assert_eq!(store.routines.len(), 2);
    assert_eq!(instance.rows.lock().map(|r| r.len()).unwrap_or_default(), 2);
}

#[test]
fn the_page_lists_each_adopted_routine_once() {
    let instance = Instance::default();
    let mut store = kept_before_attach();
    attach(&mut store, &instance);
    attach(&mut store, &instance);
    let mut app = signed_in();
    intents::frame(&mut app, FrameIntent::OpenDestination(ID.to_owned()));
    drop(app.take_effects());
    app.on(Event::Scheduled(ScheduledEvent::Read(Box::new(store))));
    let mut names: Vec<String> = app.scheduled.shown().into_iter().map(|r| r.name).collect();
    names.sort();
    assert_eq!(names, ["Morning brief", "Weekly report"]);
}
