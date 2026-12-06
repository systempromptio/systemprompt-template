//! Tests for grouping, filtering and summarising notices by their provenance.

use systemprompt_ui_components::locale::Elapsed;

use super::*;
use crate::notifications::model::Subject;

fn n(id: &str, actor: Option<&str>, kind: NoticeKind, day: NoticeDay, unread: bool) -> Notice {
    Notice {
        id: RowRef(id.to_owned()),
        title: format!("{id} sentence"),
        body: String::new(),
        day,
        ago: Elapsed::Minutes(1),
        unread,
        subject: Subject::Feed,
        from: Provenance {
            kind,
            actor: actor.map(|a| Actor {
                key: a.to_owned(),
                name: a.to_owned(),
                agent: false,
            }),
            source: NoticeSource::Drive,
            item: format!("{id}.md"),
            coalesce: 1,
        },
    }
}

#[test]
fn one_actors_burst_of_one_kind_on_one_day_is_one_group() {
    let notices = vec![
        n(
            "a",
            Some("victor"),
            NoticeKind::Shared,
            NoticeDay::Today,
            true,
        ),
        n(
            "b",
            Some("priya"),
            NoticeKind::Mentioned,
            NoticeDay::Today,
            true,
        ),
        n(
            "c",
            Some("victor"),
            NoticeKind::Shared,
            NoticeDay::Today,
            false,
        ),
        n(
            "d",
            Some("victor"),
            NoticeKind::Shared,
            NoticeDay::Yesterday,
            true,
        ),
    ];
    let entries = group(&notices);
    assert_eq!(entries.len(), 3);
    let InboxEntry::Group(g) = &entries[0] else {
        panic!("the first entry is the group");
    };
    assert_eq!(g.count(), 2);
    assert_eq!(g.unread(), 1);
    assert_eq!(g.unread_ids(), vec![RowRef("a".to_owned())]);
    assert!(matches!(&entries[1], InboxEntry::One(x) if x.id.0 == "b"));
    assert!(matches!(&entries[2], InboxEntry::One(x) if x.id.0 == "d"));
}

#[test]
fn a_notice_with_no_actor_is_never_grouped() {
    let notices = vec![
        n("a", None, NoticeKind::Other, NoticeDay::Today, true),
        n("b", None, NoticeKind::Other, NoticeDay::Today, true),
    ];
    assert!(
        group(&notices)
            .iter()
            .all(|e| matches!(e, InboxEntry::One(_)))
    );
}

#[test]
fn the_filter_sources_and_hide_read_narrow_the_list() {
    let mut crm = n("c", Some("x"), NoticeKind::Other, NoticeDay::Today, true);
    crm.from.source = NoticeSource::Crm;
    let notices = vec![
        n("a", Some("x"), NoticeKind::Shared, NoticeDay::Today, true),
        n("b", Some("x"), NoticeKind::Shared, NoticeDay::Today, false),
        crm,
    ];
    assert_eq!(visible(&notices, InboxFilter::All, &[], false).len(), 3);
    assert_eq!(visible(&notices, InboxFilter::Unread, &[], false).len(), 2);
    assert_eq!(visible(&notices, InboxFilter::All, &[], true).len(), 2);
    assert_eq!(
        visible(&notices, InboxFilter::All, &[NoticeSource::Crm], false).len(),
        1
    );
    assert_eq!(
        sources_present(&notices),
        vec![NoticeSource::Drive, NoticeSource::Crm]
    );
}

#[test]
fn a_burst_of_arrivals_is_summarised_once() {
    let same: Vec<Notice> = (0..2)
        .map(|i| {
            n(
                &i.to_string(),
                Some("victor"),
                NoticeKind::Shared,
                NoticeDay::Today,
                true,
            )
        })
        .collect();
    let s = summarise_arrivals(&same).expect("two alike are one toast");
    assert_eq!(s.count, 2);
    assert_eq!(s.kind, Some(NoticeKind::Shared));
    assert_eq!(s.actor.map(|a| a.key), Some("victor".to_owned()));

    let few = vec![
        n(
            "a",
            Some("victor"),
            NoticeKind::Shared,
            NoticeDay::Today,
            true,
        ),
        n(
            "b",
            Some("priya"),
            NoticeKind::Shared,
            NoticeDay::Today,
            true,
        ),
    ];
    assert_eq!(summarise_arrivals(&few), None);

    let many: Vec<Notice> = ["a", "b", "c", "d"]
        .iter()
        .map(|id| n(id, Some(id), NoticeKind::Mentioned, NoticeDay::Today, true))
        .collect();
    let s = summarise_arrivals(&many).expect("four are one toast");
    assert_eq!((s.count, s.actor, s.kind), (4, None, None));
    assert_eq!(summarise_arrivals(&[]), None);
}
