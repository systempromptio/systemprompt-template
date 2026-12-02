// The credentials pane's rules, ported from DynWork's credentials form
// and the farm's credential rules: names and values by kind, a name held
// as another kind refused, a replace asked first, the secret cleared as it
// is sent, and revoke, grant and save again.

use systemprompt_ui_views::components::theme::rune::TextEdit;
use systemprompt_ui_views::scheduled::credentials::{
    CredentialField as F, CredentialKind as K, CredentialProblem as P, CredentialsAsk,
    CredentialsIntent as I, CredentialsLoad, CredentialsRequest, Existing, credential_problems,
    existing,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::scheduled_credentials_support::pane;

fn first(kind: K, name: &str, value: &str) -> Vec<(F, P)> {
    credential_problems(kind, name, value)
}

#[test]
fn a_name_is_letters_digits_dots_dashes_and_underscores() {
    assert_eq!(first(K::GitToken, "", "tok"), vec![(F::Name, P::NameEmpty)]);
    assert_eq!(
        first(K::GitToken, "-x", "tok"),
        vec![(F::Name, P::NameStart)]
    );
    assert_eq!(
        first(K::GitToken, "a b", "tok"),
        vec![(F::Name, P::NameChars)]
    );
    assert_eq!(
        first(K::GitToken, &"a".repeat(64), "tok"),
        vec![(F::Name, P::NameLong)]
    );
    assert_eq!(first(K::GitToken, "gh_token-1.x", "tok").len(), 0);
}

#[test]
fn a_value_is_checked_by_its_kind() {
    assert_eq!(first(K::GitToken, "a", ""), vec![(F::Value, P::ValueEmpty)]);
    assert_eq!(
        first(K::GitToken, "a", &"x".repeat(4097)),
        vec![(F::Value, P::ValueLong)]
    );
    assert_eq!(
        first(K::McpToken, "a", "two words"),
        vec![(F::Value, P::ValueSpaces)]
    );
    assert_eq!(
        first(K::McpUrl, "a", "http://x"),
        vec![(F::Value, P::ValueUrl)]
    );
    assert_eq!(first(K::McpUrl, "a", "https://mcp.example/k=1").len(), 0);
    assert_eq!(
        first(K::Generic, "a", "12345"),
        vec![(F::Value, P::ValueShort)]
    );
    assert_eq!(first(K::Generic, "a", "123456").len(), 0);
}

#[test]
fn a_held_name_is_replaced_only_as_the_same_kind() {
    let p = pane();
    assert_eq!(existing(&p.items, "new", K::GitToken), Existing::New);
    assert!(matches!(
        existing(&p.items, "github", K::GitToken),
        Existing::Replace(_)
    ));
    assert!(matches!(
        existing(&p.items, "github", K::McpToken),
        Existing::Other(_)
    ));
}

#[test]
fn the_secret_leaves_its_field_as_it_is_sent() {
    let mut p = pane();
    p.update(I::OpenAdd);
    p.update(I::PickKind(K::McpToken));
    p.label = TextEdit::new("linear");
    p.secret = TextEdit::new("lin_secret_token");
    let Some(CredentialsRequest::Save {
        kind,
        name,
        secret,
        replace,
    }) = p.update(I::Save)
    else {
        panic!("a valid credential is sent");
    };
    assert_eq!(
        (kind, name.as_str(), replace),
        (K::McpToken, "linear", false)
    );
    assert_eq!(secret.expose(), "lin_secret_token");
    assert!(!format!("{secret:?}").contains("lin_secret"));
    assert_eq!(p.secret.text.len(), 0);
    assert!(p.saving);
    p.finish_save(Some("Cloud refused it".to_owned()));
    assert!(p.problems().contains(&(F::Value, P::ValueEmpty)));
    p.secret = TextEdit::new("lin_secret_token");
    p.update(I::Save);
    p.finish_save(None);
    assert!(!p.adding);
}

#[test]
fn a_held_name_asks_before_its_value_is_replaced() {
    let mut p = pane();
    p.update(I::OpenAdd);
    p.label = TextEdit::new("github");
    p.secret = TextEdit::new("ghp_new");
    assert_eq!(p.update(I::Save), None);
    assert_eq!(
        p.ask,
        Some(CredentialsAsk::Replace(RowRef("c1".to_owned())))
    );
    let sent = p.update(I::ConfirmReplace);
    assert!(matches!(
        sent,
        Some(CredentialsRequest::Save { replace: true, .. })
    ));
    let mut other = pane();
    other.update(I::OpenAdd);
    other.update(I::PickKind(K::Generic));
    other.label = TextEdit::new("github");
    other.secret = TextEdit::new("long enough");
    assert_eq!(other.update(I::Save), None);
    assert!(
        other
            .problems()
            .iter()
            .any(|(f, p)| *f == F::Name && matches!(p, P::ExistsOther { .. }))
    );
}

#[test]
fn revoke_grant_and_save_again() {
    let mut p = pane();
    p.update(I::Revoke(RowRef("c1".to_owned())));
    assert_eq!(
        p.update(I::ConfirmRevoke),
        Some(CredentialsRequest::Revoke(RowRef("c1".to_owned())))
    );
    p.update(I::Revoke(RowRef("managed".to_owned())));
    assert_eq!(p.ask, None);
    p.update(I::OpenGrant(RowRef("c1".to_owned())));
    assert_eq!(
        p.update(I::GrantTo(RowRef("r1".to_owned()))),
        Some(CredentialsRequest::Grant {
            credential: RowRef("c1".to_owned()),
            routine: RowRef("r1".to_owned())
        })
    );
    p.update(I::Renew(RowRef("c2".to_owned())));
    assert!(p.adding);
    assert_eq!((p.kind, p.label.text.as_str()), (K::McpToken, "old-mcp"));
    p.load = CredentialsLoad::Offline;
    p.secret = TextEdit::new("token");
    assert_eq!(p.update(I::Save), None);
}
