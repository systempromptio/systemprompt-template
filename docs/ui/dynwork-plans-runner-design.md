I couldn't run or build anything in this read-only session, so the design below is untested. Core already has three ways to run an agent session. What's missing is one shared interface over them. The plans runner itself can then live in a new template crate. No edits are needed in `crates/app/agent-runs` or `crates/entry/agent-runs`.

## How core runs sessions today (committed HEAD)

**1. Local run on the desktop engine.**
- The interface is the `RunEngine` trait in `/var/www/html/core-future/crates/app/harness/src/members/routines/run_engine.rs`. It has `events()`, `begin(RunStart{directory,text,agent,model})` (returns a session id), `answer`, `stop` and `going`. Core's `Engine` implements it: `begin` calls `create` and then `prompt` with `Delivery::Queue`.
- `RoutinesHandle::attach_engine` (`members/routines/handle.rs:125`) stores the engine in a watch channel. The template calls it in `/var/www/html/template-future/extensions/ui/hosts/desktop/src/live/services.rs:228`.
- **Start:** `RoutinesHandle::run_now` (`members/routines/runs.rs`) announces a `DueRun`. `RoutinesRunner::begin` (`members/routines/runner.rs`) calls `engine.begin` and records `RoutineConversation::Session{server:"local",…}`.
- **Follow:** `RoutinesRunner::run` (a `BackgroundService`) waits on `due_runs()` and `engine.events()`. `hear` ends the run or records a question. `settle` marks runs left going by a closed app as failed. `answer_run` and `cancel_run` go through the engine.

**2. Farm run (the cloud).**
- The client is `systemprompt_routines::farm` (`/var/www/html/core-future/crates/app/routines/src/farm/`). `FarmClient` calls MCP tools on `api/v1/mcp/dynapps-farm/mcp` through the Governance proxy using `GovernedFarm`: `farm_launch_task`, `farm_list_tasks`, `farm_get_task`, `farm_get_task_transcript`, `farm_get_task_result`, `farm_cancel_task` and `farm_answer_task`. `reply` resumes a finished task by `session_ref`.
- **Follow:** `FarmRunWatch` (`farm/watch.rs`) polls listings and emits `FarmRunEvent{Started,Changed,…}`. `run_of` and `transcript_of` (`farm/runs.rs`) map a task to a `RoutineRun`, and `origin_context["dynwork_routine"]` links a task back to its routine.
- **Wiring:** the `FollowInstance` applier (`members/routines/mod.rs`) builds `RoutinesTarget{farm,chats,sync}` and `RoutinesHandle::farm()` returns it. The desktop uses it in `live/scheduled/effect.rs::launch`.

**3. Remote session on an instance (the other session's crates).**
- Server side: `RemoteRunHandler::start` (`crates/app/agent-runs/src/remote/handler.rs`) checks `config.enabled`, the allowed modes and the isolation level. It then starts a `RoleLauncher` (`remote/launcher.rs`), which runs the headless role in `crates/app/harness/src/command/remote.rs`, and pumps its events.
- It is exposed as `POST /api/v1/sessions/remote` and `GET /api/v1/sessions/modes` in `crates/entry/agent-runs/src/http/sessions/remote.rs`.
- Client side: `start_remote_session`, `read_session`, `session_modes` and `control_session` in `crates/shared/client/src/runs/sessions.rs`. These are already used by `harness/src/client/chat/conversation/send.rs` and `crates/app/mobile`.
- The plans runner only needs these client calls, so it never touches agent-runs.

The phone's link is separate: `members/remote` (`RemoteDeskExtension`, `PhoneOp::{Open,Prompt,Answer,Stop}` in `members/remote/desk.rs`) lets a paired phone drive the desktop engine's root sessions.

## (1) The one seam in core

Add a new file, `/var/www/html/core-future/crates/app/harness/src/members/routines/execution.rs`, re-exported from `members/routines/mod.rs`. It turns the three paths above into one interface:

```rust
pub enum RunPlace { Local, Farm, Remote }
pub struct ExecStart { pub place: RunPlace, pub directory: PathBuf, pub text: String,
    pub agent: Option<String>, pub model: Option<String>, pub title: String,
    pub origin: BTreeMap<String, serde_json::Value>, pub resume: Option<ExecRef> }
pub struct ExecRef { pub place: RunPlace, pub id: String }   // session id | farm task id | context id
pub enum ExecUpdate { Asked { run: ExecRef, question: RoutineQuestion },
                      Ended { run: ExecRef, state: RoutineRunState, text: Option<String>, failure: Option<RoutineFailure> } }
#[async_trait]
pub trait RunExecutor: Send + Sync {
    fn available(&self, place: RunPlace) -> Result<(), RoutinesHandleError>;
    async fn start(&self, start: ExecStart) -> Result<ExecRef, RoutinesHandleError>;
    fn updates(&self) -> broadcast::Receiver<ExecUpdate>;
    async fn answer(&self, run: &ExecRef, question: &str, text: &str) -> Result<(), RoutinesHandleError>;
    async fn stop(&self, run: &ExecRef) -> Result<(), RoutinesHandleError>;
}
```

**Core's implementation:** `RoutinesExecutor`, returned by a new `RoutinesHandle::executor() -> Arc<dyn RunExecutor>` in `handle.rs`.
- **Local** goes through the attached `RunEngine`. It needs one addition to `run_engine.rs`: `fn last_text(&self, session) -> Option<String>` over `Engine::messages`, which gives a phase's `result.md` and the "PHASE COMPLETE" check.
- **Farm** goes through `FarmClient::launch`, `reply`, `cancel` and `answer`, followed by a `FarmRunWatch` task. On `Ended` it reads the text with `FarmClient::result`. `origin` goes into `FarmLaunch.origin_context` as `dynwork_plan` and `phase`.
- **Remote** goes through `systemprompt_client` `start_remote_session` and `control_session`, followed by polling `read_session`. Of the three, this one has the least supporting code in harness so far.

**Default behaviour:**
- With no engine attached, `available(Local)` returns `NoEngine`.
- With no applied instance, Farm and Remote return `Withheld`.
- Remote also returns `Withheld` when `session_modes` reports it unavailable.
- Nothing starts implicitly.
- `RoutinesRunner` keeps its current path. It can move onto the executor later, but that isn't required.

## (2) The plans runner as template code

**Crate:** a new non-Rune crate, `/var/www/html/template-future/extensions/ui/crates/plans-runner` (package `systemprompt-plans-runner`). It joins the `extensions/ui` workspace because the desktop host links it, and it depends on `systemprompt-harness` and `systemprompt-routines`. It holds:
- `machine.rs`: a pure phase state machine (rounds, checks, waits, blocking). This ports `machine.ts`.
- `store.rs`: the plan index, activity appends that handle half-written lines, and frontmatter error locations. It builds on `members::routines::{read_plan_front, write_plan_front, set_phase_status, answer_decision}`.
- `verify.rs`: command, AI and person checks, with timeouts, process-group kill and approval of changed commands.
- `files.rs`: a phase's changed files.
- `runner.rs`: `PlansRunner`, a `BackgroundService` that drives a plan's phases one at a time through `RunExecutor`.
- `tools.rs`: an `EngineExtension` offering `plan_create`, `plan_update`, `plan_status`, `plan_ask` and the phase tools.
- `lib.rs`: `PlansExtension: SpExtension`, plus a `PlansHandle` it inserts into `ctx.handles`. The handle offers `run(dir, mode, model)`, `retry`, `revise(dir, text)`, `answer` and `changes()`.

**Executor mapping:** `Executor::{Haiku,Sonnet,Opus}` becomes `RunPlace::Local` with that model by default, or Farm when the plan asks for it. `Here` prompts the conversation's own session. `Person` sets the phase to `PhaseStatus::Person`. Revise starts a Local session in the plan folder with a "rewrite this plan" prompt, then re-reads `plan.md` when it ends.

**What it persists:**
- In each plan's folder (`PLANS_DIR` under the conversation's working folder): the runner part of each `phase.md` front (`status`, `session`, `started`, `ended`, `round`, `exit`, `files`, `files_before`, `files_session`), each phase's `result.md`, `decisions/*.md`, and the activity log.
- In `ctx.paths.extension_state(&PlansExtension::ID)/runs.json`: the plans with a run in progress (DynWork's `runsKey`) and the process group of any check that is running, so a restart resumes the run and kills a leftover check.

**How it registers:** registration in the desktop is an explicit list, not the inventory crate (no `inventory` use exists in `extensions/`). The step is to add `SpExtensionRegistration::of::<PlansExtension>(PlansExtension::ID)` to `WIRED` in `live/services.rs`, turning `[_; 7]` into `[_; 8]`, and fetch the handle with `shared(&context, "plans")`.

**Desktop:** in `live/scheduled/plans/mod.rs`, extend `PlansEffect` with `Run{dir,mode}`, `Retry{dir,phase,model}` and `Revise{dir,text}`, carried out by `PlansHandle`. `desk.rs` subscribes to `changes()`. In `ui-views/src/plans/{steps,panel,dock}.rs`, turn the not-offered states into live buttons with wait reasons, and add a model choice for retries.

**Phone:** phase sessions run on the desktop engine as root sessions, so a paired phone already sees, follows, answers and stops them through `RemoteDeskExtension` with no changes. Farm phases also show up wherever the phone lists runs. A plans panel on the phone would need a new `PhoneOp` in core's `members/remote/wire.rs`, so it stays not offered.

## (3) Parity rows each part closes (area plans)

`docs/ui/dynwork-parity.tsv` has no `scheduled` row about plans. `docs/ui/dynwork-audit-2026-12-03.tsv` mirrors the same plans rows. All paths below are `dynwork-desktop@conversation-plans:dynwork/packages/…`.

- **Core seam:** enables the rest but closes no row by itself. It is the "needs the runner" note in `runner.ts`, `controls.tsx` and `actions.ts`.
- **plans-runner crate:**
  - `server-plugin/src/plans/` `machine.ts`, `runner.ts`, `store.ts`, `verify.ts`, `files.ts`, `tools.ts`, `decisions.ts` (asking, numbering, AI decisions), `message.ts` (code catalogue), `service.ts`, `rpc.ts` (as `PlansHandle`), `skills.ts`, `before.ts` (a session guard from the executor's permissions), `definition.ts` (an agent plus skill)
  - `schema/dynwork.plans.json`
  - tests under `server-plugin/test/plans/`: `machine`, `runner`, `runner-live`, `store`, `verify`, `files`, `tools`, `decisions`, `rpc`, `skills`
- **Desktop host and views:**
  - `gui/src/plans/` `actions.ts`, `controls.tsx`, `messages.ts` (reason codes in four languages), `model-select.tsx`, `register.tsx` (the flag stays absent), `viewers.tsx`, `changes.tsx`
  - tests under `gui/test/plans/`: `actions`, `dock`, `look`, `messages`, `changes`
- **Stay absent:** `flag.ts`, `flag.test.ts`, `probe-live.test.ts`, `plans.css`.

## (4) Lanes with disjoint paths

- **A, core seam** (core-future):
  - new `crates/app/harness/src/members/routines/execution.rs`
  - edits to `members/routines/{mod,handle,run_engine}.rs`
  - new `crates/tests/unit/app/harness/src/members/routines/execution_tests.rs`, using `FakeFarm` and the support engine
  - Then push and re-pin the template with `just core-pin`.
- **B, runner crate:** `extensions/ui/crates/plans-runner/**`, plus adding the crate to `extensions/ui/Cargo.toml` members. It needs lane A pinned to compile against, but the pure machine, store and verify parts can be built first.
- **C, views:** `extensions/ui/crates/ui-views/src/plans/**` and `ui-views/tests/plans_views.rs`. These are pure models and can go in parallel.
- **D, host:** `extensions/ui/hosts/desktop/src/live/scheduled/plans/**`, `live/services.rs` (the `WIRED` entry, after asking its owner as README section 11 requires) and `live/tests/scheduled_gaps.rs`. It goes after B and C.
- **E, ledger:** `docs/ui/dynwork-parity.tsv` and the audit file, last, closing the rows above.

**Not offered after all lanes:** the phone plans panel, which needs a core `PhoneOp`; Remote as a phase place where the instance reports `ModeUnavailable`; and the canary flag gating. Remote phases can also start disabled behind `available(Remote)` until the agent-runs session says its API is stable.

**Request to the agent-runs session:** nothing is required. One thing would help: confirm that the `StartRemoteSessionRequest` fields and the `read_session` states stay stable, and that a role's last message can be read through `read_session`. The Remote branch's `result.md` depends on that.

### Critical Files for Implementation
- /var/www/html/core-future/crates/app/harness/src/members/routines/run_engine.rs
- /var/www/html/core-future/crates/app/harness/src/members/routines/handle.rs
- /var/www/html/core-future/crates/app/routines/src/farm/client.rs
- /var/www/html/template-future/extensions/ui/hosts/desktop/src/live/services.rs
- /var/www/html/template-future/extensions/ui/hosts/desktop/src/live/scheduled/plans/mod.rs
