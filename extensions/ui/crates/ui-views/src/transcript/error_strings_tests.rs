//! A reply error reads in the person's words: the authz hook's fault is
//! governance out of reach (retryable, no administrator), a rule's denial
//! names the rule, and the composer's line never repeats the detail.

use systemprompt_models::session::{MessageError, MessageErrorKind};

use systemprompt_ui_components::locale::{Catalogue, Locale};

use super::error_strings::{GovernanceCause, governance_cause, not_sent, reading};
use super::strings::errors::ErrorWords as E;

const EN: Locale = Locale::En;

const HOOK_DOWN: &str = "the model call failed: the model gateway answered HTTP 403: authz denied [authz_hook_fault]: authz hook unavailable for policy authz_hook_fault: transport failure: error sending request for url (http://127.0.0.1:18080/api/public/govern/authz)";
const RULE_DENIED: &str = "the model call failed: the model gateway answered HTTP 403: authz denied [no_prod_writes]: not allowed for your role";

fn governance(message: &str) -> MessageError {
    MessageError {
        kind: MessageErrorKind::Governance,
        message: message.to_owned(),
        status: Some(403),
        retryable: false,
    }
}

#[test]
fn the_hook_fault_is_governance_out_of_reach_and_retryable() {
    assert_eq!(governance_cause(HOOK_DOWN), GovernanceCause::Unreachable);
    let read = reading(EN, &governance(HOOK_DOWN));
    assert_eq!(read.title, E::UnreachableTitle.text(EN));
    assert_eq!(read.sentence, E::NextUnreachable.text(EN));
    assert!(
        read.retryable,
        "a fault of the policy service can be retried"
    );
    assert!(
        !read.sentence.contains("administrator"),
        "{}",
        read.sentence
    );
    assert!(!read.sentence.contains("127.0.0.1"), "{}", read.sentence);
}

#[test]
fn a_rule_denial_is_blocked_by_policy_and_names_the_rule() {
    assert_eq!(
        governance_cause(RULE_DENIED),
        GovernanceCause::Refused(Some("no_prod_writes".to_owned()))
    );
    let read = reading(EN, &governance(RULE_DENIED));
    assert_eq!(read.title, "Blocked by policy");
    assert!(
        read.sentence.contains("no_prod_writes"),
        "{}",
        read.sentence
    );
    assert!(read.sentence.contains("administrator"), "{}", read.sentence);
    assert!(!read.sentence.contains("HTTP 403"), "{}", read.sentence);
    assert!(!read.retryable);
}

#[test]
fn a_denial_without_a_code_is_refused_by_an_unnamed_rule() {
    assert_eq!(governance_cause("HTTP 403"), GovernanceCause::Refused(None));
    let read = reading(EN, &governance("HTTP 403"));
    assert_eq!(read.title, "Blocked by policy");
    assert!(!read.sentence.contains("HTTP 403"), "{}", read.sentence);
}

#[test]
fn other_kinds_keep_their_title_and_never_show_the_detail() {
    let error = MessageError {
        kind: MessageErrorKind::Api,
        message: "The provider returned 503 Service Unavailable".to_owned(),
        status: Some(503),
        retryable: true,
    };
    let read = reading(EN, &error);
    assert_eq!(read.title, "Provider unavailable");
    assert!(!read.sentence.contains("503"), "{}", read.sentence);
    assert!(read.retryable);
}

#[test]
fn the_composer_line_keeps_the_draft_and_drops_the_detail() {
    let hook = not_sent(HOOK_DOWN, EN);
    assert!(hook.starts_with(E::UnreachableTitle.text(EN)), "{hook}");
    assert!(hook.contains("kept"), "{hook}");
    assert!(!hook.contains("authz"), "{hook}");
    let rule = not_sent(RULE_DENIED, EN);
    assert!(rule.starts_with("Blocked by policy"), "{rule}");
    assert!(!rule.contains("no_prod_writes"), "{rule}");
    let plain = not_sent("The instance did not answer", EN);
    assert!(plain.starts_with("Message not sent"), "{plain}");
    assert!(!plain.contains("instance"), "{plain}");
}

#[test]
fn a_secret_scan_refusal_reads_as_a_sentence() {
    let raw = "[GOVERNANCE] secret detected: AWS Access Key at tool_input.command (fingerprint:21e4...[REDACTED])";
    assert_eq!(
        super::error_strings::policy_reason(EN, raw),
        "Secret scan found an AWS access key in the command."
    );
}

#[test]
fn a_secret_scan_refusal_reads_in_the_reader_language() {
    let raw = "[GOVERNANCE] secret detected: AWS Access Key at tool_input.command";
    assert_eq!(
        super::error_strings::policy_reason(Locale::Fr, raw),
        "L’analyse des secrets a trouvé : AWS access key, dans command."
    );
    assert_eq!(
        reading(Locale::Es, &governance(RULE_DENIED)).title,
        "Bloqueado por la política"
    );
}
