// An edit drawn at once, written, queued, landed, refused and told.

use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactBody, ArtifactIntent, ArtifactProblem, ArtifactRequest,
    EditNote, EditOp, EditTarget, Shelf, answer, apply, dispatch,
};

use super::{Fake, holding, id, list, text};

fn ok(body: &ArtifactBody, op: &EditOp) -> (ArtifactBody, EditNote) {
    apply(body, op, &Shelf::default()).expect("the edit applies")
}

fn edit(fake: &mut Fake, name: &str, op: EditOp) {
    dispatch(fake, ArtifactIntent::Edit { id: id(name), op });
}

fn shown(fake: &Fake, name: &str) -> Option<ArtifactBody> {
    fake.state.get(&id(name)).and_then(|a| a.body.clone())
}

fn tick(index: usize, done: bool) -> EditOp {
    EditOp::Tick { index, done }
}

#[test]
fn an_edit_draws_at_once_and_writes_over_the_held_version() {
    let mut fake = holding("l", list(true));
    let target = EditTarget::Item { index: 1 };
    dispatch(
        &mut fake,
        ArtifactIntent::BeginEdit {
            id: id("l"),
            target: target.clone(),
        },
    );
    assert_eq!(
        fake.state
            .get(&id("l"))
            .and_then(|a| a.look.edit.open.clone()),
        Some(target)
    );
    edit(&mut fake, "l", tick(1, true));
    let (expected, _) = ok(&list(true), &tick(1, true));
    assert_eq!(shown(&fake, "l"), Some(expected.clone()));
    assert!(
        fake.state
            .get(&id("l"))
            .is_some_and(|a| a.look.edit.open.is_none())
    );
    assert_eq!(
        fake.asked,
        [ArtifactRequest::Write {
            id: id("l"),
            base_version: 1,
            title: None,
            body: expected
        }]
    );
}

#[test]
fn begin_and_cancel_open_and_close_the_field_without_a_request() {
    let mut fake = holding("t", text("a"));
    dispatch(
        &mut fake,
        ArtifactIntent::BeginEdit {
            id: id("t"),
            target: EditTarget::Markdown,
        },
    );
    dispatch(&mut fake, ArtifactIntent::CancelEdit(id("t")));
    assert!(
        fake.state
            .get(&id("t"))
            .is_some_and(|a| a.look.edit.open.is_none())
    );
    assert_eq!(fake.asked.len(), 0);
}

#[test]
fn a_bad_edit_is_refused_as_invalid_and_sends_nothing() {
    let mut fake = holding("l", list(true));
    edit(&mut fake, "l", tick(7, true));
    let refused = fake.state.get(&id("l")).and_then(|a| a.look.edit.refused);
    assert_eq!(refused, Some(ArtifactProblem::Invalid));
    assert_eq!(fake.asked.len(), 0);
    dispatch(&mut fake, ArtifactIntent::DismissEditProblem(id("l")));
    assert!(
        fake.state
            .get(&id("l"))
            .is_some_and(|a| a.look.edit.refused.is_none())
    );
}

#[test]
fn a_second_edit_waits_and_chains_a_write_over_the_new_version() {
    let mut fake = holding("l", list(true));
    edit(&mut fake, "l", tick(1, true));
    edit(&mut fake, "l", tick(2, true));
    assert_eq!(fake.asked.len(), 1);
    answer(
        &mut fake,
        ArtifactAnswer::Written {
            id: id("l"),
            version: 2,
        },
    );
    let Some(ArtifactRequest::Write {
        base_version, body, ..
    }) = fake.asked.last()
    else {
        panic!("a chained write");
    };
    assert_eq!(*base_version, 2);
    assert_eq!(Some(body.clone()), shown(&fake, "l"));
    answer(
        &mut fake,
        ArtifactAnswer::Written {
            id: id("l"),
            version: 3,
        },
    );
    let Some(ArtifactRequest::Tell { version, notes, .. }) = fake.asked.last() else {
        panic!("the agent is told");
    };
    assert_eq!((*version, notes.len()), (3, 2));
    assert!(
        fake.state
            .get(&id("l"))
            .is_some_and(|a| a.version == 3 && a.look.edit.saved)
    );
}

#[test]
fn a_write_that_lands_tells_the_agent_and_told_clears_saved() {
    let mut fake = holding("t", text("a"));
    edit(
        &mut fake,
        "t",
        EditOp::SetMarkdown {
            markdown: "b".into(),
        },
    );
    answer(
        &mut fake,
        ArtifactAnswer::Written {
            id: id("t"),
            version: 2,
        },
    );
    assert_eq!(
        fake.asked.last(),
        Some(&ArtifactRequest::Tell {
            id: id("t"),
            title: "t".into(),
            version: 2,
            notes: vec![EditNote::Text],
        })
    );
    let shelved = fake
        .state
        .get(&id("t"))
        .and_then(|a| a.look.shelf.get(2).cloned());
    assert_eq!(shelved.map(|held| held.body), Some(text("b")));
    answer(&mut fake, ArtifactAnswer::Told(id("t")));
    assert!(fake.state.get(&id("t")).is_some_and(|a| !a.look.edit.saved));
}

#[test]
fn an_untold_edit_stays_saved_and_says_so() {
    let mut fake = holding("t", text("a"));
    edit(
        &mut fake,
        "t",
        EditOp::SetMarkdown {
            markdown: "b".into(),
        },
    );
    answer(
        &mut fake,
        ArtifactAnswer::Written {
            id: id("t"),
            version: 2,
        },
    );
    let refused = ArtifactAnswer::Refused {
        asked: ArtifactAsked::Tell(id("t")),
        problem: ArtifactProblem::Withheld,
    };
    answer(&mut fake, refused);
    let art = fake.state.get(&id("t")).cloned();
    assert!(art.is_some_and(
        |a| a.look.edit.refused == Some(ArtifactProblem::Untold) && a.body == Some(text("b"))
    ));
}

#[test]
fn a_stale_refusal_puts_the_old_body_back_and_tells_what_landed() {
    let mut fake = holding("l", list(true));
    edit(&mut fake, "l", tick(1, true));
    edit(&mut fake, "l", tick(2, true));
    answer(
        &mut fake,
        ArtifactAnswer::Written {
            id: id("l"),
            version: 2,
        },
    );
    let landed = shown(&fake, "l").and_then(|_| {
        fake.state
            .get(&id("l"))
            .and_then(|a| a.look.edit.writing.as_ref().map(|w| w.before.clone()))
    });
    answer(
        &mut fake,
        ArtifactAnswer::WriteRefused {
            id: id("l"),
            problem: ArtifactProblem::Stale,
            current_version: Some(5),
        },
    );
    assert_eq!(shown(&fake, "l"), landed);
    let edit = fake
        .state
        .get(&id("l"))
        .map(|a| a.look.edit.clone())
        .unwrap_or_default();
    assert!(edit.writing.is_none() && edit.queued.is_empty());
    assert_eq!(
        (edit.refused, edit.stale_at),
        (Some(ArtifactProblem::Stale), Some(5))
    );
    let Some(ArtifactRequest::Tell { version, notes, .. }) = fake.asked.last() else {
        panic!("the landed edit is told");
    };
    assert_eq!((*version, notes.len()), (2, 1));
}

#[test]
fn a_first_write_refused_puts_back_and_tells_nothing() {
    let mut fake = holding("l", list(true));
    edit(&mut fake, "l", tick(1, true));
    let refused = ArtifactAnswer::Refused {
        asked: ArtifactAsked::Write(id("l")),
        problem: ArtifactProblem::Unwritable,
    };
    answer(&mut fake, refused);
    assert_eq!(shown(&fake, "l"), Some(list(true)));
    assert_eq!(fake.asked.len(), 1);
}

#[test]
fn a_change_during_a_write_is_shelved_and_the_shown_body_kept() {
    let mut fake = holding("t", text("a"));
    edit(
        &mut fake,
        "t",
        EditOp::SetMarkdown {
            markdown: "mine".into(),
        },
    );
    answer(
        &mut fake,
        ArtifactAnswer::Changed {
            id: id("t"),
            title: "t".into(),
            version: 4,
            body: text("theirs"),
        },
    );
    let art = fake.state.get(&id("t")).cloned();
    assert!(art.is_some_and(|a| a.body == Some(text("mine"))
        && a.version == 1
        && a.look.shelf.get(4).is_some()));
}

#[test]
fn the_fingerprint_moves_with_the_edit_state() {
    let mut fake = holding("t", text("a"));
    let before = fake.state.fingerprint();
    dispatch(
        &mut fake,
        ArtifactIntent::BeginEdit {
            id: id("t"),
            target: EditTarget::Markdown,
        },
    );
    let opened = fake.state.fingerprint();
    assert_ne!(before, opened);
    edit(
        &mut fake,
        "t",
        EditOp::SetMarkdown {
            markdown: "b".into(),
        },
    );
    assert_ne!(opened, fake.state.fingerprint());
}
