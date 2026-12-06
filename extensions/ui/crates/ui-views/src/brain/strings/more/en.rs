//! The Brain's words for its wired reads and governing actions, in English.

use super::MoreWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: MoreWords) -> &'static str {
    match key {
        MoreWords::ReadRefused => {
            "Your account may not see this part of the Brain; an administrator decides who reads it."
        },
        MoreWords::OverviewIntro => "How much your team's agents know and whether they use it.",
        MoreWords::RecalledRecently => "Recalled, 30 days",
        MoreWords::Disputed => "Disputed",
        MoreWords::ColFacts => "Live facts",
        MoreWords::NeverRecalledTitle => "{{kind}}: never recalled",
        MoreWords::NeverRecalledWhy => {
            "These facts are live, but no agent session has been given one yet. Recall may be holding them back, or no session asks about their subjects."
        },
        MoreWords::NeverRecalledNext => {
            "Open its facts and read Why it is recalled on one of them."
        },
        MoreWords::OpenItsFacts => "Open its facts",
        MoreWords::InUse => "In use",
        MoreWords::OverviewEmptyTitle => "Nothing known yet",
        MoreWords::FactsIntro => "Find a fact, see where it came from and act on it.",
        MoreWords::GraphIntro => {
            "The subjects your facts are about, and the links facts draw between them."
        },
        MoreWords::GraphEmptyTitle => "No links yet",
        MoreWords::GraphEmpty => {
            "Links come from facts whose fields name another subject, such as a decision that names its client. When such facts exist, they appear here."
        },
        MoreWords::SubjectsOne => "{{count}} subject",
        MoreWords::SubjectsOther => "{{count}} subjects",
        MoreWords::LinksOne => "{{count}} link",
        MoreWords::LinksOther => "{{count}} links",
        MoreWords::GraphCount => "{{subjects}}, {{links}}",
        MoreWords::GraphCountCut => "{{subjects}}, {{links}}; showing the most connected",
        MoreWords::Unsorted => "No kind",
        MoreWords::GraphFind => "Find a subject",
        MoreWords::GraphFindHint => "Find a subject by name or kind:id",
        MoreWords::Depth => "How far to look",
        MoreWords::DepthOne => "Neighbours",
        MoreWords::DepthTwo => "Two steps",
        MoreWords::Layout => "Arrangement",
        MoreWords::Clustered => "By kind",
        MoreWords::Radial => "Radial",
        MoreWords::Fit => "Fit to view",
        MoreWords::GraphFilters => "Narrow the graph",
        MoreWords::SubjectFacts => "Facts about this subject",
        MoreWords::SubjectNone => "No facts you can see are about this subject.",
        MoreWords::BackToGraph => "Back to the graph",
        MoreWords::ActivityIntro => {
            "What the Brain gave each agent session, and what it held back."
        },
        MoreWords::CorrectedWord => "The agent corrected it",
        MoreWords::CitedWord => "The agent cited it",
        MoreWords::MoreRecalls => "Load earlier recalls",
        MoreWords::NothingHeld => "Nothing was held back.",
        MoreWords::NothingGiven => "No facts were given.",
        MoreWords::FactsHeld => "{{count}} facts",
        MoreWords::Resolve => "Resolve",
        MoreWords::ResolveAsk => {
            "Decide this dispute. Upholding it retires the fact. Dismissing it confirms the fact again once no other dispute about it is open."
        },
        MoreWords::ResolveNote => "Note for the record (optional)",
        MoreWords::Uphold => "Uphold: retire the fact",
        MoreWords::Dismiss => "Dismiss: the fact stands",
        MoreWords::Resolving => "Resolving…",
        MoreWords::Cancel => "Cancel",
        MoreWords::ResolveRefused => "The dispute was not resolved",
        MoreWords::DisputeSaid => "{{kind}}: {{reason}}",
        MoreWords::Replay => "Replay the last 30 days",
        MoreWords::ReplayTitle => "What the current rules did over the last 30 days",
        MoreWords::ReplaySaid => {
            "Events read again with the current rules over the last 30 days: {{events}}. They would create {{create}}, revise {{revise}} and dispute {{dispute}} facts; {{unchanged}} stay as they are. Nothing was changed."
        },
        MoreWords::ReplayFailed => "Could not replay: {{skipped}}.",
        MoreWords::Close => "Close",
        MoreWords::FieldOptional => "{{label}} (optional)",
        MoreWords::HintDate => "A date, as 2026-12-31",
        MoreWords::HintNumber => "A number",
        MoreWords::HintEntity => "Another subject this fact links to, as kind:id",
        MoreWords::HintChoice => "One of the values this kind declares",
        MoreWords::Yes => "Yes",
        MoreWords::No => "No",
        MoreWords::FixedField => "{{label}} (names the fact, cannot change)",
        MoreWords::FormSubjectOf => "Which {{subject}} it is about",
        MoreWords::FormPickKind => "Pick the kind of fact first; its fields follow.",
        MoreWords::EditFields => "Edit fields",
        MoreWords::SaveFields => "Save fields",
        MoreWords::Saving => "Saving…",
        MoreWords::Erase => "Erase",
        MoreWords::Erasing => "Erasing…",
        MoreWords::EraseAsk => {
            "Erase this fact permanently? It is deleted and can never be recorded again. This cannot be undone."
        },
        MoreWords::EraseYes => "Erase for good",
        MoreWords::EditRefused => "The fields were not saved",
        MoreWords::CmdMoreRecalls => "Brain: load earlier recalls",
        MoreWords::CmdTopic => "Brain: filter facts by this topic",
        MoreWords::CmdGraphKind => "Brain graph: show this kind only",
        MoreWords::CmdGraphTopic => "Brain graph: show this topic only",
        MoreWords::CmdDepthOne => "Brain graph: neighbours only",
        MoreWords::CmdDepthTwo => "Brain graph: two steps out",
        MoreWords::CmdClustered => "Brain graph: arrange by kind",
        MoreWords::CmdRadial => "Brain graph: arrange radially",
        MoreWords::CmdGraphFind => "Brain graph: find a subject",
        MoreWords::CmdGraphFit => "Brain graph: fit to view",
        MoreWords::CmdGraphPickClose => "Brain graph: close the picker",
        MoreWords::CmdCloseSubject => "Brain graph: close the subject",
        MoreWords::CmdAskResolve => "Brain: resolve this dispute",
        MoreWords::CmdUphold => "Brain: uphold the dispute and retire the fact",
        MoreWords::CmdDismiss => "Brain: dismiss the dispute, the fact stands",
        MoreWords::CmdCancelResolve => "Brain: stop resolving",
        MoreWords::CmdReplay => "Brain: replay the last 30 days with the current rules",
        MoreWords::CmdCloseReplay => "Brain: close the replay",
        MoreWords::CmdAskErase => "Brain: erase this fact",
        MoreWords::CmdErase => "Brain: erase this fact for good",
        MoreWords::CmdEditFields => "Brain: edit this fact's fields",
        MoreWords::CmdSaveFields => "Brain: save the fields",
        MoreWords::CmdCancelEdit => "Brain: stop editing fields",
        MoreWords::CmdFormFlag => "Brain: switch this field of the new fact",
        MoreWords::CmdEditFlag => "Brain: switch this field of the fact",
        MoreWords::Today => "Today",
        MoreWords::Yesterday => "Yesterday",
        MoreWords::AllStatuses => "All",
        MoreWords::FactsHeldOne => "{{count}} fact",
        MoreWords::SessionLine => "Session {{session}}",
        MoreWords::OpenKindFacts => "Open a kind's facts",
        MoreWords::KindRates => "Cited {{cited}}, corrected {{corrected}}",
        MoreWords::TabTaxonomy => "Taxonomy",
        MoreWords::CmdTabTaxonomy => "Brain: show the taxonomy",
        MoreWords::TaxonomyIntro => {
            "How the Brain is organised: the kinds of fact it holds, the topics they fall under and how kinds link to each other."
        },
        MoreWords::TaxonomyKinds => "Kinds",
        MoreWords::ColWhat => "What it holds",
        MoreWords::NeverWord => "Never",
        MoreWords::TaxonomyTopics => "Topics",
        MoreWords::TopicsEmpty => "No topics are declared.",
        MoreWords::TaxonomyLinks => "How kinds link",
        MoreWords::LinksEmpty => "No fact links one kind to another yet.",
        MoreWords::KindLink => "{{from}} → {{to}}",
        MoreWords::LinkVia => "Through {{field}}",
        MoreWords::TaxonomyGaps => {
            "Synonyms, importance weights and topic audiences are not shown here yet."
        },
        MoreWords::KindPick => "Kind",
        MoreWords::TopicPick => "Topic",
        MoreWords::AllKinds => "All kinds",
        MoreWords::AllTopics => "All topics",
        MoreWords::PickedKind => "Kind: {{name}}",
        MoreWords::PickedTopic => "Topic: {{name}}",
        MoreWords::ActiveFilters => "Showing only",
        MoreWords::Summary => "Summary",
        MoreWords::SubjectWord => "Subject",
        MoreWords::History => "History",
        MoreWords::EnteredBy => "Entered by {{name}}",
        MoreWords::EnteredByTeam => "Entered by a team member",
        MoreWords::ByTeammate => "A team member",
        MoreWords::ByBrain => "The Brain",
        MoreWords::MoreActions => "More actions",
        MoreWords::FieldDays => "{{count}} days",
        MoreWords::GoneFact => "A fact that has since been removed or is outside what you can read",
        MoreWords::GoneTitle => "This fact is not available",
        MoreWords::GoneCause => {
            "It may have been erased or replaced since, or it belongs to a project or group your account does not read. Being an administrator does not widen what the Brain shows you."
        },
        MoreWords::RecallGroupOne => "{{count}} recall in this session",
        MoreWords::RecallGroupOther => "{{count}} recalls in this session",
        MoreWords::KindsByFacts => "Kinds by live facts",
        MoreWords::NeverRecalledHead => "Never recalled",
    }
}
