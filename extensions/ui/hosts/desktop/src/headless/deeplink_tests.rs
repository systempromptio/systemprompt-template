//! Tests for the link parser: every link form, its rejections and the launch
//! request it builds.

use std::num::NonZeroUsize;
use std::path::PathBuf;

use systemprompt_engine::store::{IdClock, SessionId};
use systemprompt_harness::extension::ExtensionId;

use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

static IDS: IdClock = IdClock::new();

const SCHEME: &str = "sp-harness";

#[test]
fn links_need_this_apps_scheme() {
    assert!(is_link(SCHEME, "sp-harness://open?dir=x"));
    assert!(is_link(SCHEME, "SP-HARNESS://open?dir=x"));
    assert!(!is_link(SCHEME, "sp-harness-dev://open?dir=x"));
    assert!(!is_link(SCHEME, r"C:\work"));
    assert_eq!(
        parse(SCHEME, "other://open?dir=x"),
        Err(LinkError::ForeignScheme {
            found: "other".to_owned()
        })
    );
}

#[test]
fn open_links_carry_their_directory() {
    assert_eq!(
        parse(SCHEME, "sp-harness://open?dir=C%3A%5Cwork%5Capp"),
        Ok(Link::OpenProject {
            directory: PathBuf::from(r"C:\work\app")
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://open"),
        Err(LinkError::MissingParameter { name: "dir" })
    );
}

#[test]
fn new_session_links_take_an_optional_directory_and_prompt() {
    assert_eq!(
        parse(SCHEME, "sp-harness://new?prompt=fix%20the%20tests"),
        Ok(Link::NewSession {
            directory: None,
            prompt: Some("fix the tests".to_owned())
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://new?dir=%2Fwork&prompt="),
        Ok(Link::NewSession {
            directory: Some(PathBuf::from("/work")),
            prompt: None
        })
    );
}

#[test]
fn session_links_need_a_valid_id() {
    let id = SessionId::mint(&IDS);
    assert_eq!(
        parse(SCHEME, &format!("sp-harness://session?id={id}")),
        Ok(Link::OpenSession { session: id })
    );
    assert!(matches!(
        parse(SCHEME, "sp-harness://session?id=nope"),
        Err(LinkError::InvalidSession(_))
    ));
}

#[test]
fn settings_links_may_name_a_page() {
    assert_eq!(
        parse(SCHEME, "sp-harness://settings"),
        Ok(Link::OpenSettings { page: None })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://settings?page=governance"),
        Ok(Link::OpenSettings {
            page: Some("governance".to_owned())
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://launch"),
        Err(LinkError::UnknownAction {
            action: "launch".to_owned()
        })
    );
}

#[test]
fn picker_links_name_the_model_or_agent_picker_and_wait_for_the_composer() {
    assert_eq!(
        parse(SCHEME, "sp-harness://picker?name=model"),
        Ok(Link::OpenPicker {
            picker: Picker::Model
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://picker?name=Agent"),
        Ok(Link::OpenPicker {
            picker: Picker::Agent
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://picker?name=tools"),
        Err(LinkError::UnknownPicker {
            name: "tools".to_owned()
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://picker"),
        Err(LinkError::MissingParameter { name: "name" })
    );
}

#[test]
fn revert_links_name_a_session_and_optionally_a_prompt_and_only_ask() {
    let id = SessionId::mint(&IDS);
    let second = NonZeroUsize::new(2);
    assert_eq!(
        parse(
            SCHEME,
            &format!("sp-harness://revert?session={id}&prompt=2")
        ),
        Ok(Link::ConfirmRevert {
            session: id.clone(),
            prompt: second
        })
    );
    assert_eq!(
        parse(SCHEME, &format!("sp-harness://revert?session={id}")),
        Ok(Link::ConfirmRevert {
            session: id.clone(),
            prompt: None
        })
    );
    assert_eq!(
        parse(
            SCHEME,
            &format!("sp-harness://revert?session={id}&prompt=0")
        ),
        Err(LinkError::InvalidPromptNumber {
            value: "0".to_owned()
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://revert?prompt=1"),
        Err(LinkError::MissingParameter { name: "session" })
    );
    assert!(matches!(
        parse(SCHEME, "sp-harness://revert?session=nope"),
        Err(LinkError::InvalidSession(_))
    ));
}

#[test]
fn sign_in_links_name_the_instance_the_gate_checks() {
    assert_eq!(
        parse(
            SCHEME,
            "sp-harness://signin?instance=http%3A%2F%2F127.0.0.1%3A18101"
        ),
        Ok(Link::SignIn {
            instance: "http://127.0.0.1:18101".to_owned()
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://signin"),
        Err(LinkError::MissingParameter { name: "instance" })
    );
}

#[test]
fn screen_links_name_an_extension_and_optionally_one_of_its_screens() -> TestResult {
    let drive = ExtensionId::try_new_slug("drive")?;
    assert_eq!(
        parse(SCHEME, "sp-harness://screen?extension=drive"),
        Ok(Link::OpenScreen {
            extension: drive.clone(),
            screen: None
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://screen?extension=drive&id=drive"),
        Ok(Link::OpenScreen {
            extension: drive,
            screen: Some("drive".to_owned())
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://screen?id=drive"),
        Err(LinkError::MissingParameter { name: "extension" })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://screen?extension=Not%20An%20Id"),
        Err(LinkError::InvalidExtension {
            id: "Not An Id".to_owned()
        })
    );
    Ok(())
}

#[test]
fn conversation_links_carry_their_id() {
    assert_eq!(
        parse(SCHEME, "sp-harness://conversation?id=k1"),
        Ok(Link::OpenConversation {
            id: ConversationId::new("k1")
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://conversation?id=%20"),
        Err(LinkError::MissingParameter { name: "id" })
    );
}
