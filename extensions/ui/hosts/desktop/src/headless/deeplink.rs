//! Links into the app (`<scheme>://...`, the scheme being the build's own from
//! `systemprompt_harness_brand`) and the launch request a start's arguments
//! make.
//!
//! A parser only: the host claims the scheme, and the live app is what acts on
//! a parsed link.
//!
//! Links:
//!
//! - `<scheme>://open?dir=<path>` opens a project.
//! - `<scheme>://new?dir=<path>&prompt=<text>` opens a project (or the current
//!   one) on a new session with a draft.
//! - `<scheme>://session?id=<session id>` opens a session.
//! - `<scheme>://settings` or `<scheme>://settings?page=<id>` opens Settings.
//! - `<scheme>://screen?extension=<extension id>` opens the first screen that
//!   extension contributes, and `&id=<screen key>` names one of several
//!   (`<scheme>://screen?extension=drive&id=drive` is the Drive). A screen the
//!   instance does not admit is not opened.
//! - `<scheme>://picker?name=model` (or `agent`) opens that composer picker in
//!   the window's current session.
//! - `<scheme>://revert?session=<session id>&prompt=<n>` opens the session and
//!   asks to confirm undoing from its `n`th prompt (counted from 1; the last
//!   prompt when `prompt` is left out). Nothing is undone until the user
//!   confirms.
//! - `<scheme>://signin?instance=<address>` names the instance the sign-in gate
//!   checks, in place of the build's default; only that address is contacted,
//!   and signing in still needs the user.
//! - `<scheme>://conversation?id=<conversation id>` opens that conversation's
//!   thread in Messages, when the instance admits Messages.
//! - `<scheme>://prompt?text=<text>` sends `text` in the window's current
//!   session (a new one when none is open) as if it were typed and sent, with
//!   the agent, model and delivery the composer would use.
//!
//! A prompt link is input from outside the app, so it is bounded: the text is
//! at most [`MAX_PROMPT_CHARS`] characters, and it is sent only by a build on
//! the Dev channel ([`submits_prompts`]), signed in, with a model to send to,
//! and only when the text is not a slash command. Everywhere else the text is
//! left in the composer as a draft for the user to send. A sent prompt is an
//! ordinary user turn: every permission and question it leads to is still
//! asked.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use systemprompt_engine::store::{IdError, SessionId};
use systemprompt_harness::extension::ExtensionId;
use systemprompt_harness_brand::Channel;
use systemprompt_messaging_wire::ConversationId;
use url::Url;

pub const MAX_PROMPT_CHARS: usize = 4_000;

pub const fn submits_prompts(channel: Channel) -> bool {
    matches!(channel, Channel::Dev)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picker {
    Model,
    Agent,
}

impl Picker {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "model" => Some(Self::Model),
            "agent" => Some(Self::Agent),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    OpenProject {
        directory: PathBuf,
    },
    NewSession {
        directory: Option<PathBuf>,
        prompt: Option<String>,
    },
    OpenSession {
        session: SessionId,
    },
    OpenSettings {
        page: Option<String>,
    },
    OpenScreen {
        extension: ExtensionId,
        screen: Option<String>,
    },
    OpenPicker {
        picker: Picker,
    },
    ConfirmRevert {
        session: SessionId,
        prompt: Option<NonZeroUsize>,
    },
    SignIn {
        instance: String,
    },
    SubmitPrompt {
        text: String,
    },
    OpenConversation {
        id: ConversationId,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LinkError {
    #[error("not a URL")]
    Malformed(#[source] url::ParseError),
    #[error("the link is for scheme {found}, not this app")]
    ForeignScheme { found: String },
    #[error("unknown link action {action:?}")]
    UnknownAction { action: String },
    #[error("the link lacks its {name} parameter")]
    MissingParameter { name: &'static str },
    #[error("the link's session id is not valid")]
    InvalidSession(#[source] IdError),
    #[error("the link's extension id {id:?} is not valid")]
    InvalidExtension { id: String },
    #[error("unknown picker {name:?}")]
    UnknownPicker { name: String },
    #[error("the link's prompt number {value:?} is not a number from 1")]
    InvalidPromptNumber { value: String },
    #[error("the link's prompt is longer than {limit} characters")]
    PromptTooLong { limit: usize },
}

#[must_use]
pub fn is_link(scheme: &str, argument: &str) -> bool {
    argument
        .split_once("://")
        .is_some_and(|(found, _)| found.eq_ignore_ascii_case(scheme))
}

pub fn parse(scheme: &str, link: &str) -> Result<Link, LinkError> {
    let url = Url::parse(link).map_err(LinkError::Malformed)?;
    if !url.scheme().eq_ignore_ascii_case(scheme) {
        return Err(LinkError::ForeignScheme {
            found: url.scheme().to_owned(),
        });
    }
    let action = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let action = if action.is_empty() {
        url.path().trim_matches('/').to_ascii_lowercase()
    } else {
        action
    };
    match action.as_str() {
        "open" => {
            let directory =
                query(&url, "dir").ok_or(LinkError::MissingParameter { name: "dir" })?;
            Ok(Link::OpenProject {
                directory: PathBuf::from(directory),
            })
        },
        "new" => Ok(Link::NewSession {
            directory: query(&url, "dir").map(PathBuf::from),
            prompt: query(&url, "prompt"),
        }),
        "session" => {
            let id = query(&url, "id").ok_or(LinkError::MissingParameter { name: "id" })?;
            let session = SessionId::parse(&id).map_err(LinkError::InvalidSession)?;
            Ok(Link::OpenSession { session })
        },
        "settings" => Ok(Link::OpenSettings {
            page: query(&url, "page"),
        }),
        "screen" => {
            let id = query(&url, "extension")
                .ok_or(LinkError::MissingParameter { name: "extension" })?;
            let Ok(extension) = ExtensionId::try_new_slug(id.as_str()) else {
                return Err(LinkError::InvalidExtension { id });
            };
            Ok(Link::OpenScreen {
                extension,
                screen: query(&url, "id"),
            })
        },
        "picker" => picker_link(&url),
        "revert" => revert_link(&url),
        "signin" => sign_in_link(&url),
        "conversation" => {
            let id = query(&url, "id").ok_or(LinkError::MissingParameter { name: "id" })?;
            Ok(Link::OpenConversation {
                id: ConversationId::new(id.trim()),
            })
        },
        "prompt" => {
            let text = query(&url, "text").ok_or(LinkError::MissingParameter { name: "text" })?;
            if text.chars().count() > MAX_PROMPT_CHARS {
                return Err(LinkError::PromptTooLong {
                    limit: MAX_PROMPT_CHARS,
                });
            }
            Ok(Link::SubmitPrompt { text })
        },
        other => Err(LinkError::UnknownAction {
            action: other.to_owned(),
        }),
    }
}

fn query(url: &Url, name: &str) -> Option<String> {
    url.query_pairs()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.into_owned())
        .filter(|value| !value.trim().is_empty())
}

fn picker_link(url: &Url) -> Result<Link, LinkError> {
    let name = query(url, "name").ok_or(LinkError::MissingParameter { name: "name" })?;
    let picker = Picker::from_name(&name).ok_or(LinkError::UnknownPicker { name })?;
    Ok(Link::OpenPicker { picker })
}

fn revert_link(url: &Url) -> Result<Link, LinkError> {
    let id = query(url, "session").ok_or(LinkError::MissingParameter { name: "session" })?;
    let session = SessionId::parse(&id).map_err(LinkError::InvalidSession)?;
    let prompt = query(url, "prompt")
        .map(|value| {
            value
                .trim()
                .parse::<NonZeroUsize>()
                .ok()
                .ok_or(LinkError::InvalidPromptNumber { value })
        })
        .transpose()?;
    Ok(Link::ConfirmRevert { session, prompt })
}

fn sign_in_link(url: &Url) -> Result<Link, LinkError> {
    let instance =
        query(url, "instance").ok_or(LinkError::MissingParameter { name: "instance" })?;
    Ok(Link::SignIn {
        instance: instance.trim().to_owned(),
    })
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchRequest {
    #[serde(default)]
    pub directory: Option<PathBuf>,
    #[serde(default)]
    pub links: Vec<String>,
}

impl LaunchRequest {
    pub fn project_directory(&self, scheme: &str) -> Option<PathBuf> {
        self.directory.clone().or_else(|| {
            self.links
                .iter()
                .find_map(|link| match parse(scheme, link) {
                    Ok(Link::OpenProject { directory }) => Some(directory),
                    Ok(Link::NewSession { directory, .. }) => directory,
                    _ => None,
                })
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ArgsError {
    #[error("unknown option {option}")]
    UnknownOption { option: String },
    #[error("only one directory can be opened")]
    SecondDirectory,
}

pub fn parse_args(
    scheme: &str,
    args: impl IntoIterator<Item = String>,
) -> Result<LaunchRequest, ArgsError> {
    let mut request = LaunchRequest::default();
    for argument in args {
        if is_link(scheme, &argument) {
            request.links.push(argument);
        } else if argument.starts_with("--") || (argument.starts_with('-') && argument.len() > 1) {
            return Err(ArgsError::UnknownOption { option: argument });
        } else if request.directory.is_some() {
            return Err(ArgsError::SecondDirectory);
        } else {
            request.directory = Some(PathBuf::from(argument));
        }
    }
    Ok(request)
}
#[cfg(test)]
#[path = "deeplink_prompt_tests.rs"]
mod prompt_tests;
#[cfg(test)]
#[path = "deeplink_tests.rs"]
mod tests;
