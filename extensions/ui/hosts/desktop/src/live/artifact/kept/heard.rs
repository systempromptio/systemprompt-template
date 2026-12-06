//! What the kept-artifact jobs report, taken into the section: the record
//! file's first read, the chat's kept list, a Keep landed or refused, and each
//! live step's outcome. A refreshed body is held here and in the section only;
//! a binding's freshness ages it on the window's own clock.

use systemprompt_ui_sections::artifact::{ArtifactAnswer, KeptItem, KeptRef, answer};
use systemprompt_ui_sections::row::RowRef;

use super::super::super::LiveApp;
use super::super::port::Port;
use super::heard_live::live;
use super::keep_refused::refused;
use super::listing::Found;
use super::requests::{list, save};
use super::{KeptHeard, KeptRecord, Landed, auto, convert, doc_row, now_ms, source};

// Why: a copy of an artifact this chat holds attaches to it; any other
// document is a row of its own.
fn row_of(app: &LiveApp, session: &str, found: &Found) -> RowRef {
    found
        .island
        .provenance
        .as_ref()
        .filter(|p| p.session_id == session)
        .map(|p| RowRef(p.artifact_id.clone()))
        .filter(|row| app.transcript.artifacts.get(row).is_some())
        .unwrap_or_else(|| doc_row(&found.document))
}

fn listed(app: &mut LiveApp, session: String, found: Vec<Found>) {
    let mut items = Vec::new();
    let mut consents = Vec::new();
    let mut autos = Vec::new();
    for f in found {
        let row = row_of(app, &session, &f);
        let src = source::source(&f.island, f.view.as_ref(), f.permissions.as_ref());
        let consent = source::consent(src.as_ref(), f.permissions.as_ref());
        let actions = source::actions(&f.island, f.view.as_ref(), f.permissions.as_ref());
        let fresh = app.kept.live.get(&f.document).cloned();
        let chat = app.kept.book.chat_mut(&session);
        let pinned = chat.by_document(&f.document).is_some_and(|r| r.pinned);
        chat.upsert(KeptRecord {
            document: f.document.clone(),
            artifact: f.island.provenance.as_ref().map(|p| p.artifact_id.clone()),
            title: f.island.title.clone(),
            pinned,
            revision: f.revision.clone(),
        });
        items.push(KeptItem {
            id: row.clone(),
            title: f.island.title.clone(),
            body: fresh
                .as_ref()
                .map_or_else(|| convert::wire_body(&f.island.body), |l| l.body.clone()),
            kept: KeptRef {
                document: f.document.clone(),
                revision: f.revision.clone(),
                folder: None,
            },
            pinned,
            source: src.clone(),
            actions: actions.clone(),
            stamp: fresh.map(|l| l.stamp),
        });
        if let Some(binding) = auto::wanted(app, &f.document, &f.island, (src.as_ref(), consent)) {
            autos.push((row.clone(), f.document.clone(), binding));
        }
        if src.is_some() {
            consents.push((row, src, consent, actions));
        }
        app.kept.islands.insert(f.document, f.island);
    }
    save(app);
    answer(
        &mut Port(app),
        ArtifactAnswer::KeptListed {
            conversation: RowRef(session),
            items,
        },
    );
    for (id, source, consent, actions) in consents {
        answer(
            &mut Port(app),
            ArtifactAnswer::LiveRead {
                id,
                source,
                consent,
                actions,
            },
        );
    }
    for (row, document, binding) in autos {
        auto::refresh(app, row, document, binding);
    }
}

fn kept(
    app: &mut LiveApp,
    (row, session): (RowRef, String),
    write_version: Option<u32>,
    landed: Landed,
) {
    let chat = app.kept.book.chat_mut(&session);
    if chat.context.is_none() {
        chat.context.clone_from(&landed.context);
    }
    chat.upsert(KeptRecord {
        document: landed.document.clone(),
        artifact: landed
            .island
            .provenance
            .as_ref()
            .map(|p| p.artifact_id.clone()),
        title: landed.island.title.clone(),
        pinned: false,
        revision: Some(landed.revision.clone()),
    });
    save(app);
    let declared = landed.declared;
    app.kept
        .islands
        .insert(landed.document.clone(), landed.island);
    let kept = KeptRef {
        document: landed.document,
        revision: Some(landed.revision),
        folder: landed.folder,
    };
    answer(
        &mut Port(app),
        ArtifactAnswer::Kept {
            id: row.clone(),
            kept,
        },
    );
    if let Some(version) = write_version {
        answer(
            &mut Port(app),
            ArtifactAnswer::Written {
                id: row.clone(),
                version,
            },
        );
    }
    if declared {
        answer(&mut Port(app), ArtifactAnswer::Declared(row));
    }
}

fn tick(app: &mut LiveApp) {
    let now = now_ms();
    let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut app.kept.aging)
        .into_iter()
        .partition(|(_, at)| *at <= now);
    app.kept.aging = waiting;
    for (row, _) in due {
        answer(&mut Port(app), ArtifactAnswer::Aged(row));
    }
}

pub(crate) fn on_event(app: &mut LiveApp, heard: KeptHeard) {
    match heard {
        KeptHeard::Book(file) => {
            app.kept.book.merge_under(file);
            app.kept.loaded = true;
            if let Some(session) = app.kept.pending_list.take() {
                list(app, session);
            }
        },
        KeptHeard::Listed { session, found } => {
            if app.current().is_some_and(|s| s.to_string() == session) {
                listed(app, session, found);
            }
        },
        KeptHeard::Kept {
            row,
            session,
            write_version,
            result,
        } => match result {
            Ok(landed) => kept(app, (row, session), write_version, *landed),
            Err(refusal) => refused(app, row, write_version, refusal),
        },
        KeptHeard::Live {
            row,
            document,
            outcome,
            made_context,
        } => {
            let session = app.current().map(ToString::to_string);
            if let (Some(context), Some(session)) = (made_context, session) {
                let chat = app.kept.book.chat_mut(&session);
                if chat.context.is_none() {
                    chat.context = Some(context);
                    save(app);
                }
            }
            live(app, row, &document, outcome);
        },
        KeptHeard::Tick => tick(app),
    }
}
