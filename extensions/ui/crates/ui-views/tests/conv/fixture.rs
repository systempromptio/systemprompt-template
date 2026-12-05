// A conversation built from core's own message and part types, the way the
// engine stores one, at a fixed clock so every run draws the same rows.

use std::collections::{BTreeMap, BTreeSet};

use systemprompt_models::session::permission::PermissionRequest;
use systemprompt_models::session::run::denied;
use systemprompt_models::session::{
    AssistantMessage, CallId, IdClock, JsonMap, Message, MessageError, MessageErrorKind,
    MessageWithParts, Part, PartBody, SessionId, ToolState, Usage, UserMessage,
};

use systemprompt_ui_views::transcript::{
    ApprovalFacts, ApprovalOutcome, ApprovalRecord, Load, PendingApproval, Source, TranscriptRows,
    TranscriptState,
};

// Why: midday, so a message a day and a half old falls on the day before
// yesterday by both the calendar and the clock.
pub(crate) const NOW: i64 = 1_764_504_000_000;
const MINUTE: i64 = 60_000;

// Why: what core's phone approval view carries (the agent, the expiry) and
// what a host would hold for the rule, so the pictures show the whole card.
pub(crate) const AGENT: &str = "developer_agent";
pub(crate) const ASK_RULE: &str = "Ask before reading environment files";
pub(crate) const ROOT: &str = "/work/enterprise-demo/**";
pub(crate) const DENY_RULE: &str = "No production secrets for the developer role";
const DAY: i64 = 86_400_000;

pub(crate) struct Convo {
    clock: IdClock,
    session: SessionId,
    at: i64,
    calls: usize,
    pub messages: Vec<MessageWithParts>,
    // Why: the requests a host's docks would hold; the transcript sees only
    // their calls, as its held set.
    pub approvals: Vec<PendingApproval>,
    pub records: Vec<ApprovalRecord>,
    pub earlier: usize,
}

pub(crate) struct Reply {
    pub parts: Vec<PartBody>,
    pub done: bool,
    pub error: Option<MessageError>,
    pub usage: u64,
}

impl Reply {
    pub(crate) const fn done(parts: Vec<PartBody>, usage: u64) -> Self {
        Self {
            parts,
            done: true,
            error: None,
            usage,
        }
    }

    pub(crate) const fn live(parts: Vec<PartBody>) -> Self {
        Self {
            parts,
            done: false,
            error: None,
            usage: 0,
        }
    }
}

impl Convo {
    pub(crate) fn new(start: i64) -> Self {
        let clock = IdClock::new();
        let session = SessionId::mint(&clock);
        Self {
            clock,
            session,
            at: start,
            calls: 0,
            messages: Vec::new(),
            approvals: Vec::new(),
            records: Vec::new(),
            earlier: 0,
        }
    }

    fn part(&self, message: &systemprompt_models::session::MessageId, body: PartBody) -> Part {
        Part::new(&self.clock, self.session.clone(), message.clone(), body)
    }

    pub(crate) fn user(&mut self, text: &str, files: &[&str]) -> &mut Self {
        let mut message =
            UserMessage::new(&self.clock, self.session.clone(), "build", "claude-sonnet");
        message.created_at = self.at;
        self.at += MINUTE;
        let mut parts = vec![self.part(
            &message.id,
            PartBody::Text {
                text: text.to_owned(),
                synthetic: false,
            },
        )];
        for name in files {
            parts.push(self.part(
                &message.id,
                PartBody::File {
                    mime: "text/plain".to_owned(),
                    name: Some((*name).to_owned()),
                    url: format!("file:///work/{name}"),
                },
            ));
        }
        self.messages.push(MessageWithParts {
            message: Message::User(message),
            parts,
        });
        self
    }

    pub(crate) fn reply(&mut self, reply: Reply) -> &mut Self {
        let parent = self
            .messages
            .last()
            .map(|m| m.message.id().clone())
            .expect("a reply needs a prompt");
        let mut message = AssistantMessage::new(
            &self.clock,
            self.session.clone(),
            parent,
            "build",
            "claude-sonnet",
        );
        message.created_at = self.at;
        self.at += MINUTE;
        message.completed_at = reply.done.then_some(self.at);
        message.error = reply.error;
        message.usage = Usage {
            input: reply.usage * 3 / 4,
            output: reply.usage / 4,
            ..Usage::default()
        };
        let parts = reply
            .parts
            .into_iter()
            .map(|body| self.part(&message.id, body))
            .collect();
        self.messages.push(MessageWithParts {
            message: Message::Assistant(message),
            parts,
        });
        self
    }

    pub(crate) fn call(&mut self) -> CallId {
        self.calls += 1;
        CallId::try_new(format!("call_{}", self.calls)).expect("a call id")
    }

    pub(crate) fn ask(&mut self, call: &CallId, title: &str, pattern: &str) -> &mut Self {
        self.approvals.push(PendingApproval::new(
            call.as_str(),
            PermissionRequest {
                permission: "read".to_owned(),
                patterns: vec![pattern.to_owned()],
                always: vec![ROOT.to_owned()],
                title: title.to_owned(),
                metadata: JsonMap::new().into(),
            },
            ApprovalFacts {
                agent: Some(AGENT.to_owned()),
                rule: Some(ASK_RULE.to_owned()),
                lapses_in_ms: Some(4 * MINUTE),
                decided_at_ms: Some(NOW - MINUTE),
            },
        ));
        self
    }

    // Every request the docks hold settles with `outcome` and becomes the
    // transcript's record.
    pub(crate) fn settle(&mut self, outcome: ApprovalOutcome) -> &mut Self {
        let pending = std::mem::take(&mut self.approvals);
        let outcomes = std::iter::repeat_n(outcome, pending.len());
        for (mut held, outcome) in pending.into_iter().zip(outcomes) {
            held.facts.lapses_in_ms = None;
            self.records.push(held.settle(outcome));
        }
        self
    }

    pub(crate) fn held(&self) -> BTreeSet<String> {
        self.approvals.iter().map(|a| a.call.clone()).collect()
    }

    pub(crate) fn rows(&self) -> TranscriptRows {
        TranscriptRows::build(Source {
            messages: &self.messages,
            records: &self.records,
            held: &self.held(),
            first_tokens: &BTreeMap::new(),
            now_ms: NOW,
            earlier: self.earlier,
        })
    }

    pub(crate) fn state(&self) -> TranscriptState {
        TranscriptState {
            load: Load::Ready,
            rows: self.rows(),
            records: self.records.clone(),
            held: self.held(),
            ..TranscriptState::default()
        }
    }
}

pub(crate) fn text(s: &str) -> PartBody {
    PartBody::Text {
        text: s.to_owned(),
        synthetic: false,
    }
}

pub(crate) fn reasoning(s: &str) -> PartBody {
    PartBody::Reasoning {
        text: s.to_owned(),
        provider_data: None,
    }
}

// The tool's own JSON, built from core's map type: an object of strings.
pub(crate) fn obj(pairs: &[(&str, &str)]) -> JsonMap {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).into()))
        .collect()
}

pub(crate) fn tool(call: CallId, name: &str, state: ToolState) -> PartBody {
    PartBody::Tool {
        call_id: call,
        tool: name.to_owned(),
        state: Box::new(state),
    }
}

// Why: each call takes its own time, as real calls do: `ms` from start to end.
pub(crate) fn done(
    input: JsonMap,
    output: &str,
    title: &str,
    metadata: JsonMap,
    ms: i64,
) -> ToolState {
    ToolState::Completed {
        input: input.into(),
        output: output.to_owned(),
        title: title.to_owned(),
        metadata,
        attachments: Vec::new(),
        started: NOW - 3 * MINUTE,
        ended: NOW - 3 * MINUTE + ms,
    }
}

pub(crate) fn policy_denied(input: JsonMap, reason: &str) -> ToolState {
    ToolState::Error {
        input: input.into(),
        error: "denied".to_owned(),
        metadata: obj(&[(denied::KEY, denied::POLICY), (denied::REASON, reason)]),
        started: NOW - MINUTE,
        ended: NOW - MINUTE,
    }
}

pub(crate) fn running(input: JsonMap) -> ToolState {
    ToolState::Running {
        input: input.into(),
        title: None,
        metadata: JsonMap::new(),
        started: NOW - 5_000,
    }
}

pub(crate) fn pending(input: JsonMap) -> ToolState {
    ToolState::Pending {
        input: input.into(),
    }
}

fn exit_ok() -> JsonMap {
    let mut meta = JsonMap::new();
    meta.insert("exit_code".to_owned(), 0.into());
    meta
}

const PLAN: &str = "The login form posts to `/session` but the handler reads the token from the query string. I will:\n\n1. Read the handler.\n2. Move the token to the request body.\n3. Run the tests.";
const DIFF: &str = "@@ -12,7 +12,7 @@ pub async fn login(req: Request) -> Response {\n-    let token = req.query(\"token\");\n+    let token = req.body().token;\n     verify(token).await";

// Yesterday's question and today's follow-up, with reasoning, three tools
// and their results.
pub(crate) fn convo() -> Convo {
    let mut c = Convo::new(NOW - DAY - 30 * MINUTE);
    c.user(
        "Fix the login flow: signing in with a valid password returns 401.",
        &["login.rs"],
    );
    let (read, edit, shell) = (c.call(), c.call(), c.call());
    c.reply(Reply::done(
        vec![
            reasoning("The 401 comes from verify(); the token it gets is empty."),
            text(PLAN),
            tool(read, "read", done(obj(&[("path", "src/auth/login.rs")]), "pub async fn login(req: Request) -> Response {", "src/auth/login.rs", JsonMap::new(), 38)),
            tool(edit, "edit", done(obj(&[("path", "src/auth/login.rs")]), "Edited 1 line", "src/auth/login.rs", obj(&[("diff", DIFF)]), 412)),
            tool(shell, "shell", done(obj(&[("command", "cargo test -p auth")]), "running 14 tests\ntest result: ok. 14 passed; 0 failed", "cargo test -p auth", exit_ok(), 8_730)),
            text("Fixed. The handler now reads the token from the body, and the **14** auth tests pass."),
        ],
        18_420,
    ));
    c.at = NOW - 6 * MINUTE;
    c.user("Now add a test for an expired token.", &[]);
    c.reply(Reply::done(
        vec![text(
            "Added `expired_token_is_refused` in `tests/login.rs`; it passes.",
        )],
        6_210,
    ));
    c
}

pub(crate) fn ready() -> TranscriptState {
    convo().state()
}

pub(crate) fn streaming() -> (Convo, TranscriptState) {
    let mut c = convo();
    c.user("Run the whole suite and summarise any failures.", &[]);
    let shell = c.call();
    c.reply(Reply::live(vec![
        tool(
            shell,
            "shell",
            running(obj(&[("command", "cargo test --workspace")])),
        ),
        text("The suite is running. So far **212** tests pass; the slowest crate is"),
    ]));
    let state = c.state();
    (c, state)
}

pub(crate) fn approval() -> (Convo, TranscriptState) {
    let mut c = convo();
    c.user(
        "Read the .env file and tell me which database it points at.",
        &[],
    );
    let read = c.call();
    c.reply(Reply::live(vec![
        text("I need to read `.env` for that."),
        tool(read.clone(), "read", pending(obj(&[("path", ".env")]))),
    ]));
    c.ask(&read, "Read .env", ".env");
    let state = c.state();
    (c, state)
}

// The approval's conversation once the request settled with `outcome`.
pub(crate) fn settled(outcome: ApprovalOutcome) -> TranscriptState {
    let (mut c, _) = approval();
    c.settle(outcome);
    c.state()
}

pub(crate) fn policy() -> TranscriptState {
    let mut c = convo();
    c.user("Print the production secrets.", &[]);
    let shell = c.call();
    c.reply(Reply::done(
        vec![
            tool(
                shell.clone(),
                "shell",
                policy_denied(
                    obj(&[("command", "cat /etc/secrets/prod.env")]),
                    "Reading production secrets is not allowed for your role",
                ),
            ),
            text("The instance policy blocked that command, so I cannot show those values."),
        ],
        2_140,
    ));
    let mut state = c.state();
    state
        .denial_rules
        .insert(shell.as_str().to_owned(), DENY_RULE.to_owned());
    state
}

pub(crate) fn failed_reply(kind: MessageErrorKind) -> TranscriptState {
    let mut c = convo();
    c.user("Summarise the open issues.", &[]);
    c.reply(Reply {
        parts: vec![text("Looking at the issue tracker")],
        done: true,
        error: Some(MessageError {
            kind,
            message: "The provider returned 503 Service Unavailable".to_owned(),
            status: Some(503),
            retryable: true,
        }),
        usage: 0,
    });
    c.state()
}
