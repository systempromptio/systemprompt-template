// What the host heard back moves the section.

use systemprompt_ui_sections::artifact::{
    ArtifactAnswer, ArtifactAsked, ArtifactIntent, ArtifactProblem, BodyKind, Load, Submit, Value,
    answer, dispatch,
};

use super::{Fake, form, holding, id, table};

fn drafted(keys: &[&str]) -> Fake {
    let mut fake = holding("f", form(keys));
    let value = Value::Text("Ada".into());
    dispatch(
        &mut fake,
        ArtifactIntent::SetField {
            id: id("f"),
            key: "name".into(),
            value,
        },
    );
    fake
}

#[test]
fn held_bodies_land_in_first_seen_order_and_the_load_is_ready() {
    let mut fake = Fake::default();
    let items = vec![
        (id("b"), "B".into(), 1, table()),
        (id("a"), "A".into(), 2, form(&["name"])),
    ];
    answer(
        &mut fake,
        ArtifactAnswer::Held {
            conversation: id("chat"),
            items,
        },
    );
    assert_eq!(fake.state.order, [id("b"), id("a")]);
    assert_eq!(fake.state.load, Load::Ready);
    assert_eq!(
        fake.state.get(&id("a")).map(|a| a.kind),
        Some(BodyKind::Form)
    );
}

#[test]
fn a_new_version_with_other_fields_drops_the_draft_and_the_same_fields_keep_it() {
    let mut same = drafted(&["name"]);
    answer(
        &mut same,
        ArtifactAnswer::Changed {
            id: id("f"),
            title: "F".into(),
            version: 2,
            body: form(&["name"]),
        },
    );
    assert_eq!(
        same.state.get(&id("f")).map(|a| a.look.draft.len()),
        Some(1)
    );
    let mut other = drafted(&["name"]);
    answer(
        &mut other,
        ArtifactAnswer::Changed {
            id: id("f"),
            title: "F".into(),
            version: 2,
            body: form(&["name", "age"]),
        },
    );
    assert!(
        other
            .state
            .get(&id("f"))
            .is_some_and(|a| a.look.draft.is_empty() && a.version == 2)
    );
}

#[test]
fn removed_forgets_and_copied_marks_until_the_next_intent() {
    let mut fake = holding("a", table());
    answer(&mut fake, ArtifactAnswer::Copied(id("a")));
    assert!(fake.state.get(&id("a")).is_some_and(|a| a.look.copied));
    dispatch(&mut fake, ArtifactIntent::Toggle(id("a")));
    assert!(fake.state.get(&id("a")).is_some_and(|a| !a.look.copied));
    answer(&mut fake, ArtifactAnswer::Removed(id("a")));
    assert_eq!(fake.state.count(), 0);
}

#[test]
fn sent_clears_the_draft() {
    let mut fake = drafted(&["name"]);
    dispatch(&mut fake, ArtifactIntent::Submit(id("f")));
    answer(&mut fake, ArtifactAnswer::Sent(id("f")));
    assert!(
        fake.state
            .get(&id("f"))
            .is_some_and(|a| a.look.submit == Submit::Sent && a.look.draft.is_empty())
    );
}

#[test]
fn refusals_mark_what_they_answer() {
    let mut fake = drafted(&["name"]);
    dispatch(&mut fake, ArtifactIntent::Submit(id("f")));
    let refused = |asked, problem| ArtifactAnswer::Refused { asked, problem };
    answer(
        &mut fake,
        refused(ArtifactAsked::Submit(id("f")), ArtifactProblem::Stale),
    );
    assert_eq!(
        fake.state.get(&id("f")).map(|a| a.look.submit),
        Some(Submit::Failed)
    );
    assert_eq!(fake.state.problem, Some(ArtifactProblem::Stale));
    answer(
        &mut fake,
        refused(ArtifactAsked::Open, ArtifactProblem::Withheld),
    );
    assert_eq!(fake.state.problem, Some(ArtifactProblem::Withheld));
    answer(
        &mut fake,
        refused(ArtifactAsked::Read, ArtifactProblem::Unreadable),
    );
    assert_eq!(fake.state.load, Load::Failed(ArtifactProblem::Unreadable));
}

#[test]
fn a_note_never_lowers_a_version_and_keeps_the_body() {
    let mut fake = holding("a", table());
    fake.state.note(id("a"), "old".into(), BodyKind::Table, 0);
    assert!(
        fake.state
            .get(&id("a"))
            .is_some_and(|a| a.version == 1 && a.body.is_some())
    );
    fake.state.note(id("n"), "N".into(), BodyKind::Chart, 3);
    assert!(
        fake.state
            .get(&id("n"))
            .is_some_and(|a| a.body.is_none() && a.version == 3)
    );
}

#[test]
fn the_fingerprint_moves_with_the_look() {
    let mut fake = holding("a", table());
    let before = fake.state.fingerprint();
    dispatch(&mut fake, ArtifactIntent::Toggle(id("a")));
    assert_ne!(before, fake.state.fingerprint());
}
