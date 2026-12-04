//! The Brain page model, drawn from the destination's state.

use chrono::{DateTime, Utc};
use systemprompt_harness::client::screen::brain::{BrainFailure, Load};
use systemprompt_models::brain::FactStatus;
use systemprompt_ui_views::brain::{
    BLOAT_ANALYSIS, BrainLink, BrainPage, Dispute, FactActs, FactOpen, FactRow, FilterChip,
    GraphPanel, Place, ProposalQueue, Replay, SubjectOpen,
};
use systemprompt_ui_views::components::locale::Locale;

use super::brain::{BrainState, LABEL, row};
use super::brain_rows::{body, card, fact_row, map_load};
use super::brain_views_rows::{
    dispute, kind_info, kind_name_of, overview, recall_days, recall_open, replay, subject_graph,
    topic_info,
};

impl BrainState {
    pub(super) fn kind_title(&self, id: &str) -> String {
        kind_name_of(self.reads.kinds.ready().map(Vec::as_slice), id)
    }

    fn disputes(&self, now: DateTime<Utc>) -> Load<Vec<Dispute>> {
        map_load(&self.reads.disputes, |d| {
            d.iter()
                .map(|v| {
                    let can = self
                        .governs
                        .get(&v.fact_id)
                        .copied()
                        .unwrap_or_else(|| self.admin());
                    dispute(v, now, can)
                })
                .collect()
        })
    }

    pub(super) fn row_of(
        &self,
        fact: &systemprompt_models::brain::BrainFact,
        now: DateTime<Utc>,
    ) -> FactRow {
        let mut shown = fact_row(fact, now);
        shown.kind_name = self.kind_title(fact.kind.as_str());
        let governs = self.can_govern(&fact.id);
        shown.can_govern = governs;
        shown.can_confirm &= governs;
        shown.can_remove &= governs;
        shown
    }

    fn queue(&self, now: DateTime<Utc>) -> ProposalQueue {
        let cards = map_load(&self.inbox.proposals, |_| {
            self.inbox.open().map(|p| card(p, now)).collect()
        });
        ProposalQueue {
            cards,
            pending: self
                .inbox
                .pending
                .as_ref()
                .map(|(id, d)| (row(id.as_str()), *d)),
            outcome: self.decided.clone().zip(self.inbox.outcome),
        }
    }

    fn acts(&self, now: DateTime<Utc>) -> FactActs {
        let Some(detail) = self.detail.as_ref() else {
            return FactActs::default();
        };
        let known = self.known_fact(&detail.id);
        let governs = known.is_some_and(|f| self.can_govern(&f.id));
        let at = |r: &Option<systemprompt_ui_views::transcript::RowRef>| {
            r.as_ref().is_some_and(|r| r.0 == detail.id.as_str())
        };
        FactActs {
            row: known.map(|f| self.row_of(f, now)),
            acting: self
                .acting
                .as_ref()
                .filter(|(id, _)| *id == detail.id)
                .map(|(_, a)| *a),
            refused: self
                .refused
                .as_ref()
                .filter(|(id, ..)| *id == detail.id)
                .map(|(.., f)| *f),
            removing: at(&self.removing),
            disputing: at(&self.disputing),
            can_erase: governs,
            can_edit: governs,
            erasing: at(&self.erasing),
            editing: self
                .editing
                .as_ref()
                .filter(|id| **id == detail.id)
                .map(|_| self.edit_form.clone()),
        }
    }

    fn open_fact(&self, now: DateTime<Utc>) -> Option<FactOpen> {
        let detail = self.detail.as_ref()?;
        let title = self.known_fact(&detail.id).map_or_else(
            || LABEL.to_owned(),
            |f| format!("{} · {}", self.kind_title(f.kind.as_str()), f.subject.id),
        );
        Some(FactOpen {
            locale: Locale::En,
            id: row(detail.id.as_str()),
            title,
            body: map_load(&detail.fact, |fact| {
                let mut shown = body(fact, &detail.timeline, now);
                if let Some(kind) = shown.fields.iter_mut().find(|(name, _)| name == "Kind") {
                    kind.1 = self.kind_title(fact.kind.as_str());
                }
                shown
            }),
            why: self.why.clone(),
            acts: self.acts(now),
        })
    }

    #[must_use]
    pub fn link(&self) -> BrainLink {
        let unreachable = |load: Option<BrainFailure>| load == Some(BrainFailure::Unreachable);
        let failed = |facts: &Load<_>| match facts {
            Load::Failed(failure) => Some(*failure),
            _ => None,
        };
        let proposals = match &self.inbox.proposals {
            Load::Failed(failure) => Some(*failure),
            _ => None,
        };
        if unreachable(failed(&self.listing.facts)) || unreachable(proposals) {
            BrainLink::Offline { saved: None }
        } else {
            BrainLink::Online
        }
    }

    fn facts(&self, now: DateTime<Utc>) -> Load<Vec<FactRow>> {
        let source = self
            .searched
            .as_ref()
            .map_or(&self.listing.facts, |s| &s.hits);
        map_load(source, |facts| {
            facts.iter().map(|f| self.row_of(f, now)).collect()
        })
    }

    fn panel(&self, now: DateTime<Utc>) -> GraphPanel {
        GraphPanel {
            graph: map_load(&self.reads.graph, subject_graph),
            open: self.reads.subject.as_ref().map(|s| SubjectOpen {
                id: row(s.subject.to_string()),
                label: s.label.clone(),
                facts: map_load(&s.facts, |facts| {
                    facts.iter().map(|f| self.row_of(f, now)).collect()
                }),
            }),
            ..self.panel.clone()
        }
    }

    #[must_use]
    pub fn model(&self, admitted: bool, now: DateTime<Utc>) -> BrainPage {
        let filter = &self.listing.filter;
        let awaiting = self.review_count(now);
        BrainPage {
            locale: Locale::En,
            availability: self.availability(admitted),
            link: self.link(),
            facts: self.facts(now),
            kinds: self.kinds.clone(),
            kind_list: self
                .reads
                .kinds
                .ready()
                .map(|k| k.iter().map(kind_info).collect())
                .unwrap_or_default(),
            topics: self
                .reads
                .topics
                .ready()
                .map(|t| t.iter().map(topic_info).collect())
                .unwrap_or_default(),
            topic: self.topic.clone(),
            tab: self.tab,
            disputing: self.disputing.clone(),
            overview: map_load(&self.reads.overview, |o| {
                overview(o, awaiting, self.reads.kinds.ready().map(Vec::as_slice))
            }),
            recalls: map_load(&self.reads.recalls, |r| recall_days(r, now)),
            recalls_more: self.reads.recalls_next.is_some(),
            audience: self.audience,
            open_recall: self
                .reads
                .recall
                .as_ref()
                .map(|(id, load)| (row(id.as_str()), map_load(load, recall_open))),
            disputes: self.disputes(now),
            resolving: self.resolving.clone(),
            replay: self.reads.replay.as_ref().map(|(id, load)| Replay {
                id: row(id.as_str()),
                report: map_load(load, replay),
            }),
            form: self.form.clone(),
            admin: self.admin(),
            filters: FactStatus::ALL
                .into_iter()
                .map(|s| FilterChip {
                    id: row(s.as_str()),
                    label: s.as_str().to_owned(),
                    on: filter.has_status(s),
                })
                .collect(),
            searching: self.searched.is_some() || filter.kind.is_some() || filter.subject.is_some(),
            more: self.searched.is_none() && self.listing.next.is_some(),
            selected: self.listing.selected.as_ref().map(|id| row(id.as_str())),
            queue: self.queue(now),
            open: self.open_fact(now),
            invalid_search: self.invalid_search.clone(),
            place: Place::Pane,
            layout: self.layout,
            acting: self
                .acting
                .as_ref()
                .map(|(id, action)| (row(id.as_str()), *action)),
            refused: self
                .refused
                .as_ref()
                .map(|(id, action, failure)| (row(id.as_str()), *action, *failure)),
            removing: self.removing.clone(),
            graph: self.graph.clone(),
            subjects: self.panel(now),
            find: self.find.clone(),
        }
    }

    #[must_use]
    pub fn review_count(&self, now: DateTime<Utc>) -> usize {
        let due = self
            .listing
            .facts
            .ready()
            .into_iter()
            .flatten()
            .filter(|f| {
                !f.status.is_terminal() && (f.status == FactStatus::Stale || f.is_review_due(now))
            })
            .count();
        let proposals = if self.admin() {
            self.inbox
                .open()
                .filter(|p| p.analysis != BLOAT_ANALYSIS)
                .count()
        } else {
            0
        };
        let disputes = match (&self.reads.disputes, &self.reads.overview) {
            (Load::Ready(listed), _) => listed.len(),
            (_, Load::Ready(view)) => usize::try_from(view.open_disputes).unwrap_or_default(),
            _ => 0,
        };
        disputes + due + proposals
    }
}
