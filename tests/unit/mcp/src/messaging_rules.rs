use systemprompt::identifiers::UserId;
use systemprompt::models::auth::Permission;
use systemprompt_messaging::rules::{
    access, agent_dm_key, agent_matches, agent_unavailable_already, author_kind_of,
    author_kind_str, caller_permissions, card_kind_of, card_kind_str, card_of, checked_agent_only,
    checked_card, conversation_class, dm_key, effective_visibility, may_refill, may_steer,
    may_use_agent, member_kind_str, member_target, post_body, refilled_turns, visibility_of,
    visibility_str,
};
use systemprompt_messaging_wire::system::{DEFAULT_TURN_BUDGET, MAX_TURN_BUDGET};
use systemprompt_messaging_wire::{
    Access, AuthorKind, Card, CardKind, ConversationClass, ConversationKind, MemberKind, Visibility,
};

const USER: MemberKind = MemberKind::User;
const AGENT: MemberKind = MemberKind::Agent;

fn card(kind: CardKind, id: &str, title: &str) -> Card {
    Card {
        kind,
        id: id.to_owned(),
        title: title.to_owned(),
    }
}

#[test]
fn a_dm_of_two_people_is_direct() {
    assert_eq!(
        conversation_class(ConversationKind::Dm, false, &[USER, USER]),
        ConversationClass::Direct
    );
}

#[test]
fn a_dm_with_an_agent_is_agent() {
    assert_eq!(
        conversation_class(ConversationKind::Dm, false, &[USER, AGENT]),
        ConversationClass::Agent
    );
}

#[test]
fn a_channel_not_created_agent_only_is_a_group_whoever_is_in_it() {
    for members in [&[USER][..], &[USER, AGENT], &[AGENT], &[]] {
        assert_eq!(
            conversation_class(ConversationKind::Channel, false, members),
            ConversationClass::Group
        );
    }
}

#[test]
fn a_channel_created_agent_only_stays_agent_only_when_people_join() {
    for members in [&[AGENT][..], &[AGENT, USER], &[USER]] {
        assert_eq!(
            conversation_class(ConversationKind::Channel, true, members),
            ConversationClass::AgentOnly
        );
    }
    assert_eq!(
        effective_visibility(true, Visibility::Private),
        Visibility::Public
    );
    assert_eq!(
        effective_visibility(false, Visibility::Private),
        Visibility::Private
    );
}

#[test]
fn a_member_always_has_member_access() {
    assert_eq!(
        access(true, ConversationKind::Dm, Visibility::Private, false),
        Some(Access::Member)
    );
}

#[test]
fn a_public_channel_is_readable_without_membership() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Public, false),
        Some(Access::Reader)
    );
}

#[test]
fn a_private_channel_and_a_dm_are_hidden_from_non_members() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Private, false),
        None
    );
    assert_eq!(
        access(false, ConversationKind::Dm, Visibility::Public, false),
        None
    );
    assert_eq!(
        access(false, ConversationKind::Dm, Visibility::Private, true),
        None
    );
}

#[test]
fn an_agent_only_conversation_is_readable_even_when_stored_private() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Private, true),
        Some(Access::Reader)
    );
}

#[test]
fn a_private_group_left_with_only_agents_stays_hidden() {
    assert_eq!(
        access(false, ConversationKind::Channel, Visibility::Private, false),
        None
    );
}

#[test]
fn only_a_member_the_creator_or_the_turn_owner_steers() {
    assert!(may_steer(true, false, false));
    assert!(may_steer(false, true, false));
    assert!(may_steer(false, false, true));
    assert!(!may_steer(false, false, false));
}

#[test]
fn a_reader_cannot_refill_and_nobody_refills_without_agents() {
    assert!(may_refill(true, false, true));
    assert!(may_refill(false, true, true));
    assert!(!may_refill(false, false, true));
    assert!(!may_refill(true, true, false));
}

#[test]
fn an_agent_needs_a_scope_the_caller_holds() {
    let user = caller_permissions(&["user".to_owned()]);
    let admin = caller_permissions(&["admin".to_owned(), "user".to_owned()]);
    assert_eq!(caller_permissions(&[]), vec![Permission::User]);
    assert_eq!(
        caller_permissions(&["a2a".to_owned()]),
        vec![Permission::User]
    );
    assert!(may_use_agent(&user, false, &[Permission::Admin]));
    assert!(may_use_agent(&user, true, &[Permission::User]));
    assert!(!may_use_agent(&user, true, &[Permission::Admin]));
    assert!(may_use_agent(&admin, true, &[Permission::Admin]));
    assert!(!may_use_agent(&admin, true, &[]));
}

#[test]
fn a_member_segment_names_a_person_or_an_agent() {
    assert_eq!(member_target("u1"), (USER, "u1".to_owned()));
    assert_eq!(member_target("agent:scout"), (AGENT, "scout".to_owned()));
    assert_eq!(member_kind_str(USER), "user");
    assert_eq!(member_kind_str(AGENT), "agent");
}

#[test]
fn agent_unavailable_is_said_once_in_a_row() {
    let code = "agent_unavailable";
    assert!(!agent_unavailable_already(&[], code));
    assert!(agent_unavailable_already(
        &[
            (AuthorKind::User, "again"),
            (AuthorKind::System, code),
            (AuthorKind::User, "hi")
        ],
        code
    ));
    assert!(!agent_unavailable_already(
        &[
            (AuthorKind::User, "again"),
            (AuthorKind::Agent, "hello"),
            (AuthorKind::System, code)
        ],
        code
    ));
}

#[test]
fn a_person_dm_key_is_the_sorted_pair() {
    let a = UserId::new("alice");
    let b = UserId::new("bob");
    assert_eq!(dm_key(&a, &b), "alice|bob");
    assert_eq!(dm_key(&b, &a), "alice|bob");
}

#[test]
fn an_agent_dm_key_names_the_person_and_the_agent() {
    assert_eq!(
        agent_dm_key(&UserId::new("alice"), "helper"),
        "alice|agent:helper"
    );
    assert_ne!(
        agent_dm_key(&UserId::new("alice"), "bob"),
        dm_key(&UserId::new("alice"), &UserId::new("bob"))
    );
}

#[test]
fn a_channel_is_agent_only_only_when_asked() {
    let me = UserId::new("me");
    let helper = ["helper".to_owned()];
    assert!(matches!(
        checked_agent_only(false, &me, &[], &helper),
        Ok(false)
    ));
    assert!(matches!(
        checked_agent_only(true, &me, &[], &helper),
        Ok(true)
    ));
    assert!(matches!(
        checked_agent_only(true, &me, std::slice::from_ref(&me), &helper),
        Ok(true)
    ));
    assert!(checked_agent_only(true, &me, &[UserId::new("bob")], &helper).is_err());
    assert!(checked_agent_only(true, &me, &[], &[]).is_err());
}

#[test]
fn a_refill_is_clamped_to_the_budget() {
    assert_eq!(refilled_turns(None), DEFAULT_TURN_BUDGET);
    assert_eq!(refilled_turns(Some(0)), 1);
    assert_eq!(refilled_turns(Some(500)), MAX_TURN_BUDGET);
    assert_eq!(refilled_turns(Some(5)), 5);
}

#[test]
fn a_card_is_trimmed_and_kept() {
    let checked = checked_card(Some(&card(CardKind::Document, " doc-1 ", " Plan ")));
    assert!(checked.is_ok_and(|c| c == Some(card(CardKind::Document, "doc-1", "Plan"))));
    assert!(checked_card(None).is_ok_and(|c| c.is_none()));
}

#[test]
fn a_card_needs_an_id_and_a_title_within_their_caps() {
    assert!(checked_card(Some(&card(CardKind::Session, "", "Title"))).is_err());
    assert!(checked_card(Some(&card(CardKind::Session, "s1", "   "))).is_err());
    let long = "x".repeat(201);
    assert!(checked_card(Some(&card(CardKind::Approval, &long, "Title"))).is_err());
    assert!(checked_card(Some(&card(CardKind::Approval, "a1", &long))).is_err());
}

#[test]
fn an_empty_body_with_a_card_takes_the_card_title() {
    let c = card(CardKind::Session, "s1", "Release review");
    assert!(post_body("  ", Some(&c)).is_ok_and(|body| body == "Release review"));
    assert!(post_body("look", Some(&c)).is_ok_and(|body| body == "look"));
    assert!(post_body("", None).is_err());
}

#[test]
fn stored_kinds_round_trip() {
    for kind in [CardKind::Session, CardKind::Document, CardKind::Approval] {
        assert_eq!(card_kind_of(card_kind_str(kind)), Some(kind));
    }
    for kind in [AuthorKind::User, AuthorKind::Agent, AuthorKind::System] {
        assert_eq!(author_kind_of(author_kind_str(kind)), kind);
    }
    for visibility in [Visibility::Public, Visibility::Private] {
        assert_eq!(visibility_of(visibility_str(visibility)), visibility);
    }
}

#[test]
fn a_card_is_read_only_when_every_column_is_set() {
    assert!(
        card_of(
            Some("document"),
            Some("d1".to_owned()),
            Some("Doc".to_owned())
        )
        .is_some()
    );
    assert!(card_of(Some("document"), None, Some("Doc".to_owned())).is_none());
    assert!(card_of(None, None, None).is_none());
    assert!(card_of(Some("other"), Some("d1".to_owned()), Some("Doc".to_owned())).is_none());
}

#[test]
fn an_agent_matches_by_name_or_display_name() {
    assert!(agent_matches("", "helper", "Helper"));
    assert!(agent_matches("HEL", "helper", "Assistant"));
    assert!(agent_matches("assist", "helper", "Assistant"));
    assert!(!agent_matches("sales", "helper", "Assistant"));
}
