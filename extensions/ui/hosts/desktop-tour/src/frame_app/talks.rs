//! The open session's conversations, one per transcript state:
//!
//! yesterday's fix with its reasoning, three tools and their results, then
//! today's follow-up, and from there a reply streaming, a request waiting for
//! approval, calls the policy or a rule denied, a reply that failed and an
//! earlier part of the history not yet loaded.

use systemprompt_engine::run::denied;
use systemprompt_engine::store::CallId;
use systemprompt_models::session::run::{Question, QuestionOption};
use systemprompt_models::session::{JsonMap, MessageErrorKind, PartBody};
use systemprompt_ui_views::docks::PendingQuestion;
use systemprompt_ui_views::transcript::{RowKind, TranscriptState};

use super::history::{Answer, History, NOW, day_before, minutes_ago};
use super::parts::{denied_by, done, error, obj, pending, reasoning, running, text, tool};
use super::seed::session_id;

const PLAN: &str = "The login form posts to `/session` but the handler reads the token from the query string. I will:\n\n1. Read the handler.\n2. Move the token to the request body.\n3. Run the tests.";
const DIFF: &str = "@@ -12,7 +12,7 @@ pub async fn login(req: Request) -> Response {\n-    let token = req.query(\"token\");\n+    let token = req.body().token;\n     verify(token).await";

fn exit_ok() -> JsonMap {
    let mut meta = JsonMap::new();
    meta.insert("exit_code".to_owned(), 0.into());
    meta
}

// Why: the session the frame opens first; its title is the header's.
pub fn convo() -> History {
    let mut c = History::new(session_id(1), day_before(NOW));
    c.user(
        "Fix the login flow: signing in with a valid password returns 401.",
        &["login.rs"],
    );
    let (read, edit, shell) = (c.call(), c.call(), c.call());
    let login = || obj(&[("path", "src/auth/login.rs")]);
    c.reply(Answer::done(
        vec![
            reasoning("The 401 comes from verify(); the token it gets is empty."),
            text(PLAN),
            tool(read, "read", done(login(), "pub async fn login(req: Request) -> Response {", "src/auth/login.rs", JsonMap::new(), 38)),
            tool(edit, "edit", done(login(), "Edited 1 line", "src/auth/login.rs", obj(&[("diff", DIFF)]), 412)),
            tool(shell, "shell", done(obj(&[("command", "cargo test -p auth")]), "running 14 tests\ntest result: ok. 14 passed; 0 failed", "cargo test -p auth", exit_ok(), 8_730)),
            text("Fixed. The handler now reads the token from the body, and the **14** auth tests pass."),
        ],
        18_420,
    ));
    c.at_minutes_ago(6);
    c.user("Now add a test for an expired token.", &[]);
    c.reply(Answer::done(
        vec![text(
            "Added `expired_token_is_refused` in `tests/login.rs`; it passes.",
        )],
        6_210,
    ));
    c
}

pub fn ready() -> TranscriptState {
    convo().state()
}

pub fn streaming() -> TranscriptState {
    let mut c = convo();
    c.user("Run the whole suite and summarise any failures.", &[]);
    let shell = c.call();
    c.reply(Answer::live(vec![
        tool(
            shell,
            "shell",
            running(obj(&[("command", "cargo test --workspace")])),
        ),
        text("The suite is running. So far **212** tests pass; the slowest crate is"),
    ]));
    c.state()
}

// Why: forty turns, far taller than any window, so the end is out of
// view once the reader scrolls up.
pub fn long() -> History {
    let mut c = History::new(session_id(1), day_before(NOW));
    for i in 0..20 {
        c.user(&format!("Question {i}: what does module {i} do?"), &[]);
        c.reply(Answer::done(
            vec![text(&format!(
                "Module {i} parses the config section {i} and checks its keys."
            ))],
            900,
        ));
    }
    c
}

// Why: the request waits in the docks, not in the rows; `always` names
// the root an Always answer would widen to, none for a plain ask.
fn asked(always: &[&str]) -> History {
    let mut c = convo();
    c.user(
        "Read the .env file and tell me which database it points at.",
        &[],
    );
    let read = c.call();
    c.reply(Answer::live(vec![
        text("I need to read `.env` for that."),
        tool(read.clone(), "read", pending(obj(&[("path", ".env")]))),
    ]));
    c.ask(&read, "Read .env", ".env", always);
    c
}

pub fn approval() -> History {
    asked(&[])
}

pub fn approval_widenable() -> History {
    asked(&[".env", "*.env"])
}

fn database(call: &CallId) -> PendingQuestion {
    let option = |label: &str, description: &str| QuestionOption {
        label: label.to_owned(),
        description: description.to_owned(),
    };
    let ask = Question {
        question: "Which database should the service use?".to_owned(),
        header: "Database".to_owned(),
        options: vec![
            option("PostgreSQL", "The instance already runs one"),
            option("SQLite", "A file beside the service"),
        ],
        multiple: false,
        free_text: false,
    };
    PendingQuestion::new(call.as_str(), vec![ask], true)
}

// Why: a turn waiting on the person three times over: two reads to allow
// and a question, so the composer's place holds one of three.
pub fn queue() -> History {
    let mut c = convo();
    c.user(
        "Read both env files, then ask me which database to use.",
        &[],
    );
    let (env, local, ask) = (c.call(), c.call(), c.call());
    c.reply(Answer::live(vec![
        tool(env.clone(), "read", pending(obj(&[("path", ".env")]))),
        tool(
            local.clone(),
            "read",
            pending(obj(&[("path", ".env.local")])),
        ),
        tool(ask.clone(), "question", pending(JsonMap::new())),
    ]));
    c.ask(&env, "Read .env", ".env", &[]);
    c.ask(&local, "Read .env.local", ".env.local", &[]);
    c.dock.push_question(database(&ask));
    c
}

pub fn question() -> History {
    let mut c = convo();
    c.user("Set up the service's storage.", &[]);
    let ask = c.call();
    c.reply(Answer::live(vec![
        text("Before I start, one choice is yours."),
        tool(ask.clone(), "question", pending(JsonMap::new())),
    ]));
    c.dock.push_question(database(&ask));
    c
}

fn denied(by: &str, command: &str, reason: &str, after: &str) -> TranscriptState {
    let mut c = convo();
    c.user("Print the production secrets.", &[]);
    let shell = c.call();
    c.reply(Answer::done(
        vec![
            tool(
                shell,
                "shell",
                denied_by(by, obj(&[("command", command)]), reason),
            ),
            text(after),
        ],
        2_140,
    ));
    c.state()
}

pub fn policy() -> TranscriptState {
    denied(
        denied::POLICY,
        "cat /etc/secrets/prod.env",
        "Reading production secrets is not allowed for your role",
        "The instance policy blocked that command, so I cannot show those values.",
    )
}

pub fn rule() -> TranscriptState {
    denied(
        denied::RULE,
        "cat /etc/secrets/prod.env",
        "shell: cat /etc/secrets/** is denied",
        "A permission rule in this project denies that command.",
    )
}

pub fn failed_reply() -> TranscriptState {
    let mut c = convo();
    c.user("Summarise the open issues.", &[]);
    c.reply(Answer {
        parts: vec![text("Looking at the issue tracker")],
        done: true,
        error: Some(error(MessageErrorKind::Api)),
        usage: 0,
    });
    TranscriptState {
        retry: true,
        ..c.state()
    }
}

// Why: older turns are still on the instance, so the list opens with the
// way to load them.
pub fn partial() -> TranscriptState {
    let mut c = convo();
    c.earlier = 24;
    c.state()
}

pub fn compacted() -> TranscriptState {
    let mut c = convo();
    c.user("Keep going with the session store.", &[]);
    c.reply(Answer::done(
        vec![
            PartBody::Compaction { auto: true },
            text("Picking up from the summary: the store now writes in one transaction."),
        ],
        3_400,
    ));
    c.state()
}

// Why: the same session a little later: the run went on while the reader
// was scrolled up, so rows arrived below.
pub fn streamed_on() -> TranscriptState {
    let mut c = convo();
    c.user("Run the whole suite and summarise any failures.", &[]);
    let shell = c.call();
    c.reply(Answer::done(
        vec![
            tool(
                shell,
                "shell",
                done(
                    obj(&[("command", "cargo test --workspace")]),
                    "test result: ok. 431 passed",
                    "cargo test --workspace",
                    exit_ok(),
                    61_000,
                ),
            ),
            text("All **431** tests pass."),
        ],
        9_800,
    ));
    c.user("Then open a pull request.", &[]);
    c.reply(Answer::live(vec![text("Opening the pull request")]));
    c.state()
}

pub fn tool_keys(state: &TranscriptState) -> Vec<String> {
    state
        .rows
        .rows
        .iter()
        .filter(|r| matches!(r.kind, RowKind::Tool(_)))
        .map(|r| r.key.clone())
        .collect()
}

// Why: a turn for the first send from the home page: the prompt and a reply
// just started.
pub fn first_send(words: &str) -> TranscriptState {
    let mut c = History::new(session_id(5), minutes_ago(1));
    c.user(words, &[]);
    c.reply(Answer::live(vec![text("Looking at the project")]));
    c.state()
}
