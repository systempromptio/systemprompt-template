//! What an Artifacts call heard back, taken into the section: the kept list
//! built into rows (a copy of a session artifact this chat names attaches to
//! it, any other document is a row of its own), a live read, a write landed
//! with its island kept, and every other answer as the section's own. A
//! refusal is felt; a landed write and an action that ran are too.

use systemprompt_ui_sections::artifact::{ArtifactAnswer, KeptItem, KeptRef, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::PhoneState;
use super::{auto, kept_doc};
use crate::live::artifact::{ArtifactNews, Found, doc_row, source, wire_body};
use crate::platform::HapticKind;

fn row_of(s: &PhoneState, found: &Found) -> RowRef {
    found
        .island
        .provenance
        .as_ref()
        .map(|p| RowRef(p.artifact_id.clone()))
        .filter(|row| s.artifacts.section.get(row).is_some())
        .unwrap_or_else(|| doc_row(&found.document))
}

fn listed(s: &mut PhoneState, conversation: RowRef, found: Vec<Found>) {
    if s.artifacts.section.conversation.as_ref() != Some(&conversation) {
        return;
    }
    let mut items = Vec::new();
    let mut reads = Vec::new();
    let mut opened = Vec::new();
    for f in found {
        let id = row_of(s, &f);
        let (view, permissions) = (f.live.0.as_ref(), f.live.1.as_ref());
        let src = source::source(&f.island, view, permissions);
        let consent = source::consent(src.as_ref(), permissions);
        let actions = source::actions(&f.island, view, permissions);
        items.push(KeptItem {
            id: id.clone(),
            title: f.island.title.clone(),
            body: wire_body(&f.island.body),
            kept: KeptRef {
                document: f.document.clone(),
                revision: f.revision.clone(),
                folder: None,
            },
            pinned: false,
            source: src.clone(),
            actions: actions.clone(),
            stamp: None,
        });
        opened.push((id.clone(), f.document.clone(), src.clone(), consent));
        if let Some(refusal) = f.unread {
            reads.push(ArtifactAnswer::LiveRefused {
                id: id.clone(),
                refusal,
            });
        }
        if src.is_some() {
            reads.push(ArtifactAnswer::LiveRead {
                id,
                source: src,
                consent,
                actions,
            });
        }
        s.artifacts.islands.insert(f.document, f.island);
    }
    answer(
        s,
        ArtifactAnswer::KeptListed {
            conversation,
            items,
        },
    );
    for read in reads {
        answer(s, read);
    }
    let kept: Vec<Option<String>> = s
        .artifacts
        .refs
        .iter()
        .map(|l| kept_doc(s, &l.id))
        .collect();
    for (line, kept) in s.artifacts.refs.iter_mut().zip(kept) {
        line.kept = kept;
    }
    for (id, document, src, consent) in opened {
        if let Some(island) = s.artifacts.islands.get(&document).cloned() {
            auto::on_open(s, (&id, &document), &island, (src.as_ref(), consent));
        }
    }
}

fn written(s: &mut PhoneState, id: RowRef, document: String, revision: String) {
    let Some((island, base_version)) = s.artifacts.pending.remove(&id) else {
        return;
    };
    s.artifacts.islands.insert(document.clone(), island);
    let kept = KeptRef {
        document,
        revision: Some(revision),
        folder: None,
    };
    answer(
        s,
        ArtifactAnswer::Kept {
            id: id.clone(),
            kept,
        },
    );
    s.platform.haptic(HapticKind::Commit);
    answer(
        s,
        ArtifactAnswer::Written {
            id,
            version: base_version + 1,
        },
    );
}

// Why: an action that ran or was refused closes the sheet that asked for it.
fn settle_sheet(s: &mut PhoneState, id: &RowRef) {
    if s.artifacts
        .asking
        .as_ref()
        .is_some_and(|a| a.artifact == *id)
    {
        s.artifacts.asking = None;
    }
}

fn heard(s: &mut PhoneState, heard: ArtifactAnswer) {
    match &heard {
        ArtifactAnswer::ActionRan { id, .. } => {
            settle_sheet(s, id);
            s.platform.haptic(HapticKind::Commit);
        },
        ArtifactAnswer::LiveRefused { id, .. } => {
            settle_sheet(s, id);
            s.platform.haptic(HapticKind::Refused);
        },
        ArtifactAnswer::WriteRefused { id, .. } => {
            s.artifacts.pending.remove(id);
            s.platform.haptic(HapticKind::Refused);
        },
        ArtifactAnswer::Refused { .. } => s.platform.haptic(HapticKind::Refused),
        _ => {},
    }
    answer(s, heard);
}

impl PhoneState {
    pub fn artifact_news(&mut self, news: ArtifactNews) {
        match news {
            ArtifactNews::Answer(said) => heard(self, said),
            ArtifactNews::Listed {
                conversation,
                found,
            } => listed(self, conversation, found),
            ArtifactNews::Read {
                id,
                document,
                view,
                permissions,
            } => {
                let Some(island) = self.artifacts.islands.get(&document) else {
                    return;
                };
                let permissions = permissions.as_deref();
                let src = source::source(island, Some(&view), permissions);
                let consent = source::consent(src.as_ref(), permissions);
                let actions = source::actions(island, Some(&view), permissions);
                answer(
                    self,
                    ArtifactAnswer::LiveRead {
                        id,
                        source: src,
                        consent,
                        actions,
                    },
                );
            },
            ArtifactNews::Written {
                id,
                document,
                revision,
            } => {
                written(self, id, document, revision);
            },
            ArtifactNews::Said(said) => super::port::say_once(self, said),
        }
    }
}
