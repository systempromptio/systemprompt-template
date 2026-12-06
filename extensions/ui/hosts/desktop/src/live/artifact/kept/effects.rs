//! The kept-artifact jobs carried out on the tokio side, over a seam built
//! from the signed-in person: their Drive client and a broker holding the
//! account's bridge bearer and the person's ui bearer. Each answer is posted
//! back to the window; with no person signed in a job answers withheld.

use std::time::Duration;

use super::super::super::Event;
use super::super::super::runner::ServiceLink;
use super::broker::Refusal;
use super::record::{FILE, load, save};
use super::seam::KeptSeam;
use super::wire::wire;
use super::{KeptEffect, KeptHeard, keep, listing, live};

pub(crate) async fn carry(seam: &dyn KeptSeam, effect: KeptEffect) -> Option<KeptHeard> {
    match effect {
        KeptEffect::List(job) => {
            let session = job.session.clone();
            Some(KeptHeard::Listed {
                session,
                found: listing::list(seam, job).await,
            })
        },
        KeptEffect::Keep(job) => {
            let (row, session, write_version) =
                (job.row.clone(), job.session.clone(), job.write_version);
            let result = keep::keep(seam, *job).await.map(Box::new);
            Some(KeptHeard::Kept {
                row,
                session,
                write_version,
                result,
            })
        },
        KeptEffect::Live(job) => {
            let (outcome, made_context) = live::run_owned(seam, &job).await;
            Some(KeptHeard::Live {
                outcome,
                made_context,
                row: job.row,
                document: job.document,
            })
        },
        KeptEffect::LoadBook | KeptEffect::Save(_) | KeptEffect::Wake(_) => None,
    }
}

fn unserved(effect: KeptEffect, refusal: Refusal) -> Option<KeptHeard> {
    match effect {
        KeptEffect::List(job) => Some(KeptHeard::Listed {
            session: job.session,
            found: Vec::new(),
        }),
        KeptEffect::Keep(job) => Some(KeptHeard::Kept {
            row: job.row,
            session: job.session,
            write_version: job.write_version,
            result: Err(refusal),
        }),
        KeptEffect::Live(job) => Some(KeptHeard::Live {
            row: job.row,
            document: job.document,
            outcome: live::LiveOutcome::Refused(super::refusal::of(refusal)),
            made_context: None,
        }),
        KeptEffect::LoadBook | KeptEffect::Save(_) | KeptEffect::Wake(_) => None,
    }
}

pub(crate) fn run_effect(link: &'static ServiceLink, effect: KeptEffect) {
    let file = link.services.paths.state.join(FILE);
    match effect {
        KeptEffect::LoadBook => {
            link.blocking_task("kept book load", move || {
                link.post(Event::Kept(super::KeptNews(KeptHeard::Book(load(&file)))));
            });
        },
        KeptEffect::Save(book) => {
            link.blocking_task("kept book save", move || {
                if let Err(error) = save(&file, &book) {
                    tracing::warn!(%error, "the kept-artifact record could not be written");
                }
            });
        },
        KeptEffect::Wake(ms) => {
            link.follow_task("kept wake", async move {
                tokio::time::sleep(Duration::from_millis(ms)).await;
                link.post(Event::Kept(super::KeptNews(KeptHeard::Tick)));
            });
        },
        job => {
            link.spawn_task("kept artifact", async move {
                let heard = match wire(&link.services).await {
                    Ok(wire) => carry(&wire, job).await,
                    Err(refusal) => unserved(job, refusal),
                };
                if let Some(heard) = heard {
                    link.post(Event::Kept(super::KeptNews(heard)));
                }
            });
        },
    }
}
