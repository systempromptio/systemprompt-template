//! The runs between the shared library and the phone shell: the run list
//! and the schedules watched (and read once) while the session admits runs,
//! the one run the shell asks for held and watched under the generation it
//! was asked with, and the Runs and Schedules destinations' asks carried
//! out on the library's runtime. A prompt and a steer are never logged.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::SystemTime;

use systemprompt_mobile_app::core::{
    AgentName, ContextId, FeatureWatch, MobileError, RepositoryCheckout, RunDetail,
    RunDetailListener, RunDetailSnapshot, RunFilter, RunList, RunListListener, RunListSnapshot,
    RunSchedules, RunSchedulesListener, RunSchedulesSnapshot, Runs, StartRemoteSessionRequest,
    WorkspaceSource, runtime,
};
use systemprompt_mobile_app::phone as bridge;
use systemprompt_ui_views::components::theme::rune::AppHandle;
use systemprompt_ui_views::phone::runs::RunsAsk;
use systemprompt_ui_views::phone::{PhoneShell, runs_flow};

use crate::schedules_feed::call_schedules;

struct Slice {
    handle: AppHandle<PhoneShell>,
    runs: Arc<Runs>,
    list: Arc<RunList>,
    schedules: Arc<RunSchedules>,
    watches: Vec<Arc<FeatureWatch>>,
}

struct Held {
    generation: u64,
    run: Arc<RunDetail>,
    watch: Option<Arc<FeatureWatch>>,
}

static SLICE: Mutex<Option<Slice>> = Mutex::new(None);
static HELD: Mutex<Option<Held>> = Mutex::new(None);

fn release() {
    let held = HELD.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(watch) = held.and_then(|h| h.watch) {
        watch.cancel();
    }
}

pub fn stop_runs() {
    release();
    let slice = SLICE.lock().unwrap_or_else(PoisonError::into_inner).take();
    for watch in slice.into_iter().flat_map(|s| s.watches) {
        watch.cancel();
    }
}

fn keep(watch: Arc<FeatureWatch>) {
    match SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_mut()
    {
        Some(slice) => slice.watches.push(watch),
        None => watch.cancel(),
    }
}

/// Watches the run list and the schedules while the session admits runs,
/// and reads each once; drops them, and the held run, when not.
pub fn follow_runs(handle: &AppHandle<PhoneShell>, admitted: bool) {
    if !admitted {
        stop_runs();
        return;
    }
    if SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some()
    {
        return;
    }
    let (Some(app), Ok(rt)) = (bridge::app(), runtime::runtime()) else {
        return;
    };
    let opened = app
        .runs()
        .and_then(|runs| Ok((runs.list()?, runs.schedules()?, runs)));
    let (list, schedules, runs) = match opened {
        Ok(opened) => opened,
        Err(error) => {
            eprintln!("systemprompt-ui: the runs could not be opened: {error}");
            return;
        },
    };
    *SLICE.lock().unwrap_or_else(PoisonError::into_inner) = Some(Slice {
        handle: handle.clone(),
        runs,
        list: Arc::clone(&list),
        schedules: Arc::clone(&schedules),
        watches: Vec::new(),
    });
    let feed = Arc::new(Feed {
        handle: handle.clone(),
        generation: 0,
    });
    drop(rt.spawn(async move {
        match list
            .watch(Arc::clone(&feed) as Arc<dyn RunListListener>)
            .await
        {
            Ok(watch) => keep(watch),
            Err(error) => eprintln!("systemprompt-ui: the runs could not be watched: {error}"),
        }
        match schedules.watch(feed as Arc<dyn RunSchedulesListener>).await {
            Ok(watch) => keep(watch),
            Err(error) => eprintln!("systemprompt-ui: the schedules could not be watched: {error}"),
        }
        if let Err(error) = list.refresh().await {
            eprintln!("systemprompt-ui: the runs could not be read: {error}");
        }
        if let Err(error) = schedules.refresh().await {
            eprintln!("systemprompt-ui: the schedules could not be read: {error}");
        }
    }));
}

struct Feed {
    handle: AppHandle<PhoneShell>,
    generation: u64,
}

impl RunListListener for Feed {
    fn changed(&self, state: RunListSnapshot) {
        let now = SystemTime::now();
        self.handle
            .update(move |s: &mut PhoneShell, _| runs_flow::receive_list(s, state, now));
    }
}

impl RunSchedulesListener for Feed {
    fn changed(&self, state: RunSchedulesSnapshot) {
        let now = SystemTime::now();
        self.handle
            .update(move |s: &mut PhoneShell, _| runs_flow::receive_schedules(s, state, now));
    }
}

impl RunDetailListener for Feed {
    fn changed(&self, state: RunDetailSnapshot) {
        let now = SystemTime::now();
        let generation = self.generation;
        self.handle.update(move |s: &mut PhoneShell, _| {
            runs_flow::receive_detail(s, generation, state, now);
        });
    }
}

fn hold(handle: &AppHandle<PhoneShell>, generation: u64, run: Arc<RunDetail>) {
    *HELD.lock().unwrap_or_else(PoisonError::into_inner) = Some(Held {
        generation,
        run: Arc::clone(&run),
        watch: None,
    });
    let Ok(rt) = runtime::runtime() else {
        return;
    };
    let feed = Arc::new(Feed {
        handle: handle.clone(),
        generation,
    });
    drop(rt.spawn(async move {
        match run.watch(feed).await {
            Ok(watch) => match HELD.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
                Some(held) if held.generation == generation => held.watch = Some(watch),
                _ => watch.cancel(),
            },
            Err(error) => eprintln!("systemprompt-ui: the run could not be watched: {error}"),
        }
    }));
}

pub(crate) fn run(
    what: &'static str,
    call: impl Future<Output = Result<(), MobileError>> + Send + 'static,
) {
    let Ok(rt) = runtime::runtime() else {
        return;
    };
    drop(rt.spawn(async move {
        if let Err(error) = call.await {
            eprintln!("systemprompt-ui: the runs could not {what}: {error}");
        }
    }));
}

pub(crate) fn agent(name: String) -> Option<AgentName> {
    AgentName::try_new(name)
        .inspect_err(|error| eprintln!("systemprompt-ui: not an agent name: {error}"))
        .ok()
}

/// Carries out one of the Runs and Schedules destinations' asks.
pub fn call_runs(ask: RunsAsk) {
    let slice = SLICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|s| {
            (
                s.handle.clone(),
                Arc::clone(&s.runs),
                Arc::clone(&s.list),
                Arc::clone(&s.schedules),
            )
        });
    let (Some((handle, runs, list, schedules)), Ok(rt)) = (slice, runtime::runtime()) else {
        eprintln!("systemprompt-ui: no runs for {ask:?}");
        return;
    };
    let held = HELD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
        .map(|h| Arc::clone(&h.run));
    match ask {
        RunsAsk::Refresh => run("read the runs", async move { list.refresh().await }),
        RunsAsk::NextPage => run("read more runs", async move { list.next_page().await }),
        RunsAsk::Filter { states, modes } => {
            run("filter the runs", async move {
                list.set_filter(RunFilter { states, modes }).await
            });
        },
        RunsAsk::Start {
            agent: name,
            prompt,
            repository,
        } => {
            let Some(agent) = agent(name) else {
                return;
            };
            let workspace = repository.map_or(WorkspaceSource::None, |(repository, git_ref)| {
                WorkspaceSource::RepositoryCheckout(RepositoryCheckout {
                    repository,
                    git_ref,
                })
            });
            let request = StartRemoteSessionRequest {
                agent,
                prompt,
                workspace,
            };
            drop(rt.spawn(async move {
                if let Err(error) = list.start(request).await {
                    handle.update(move |s: &mut PhoneShell, _| runs_flow::start_failed(s, &error));
                }
            }));
        },
        RunsAsk::Open {
            context,
            generation,
        } => {
            release();
            let Ok(id) = ContextId::try_new(context) else {
                handle.update(move |s: &mut PhoneShell, _| {
                    runs_flow::open_failed(s, generation, &MobileError::NotFound);
                });
                return;
            };
            drop(rt.spawn(async move {
                match runs.open(id).await {
                    Ok(detail) => hold(&handle, generation, detail),
                    Err(error) => handle.update(move |s: &mut PhoneShell, _| {
                        runs_flow::open_failed(s, generation, &error);
                    }),
                }
            }));
        },
        RunsAsk::Release => release(),
        RunsAsk::RefreshRun | RunsAsk::Cancel | RunsAsk::Steer { .. } => {
            let Some(detail) = held else {
                eprintln!("systemprompt-ui: no run for {ask:?}");
                return;
            };
            run("carry out an ask on the run", async move {
                match ask {
                    RunsAsk::Cancel => detail.cancel().await,
                    RunsAsk::Steer { text } => detail.steer(text).await,
                    _ => detail.refresh().await,
                }
            });
        },
        RunsAsk::RefreshSchedules
        | RunsAsk::CreateSchedule { .. }
        | RunsAsk::Pause(_)
        | RunsAsk::Resume(_)
        | RunsAsk::RunNow(_) => call_schedules(&schedules, ask),
    }
}
