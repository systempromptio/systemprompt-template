//! Every word the pickers show, one table per language, so the view bodies
//! hold none.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_screens::sidebar::DayBucket;

use super::PickerKind;

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum PickWords {
        Recent,
        Messages,
        ChatCompletions,
        Context,
        Output,
        Protocol,
        Reads,
        Agents,
        Projects,
        Files,
        BuiltIn,
        Custom,
        Untitled,
        Running,
        Current,
        ModelTitle,
        Close,
        Free,
        Reasoning,
        Vision,
        Effort,
        Other,
        Gateway,
        Details,
        Retry,
        Offline,
        PolicyTitle,
        NextLoad,
        NextPolicy,
        ListFailed,
        Thousand,
        Million,
        ReadsAll,
        ReadsImages,
        ReadsReasoning,
        ReadsText,
        Today,
        Yesterday,
        PreviousWeek,
        PreviousMonth,
        Older,
        NameModel,
        NameMode,
        NameAgent,
        NameProject,
        NameSession,
        NameFile,
        NameCommand,
        FindModel,
        FindMode,
        FindAgent,
        FindProject,
        FindSession,
        FindFile,
        FindCommand,
        LoadModel,
        LoadMode,
        LoadAgent,
        LoadProject,
        LoadSession,
        LoadFile,
        LoadCommand,
        EmptyModel,
        NextModel,
        EmptyMode,
        NextMode,
        EmptyAgent,
        NextAgent,
        EmptyProject,
        NextProject,
        EmptySession,
        NextSession,
        EmptyFile,
        NextFile,
        EmptyCommand,
        NextCommand,
        EmptyLine,
        NoMatch,
        CmdSession,
        CmdModel,
        CmdMode,
        CmdAgent,
        CmdProject,
        CmdFile,
        CmdCommand,
        CmdRetry,
    }
}

impl Catalogue for PickWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

// Why: a provider's display name: the known catalog ids by their brand,
// then the name the instance gives, then the id title-cased. The gateway's
// own id, which the instance does not name while it lists no models for it,
// reads as Governance, never as the product's id.
#[must_use]
pub(crate) fn provider(l: Locale, id: &str, name: Option<&str>) -> String {
    match id.to_ascii_lowercase().as_str() {
        "systemprompt" if name.is_none() => PickWords::Gateway.text(l).to_owned(),
        "anthropic" => "Anthropic".to_owned(),
        "openai" => "OpenAI".to_owned(),
        "google" | "gemini" => "Google".to_owned(),
        _ => name.map_or_else(|| title_case(id), str::to_owned),
    }
}

fn title_case(id: &str) -> String {
    id.split(['-', '_', ' '])
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[must_use]
pub(crate) fn thousand(l: Locale, n: u32) -> String {
    PickWords::Thousand.say(l, &[("n", &n.to_string())])
}

#[must_use]
pub(crate) fn million(l: Locale, n: u32) -> String {
    PickWords::Million.say(l, &[("n", &n.to_string())])
}

#[must_use]
pub(crate) fn reads(l: Locale, images: bool, reasoning: bool) -> &'static str {
    match (images, reasoning) {
        (true, true) => PickWords::ReadsAll,
        (true, false) => PickWords::ReadsImages,
        (false, true) => PickWords::ReadsReasoning,
        (false, false) => PickWords::ReadsText,
    }
    .text(l)
}

#[must_use]
pub(crate) fn day(l: Locale, bucket: DayBucket) -> &'static str {
    match bucket {
        DayBucket::Today => PickWords::Today,
        DayBucket::Yesterday => PickWords::Yesterday,
        DayBucket::PreviousWeek => PickWords::PreviousWeek,
        DayBucket::PreviousMonth => PickWords::PreviousMonth,
        DayBucket::Older => PickWords::Older,
    }
    .text(l)
}

// Why: the panel's name, the search field's placeholder, the loading
// label, and the empty list's title and next step, per picker.
#[must_use]
pub(crate) fn name(l: Locale, kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => PickWords::NameModel,
        PickerKind::Mode => PickWords::NameMode,
        PickerKind::Agent => PickWords::NameAgent,
        PickerKind::Project => PickWords::NameProject,
        PickerKind::Session => PickWords::NameSession,
        PickerKind::File => PickWords::NameFile,
        PickerKind::Command => PickWords::NameCommand,
    }
    .text(l)
}

#[must_use]
pub(crate) fn placeholder(l: Locale, kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => PickWords::FindModel,
        PickerKind::Mode => PickWords::FindMode,
        PickerKind::Agent => PickWords::FindAgent,
        PickerKind::Project => PickWords::FindProject,
        PickerKind::Session => PickWords::FindSession,
        PickerKind::File => PickWords::FindFile,
        PickerKind::Command => PickWords::FindCommand,
    }
    .text(l)
}

#[must_use]
pub(crate) fn loading(l: Locale, kind: PickerKind) -> &'static str {
    match kind {
        PickerKind::Model => PickWords::LoadModel,
        PickerKind::Mode => PickWords::LoadMode,
        PickerKind::Agent => PickWords::LoadAgent,
        PickerKind::Project => PickWords::LoadProject,
        PickerKind::Session => PickWords::LoadSession,
        PickerKind::File => PickWords::LoadFile,
        PickerKind::Command => PickWords::LoadCommand,
    }
    .text(l)
}

// Why: an empty list's one line: its title, then where to fill it.
#[must_use]
pub(crate) fn empty(l: Locale, kind: PickerKind) -> String {
    let (title, next) = match kind {
        PickerKind::Model => (PickWords::EmptyModel, PickWords::NextModel),
        PickerKind::Mode => (PickWords::EmptyMode, PickWords::NextMode),
        PickerKind::Agent => (PickWords::EmptyAgent, PickWords::NextAgent),
        PickerKind::Project => (PickWords::EmptyProject, PickWords::NextProject),
        PickerKind::Session => (PickWords::EmptySession, PickWords::NextSession),
        PickerKind::File => (PickWords::EmptyFile, PickWords::NextFile),
        PickerKind::Command => (PickWords::EmptyCommand, PickWords::NextCommand),
    };
    PickWords::EmptyLine.say(l, &[("title", title.text(l)), ("next", next.text(l))])
}

#[must_use]
pub(crate) fn no_match(l: Locale, query: &str) -> String {
    PickWords::NoMatch.say(l, &[("query", query.trim())])
}

#[cfg(test)]
mod tests {
    use systemprompt_ui_components::locale::parity::assert_parity;

    use super::PickWords;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PickWords>();
    }
}
