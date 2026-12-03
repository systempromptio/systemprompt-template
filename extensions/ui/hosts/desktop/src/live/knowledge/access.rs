//! The open document's access panel as this window holds it, drawn as the
//! views' panel: the grants with where each comes from, inheritance, what
//! is being saved or failed, and one person's effective access explained.

use systemprompt_models::knowledge::exchange::{KnowledgePerson, KnowledgeTarget};
use systemprompt_models::knowledge::{
    KnowledgeAccessPanel, KnowledgeLevel, KnowledgeSubject, KnowledgeSubjectKind,
};
use systemprompt_ui_views::components::locale::{Catalogue, Locale};
use systemprompt_ui_views::components::mention_field::{MentionState, Person};
use systemprompt_ui_views::knowledge::access::{
    AccessExplanation, AccessGrantLine, AccessPhase, ExplainStep, ExplainVia, GrantLevel,
    GrantSource, GrantSubject, GrantSubjectKind, KnowledgeAccessView, KnowledgeGrantTarget,
};
use systemprompt_ui_views::transcript::RowRef;

use super::KnowledgeState;
use super::effect::KnowledgeProblem;
use super::words::KnowledgeHostWords as W;

/// The access panel as this window holds it.
#[derive(Debug, Default)]
pub struct AccessDesk {
    pub open: bool,
    pub target: Option<KnowledgeTarget>,
    pub panel: Option<KnowledgeAccessPanel>,
    // Why: the panel before a change drawn ahead of the instance, put back
    // when the instance refuses it.
    pub before: Option<KnowledgeAccessPanel>,
    pub problem: Option<KnowledgeProblem>,
    pub failure: Option<KnowledgeProblem>,
    pub levels_open: Option<RowRef>,
    pub kind: GrantSubjectKind,
    pub kinds_open: bool,
    pub pending: Vec<RowRef>,
    pub adding: bool,
    pub asking_inherit_off: bool,
    pub explain: Option<RowRef>,
    pub add: MentionState,
    pub asked: String,
    pub people: Vec<KnowledgePerson>,
}

#[must_use]
pub(super) const fn grant_level(level: KnowledgeLevel) -> GrantLevel {
    match level {
        KnowledgeLevel::NoAccess => GrantLevel::NoAccess,
        KnowledgeLevel::Read => GrantLevel::Read,
        KnowledgeLevel::Write => GrantLevel::Write,
        KnowledgeLevel::Manage => GrantLevel::Manage,
    }
}

#[must_use]
pub(super) const fn wire_level(level: GrantLevel) -> KnowledgeLevel {
    match level {
        GrantLevel::NoAccess => KnowledgeLevel::NoAccess,
        GrantLevel::Read => KnowledgeLevel::Read,
        GrantLevel::Write => KnowledgeLevel::Write,
        GrantLevel::Manage => KnowledgeLevel::Manage,
    }
}

#[must_use]
pub(super) const fn wire_kind(kind: GrantSubjectKind) -> KnowledgeSubjectKind {
    match kind {
        GrantSubjectKind::User => KnowledgeSubjectKind::User,
        GrantSubjectKind::Role => KnowledgeSubjectKind::Role,
        GrantSubjectKind::Group => KnowledgeSubjectKind::Group,
    }
}

const fn view_kind(kind: KnowledgeSubjectKind) -> GrantSubjectKind {
    match kind {
        KnowledgeSubjectKind::User => GrantSubjectKind::User,
        KnowledgeSubjectKind::Role => GrantSubjectKind::Role,
        KnowledgeSubjectKind::Group => GrantSubjectKind::Group,
    }
}

impl AccessDesk {
    #[must_use]
    pub fn name_of(&self, subject: &KnowledgeSubject) -> String {
        self.people
            .iter()
            .find(|p| subject.kind == KnowledgeSubjectKind::User && p.id.as_str() == subject.id)
            .map_or_else(|| subject.id.clone(), |p| p.name.clone())
    }

    #[must_use]
    pub fn found(&self) -> Vec<Person> {
        self.people
            .iter()
            .map(|p| Person {
                id: p.id.as_str().to_owned(),
                name: p.name.clone(),
            })
            .collect()
    }

    fn subject(&self, subject: &KnowledgeSubject) -> GrantSubject {
        GrantSubject {
            kind: view_kind(subject.kind),
            id: subject.id.clone(),
            name: self.name_of(subject),
        }
    }
}

#[must_use]
pub(super) fn row_of(subject: &KnowledgeSubject) -> RowRef {
    RowRef(format!("{}-{}", subject.kind.as_db(), subject.id))
}

fn grants(desk: &AccessDesk, panel: &KnowledgeAccessPanel, from: &str) -> Vec<AccessGrantLine> {
    let own = panel.own.iter().map(|g| AccessGrantLine {
        subject: desk.subject(&g.subject),
        level: grant_level(g.level),
        source: GrantSource::Own,
    });
    let inherited = panel.inherited.iter().map(|g| AccessGrantLine {
        subject: desk.subject(&g.subject),
        level: grant_level(g.level),
        source: GrantSource::Inherited {
            from: from.to_owned(),
        },
    });
    own.chain(inherited).collect()
}

fn explanation(
    desk: &AccessDesk,
    panel: &KnowledgeAccessPanel,
    row: &RowRef,
    from: &str,
) -> Option<AccessExplanation> {
    let own = panel.own.iter().find(|g| &row_of(&g.subject) == row);
    let inherited = panel.inherited.iter().find(|g| &row_of(&g.subject) == row);
    let subject = own
        .map(|g| &g.subject)
        .or_else(|| inherited.map(|g| &g.subject))?;
    let mut steps = Vec::new();
    if let Some(g) = inherited {
        steps.push(ExplainStep {
            via: ExplainVia::Inherited {
                from: from.to_owned(),
            },
            level: grant_level(g.level),
        });
    }
    if let Some(g) = own {
        let via = if g.level == KnowledgeLevel::NoAccess && inherited.is_some() {
            ExplainVia::Cut {
                from: from.to_owned(),
            }
        } else {
            ExplainVia::Own
        };
        steps.push(ExplainStep {
            via,
            level: grant_level(g.level),
        });
    }
    let level = panel
        .effective
        .iter()
        .find(|e| &e.subject == subject)
        .map(|e| grant_level(e.level))
        .or_else(|| steps.last().map(|s| s.level));
    Some(AccessExplanation {
        row: row.clone(),
        person: desk.name_of(subject),
        level,
        steps,
    })
}

fn phase(desk: &AccessDesk, locale: Locale) -> AccessPhase {
    match (desk.problem, desk.panel.is_some()) {
        (Some(KnowledgeProblem::Offline), true) => AccessPhase::Offline {
            saved: W::LastCopy.text(locale).to_owned(),
        },
        (Some(KnowledgeProblem::Denied), _) => AccessPhase::Refused,
        (Some(problem), _) => AccessPhase::Failed {
            cause: problem.words().text(locale).to_owned(),
        },
        (None, true) => AccessPhase::Ready,
        (None, false) => AccessPhase::Loading,
    }
}

#[must_use]
pub fn access_view(state: &KnowledgeState, locale: Locale) -> KnowledgeAccessView {
    let desk = &state.access;
    let read = state.doc.read.as_ref();
    let name = read.map(|r| r.variant.title.clone()).unwrap_or_default();
    let space = read
        .and_then(|r| state.space(r.document.space.as_str()))
        .map(|s| s.space.name.clone())
        .unwrap_or_default();
    let parent = read
        .and_then(|r| r.document.parent.as_ref())
        .and_then(|p| state.entry(p.as_str()))
        .map_or_else(|| space.clone(), |(_, e)| e.title.clone());
    let mut view = KnowledgeAccessView::new(name, space, locale);
    view.target = KnowledgeGrantTarget::Document {
        parent: parent.clone(),
    };
    view.phase = phase(desk, locale);
    view.levels_open.clone_from(&desk.levels_open);
    view.kind = desk.kind;
    view.kinds_open = desk.kinds_open;
    view.pending.clone_from(&desk.pending);
    view.adding = desk.adding;
    view.failure = desk.failure.map(|p| p.words().text(locale).to_owned());
    view.asking_inherit_off = desk.asking_inherit_off;
    if let Some(panel) = &desk.panel {
        view.inherit = panel.inherit_access;
        view.mine = panel.caller_level.map(grant_level);
        view.grants = grants(desk, panel, &parent);
        view.explanation = desk
            .explain
            .as_ref()
            .and_then(|row| explanation(desk, panel, row, &parent));
    }
    view
}
