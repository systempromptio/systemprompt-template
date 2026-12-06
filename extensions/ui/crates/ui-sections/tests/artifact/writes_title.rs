// A restore queued behind a write lands with its title, a refused chain
// keeps the title it had, and a failed tell no longer reads saved.

use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactIntent, ArtifactProblem, ArtifactRequest, EditOp,
    answer, dispatch,
};

use super::{Fake, holding, id, text};

fn two_versions() -> Fake {
    let mut fake = holding("t", text("a"));
    fake.state.hold(id("t"), "Second".to_owned(), 2, text("b"));
    if let Some(art) = fake.state.items.get_mut(&id("t")) {
        art.title = "Second".to_owned();
        art.version = 2;
        art.body = Some(text("b"));
    }
    fake
}

fn edit(fake: &mut Fake, op: EditOp) {
    dispatch(fake, ArtifactIntent::Edit { id: id("t"), op });
}

fn written(fake: &mut Fake, version: u32) {
    answer(
        fake,
        ArtifactAnswer::Written {
            id: id("t"),
            version,
        },
    );
}

fn title(fake: &Fake) -> String {
    fake.state
        .get(&id("t"))
        .map(|a| a.title.clone())
        .unwrap_or_default()
}

fn queue_restore(fake: &mut Fake) {
    edit(
        fake,
        EditOp::SetMarkdown {
            markdown: "c".into(),
        },
    );
    edit(fake, EditOp::Restore { version: 1 });
}

#[test]
fn a_queued_restore_lands_with_its_title() {
    let mut fake = two_versions();
    queue_restore(&mut fake);
    written(&mut fake, 3);
    let Some(ArtifactRequest::Write { title: sent, .. }) = fake.asked.last() else {
        panic!("the queued restore is written");
    };
    assert_eq!(sent.as_deref(), Some("t"));
    assert_eq!(title(&fake), "Second");
    written(&mut fake, 4);
    assert_eq!(title(&fake), "t");
}

#[test]
fn a_refused_chain_keeps_its_title_and_sends_no_queued_title() {
    let mut fake = two_versions();
    queue_restore(&mut fake);
    written(&mut fake, 3);
    answer(
        &mut fake,
        ArtifactAnswer::WriteRefused {
            id: id("t"),
            problem: ArtifactProblem::Stale,
            current_version: Some(5),
        },
    );
    assert_eq!(title(&fake), "Second");
    let queued = fake
        .state
        .get(&id("t"))
        .and_then(|a| a.look.edit.queued_title.clone());
    assert_eq!(queued, None);
    edit(
        &mut fake,
        EditOp::SetMarkdown {
            markdown: "d".into(),
        },
    );
    let Some(ArtifactRequest::Write { title: sent, .. }) = fake.asked.last() else {
        panic!("a fresh edit is written");
    };
    assert_eq!(sent, &None);
}

#[test]
fn a_failed_tell_reads_not_saved_and_untold() {
    let mut fake = two_versions();
    edit(
        &mut fake,
        EditOp::SetMarkdown {
            markdown: "c".into(),
        },
    );
    written(&mut fake, 3);
    assert!(fake.state.get(&id("t")).is_some_and(|a| a.look.edit.saved));
    answer(
        &mut fake,
        ArtifactAnswer::Refused {
            asked: ArtifactAsked::Tell(id("t")),
            problem: ArtifactProblem::Unwritable,
        },
    );
    let edit = fake
        .state
        .get(&id("t"))
        .map(|a| a.look.edit.clone())
        .unwrap_or_default();
    assert!(!edit.saved);
    assert_eq!(edit.refused, Some(ArtifactProblem::Untold));
}
