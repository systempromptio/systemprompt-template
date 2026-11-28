use std::path::PathBuf;

use std::num::NonZeroUsize;
use systemprompt_engine::store::SessionId;
use systemprompt_harness_brand::Channel;
use systemprompt_harness_shared::contract::ExtensionId;

use systemprompt_harness_views::app::deeplink::{
    ArgsError, LaunchRequest, Link, LinkError, MAX_PROMPT_CHARS, Picker, is_link, parse,
    parse_args, submits_prompts,
};
use systemprompt_harness_views::state::linked::{LinkedControl, LinkedRequests};
use systemprompt_harness_views::state::rules::restore_shows_session;

use crate::TestResult;

const SCHEME: &str = "sp-harness";

fn args(list: &[&str]) -> Result<LaunchRequest, ArgsError> {
    parse_args(SCHEME, list.iter().map(|value| (*value).to_owned()))
}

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
    let id = SessionId::mint(&crate::IDS);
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
fn the_themes_page_is_reached_by_a_settings_link() {
    let link = parse(SCHEME, "sp-harness://settings?page=themes");
    assert_eq!(
        link,
        Ok(Link::OpenSettings {
            page: Some("themes".to_owned())
        })
    );
    let mut linked = LinkedRequests::default();
    assert!(!linked.record(&Link::OpenSettings {
        page: Some("themes".to_owned())
    }));
    assert_eq!(linked.control(), None);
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
    let mut linked = LinkedRequests::default();
    assert!(linked.record(&Link::OpenPicker {
        picker: Picker::Model
    }));
    assert!(linked.record(&Link::OpenPicker {
        picker: Picker::Agent
    }));
    assert_eq!(
        linked.control(),
        Some(&LinkedControl::Picker(Picker::Agent))
    );
    assert_eq!(
        linked.take_control(),
        Some(LinkedControl::Picker(Picker::Agent))
    );
    assert_eq!(linked.control(), None);
}

#[test]
fn revert_links_name_a_session_and_optionally_a_prompt_and_only_ask() {
    let id = SessionId::mint(&crate::IDS);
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
    let mut linked = LinkedRequests::default();
    assert!(linked.record(&Link::ConfirmRevert {
        session: id.clone(),
        prompt: second
    }));
    assert_eq!(
        linked.take_control(),
        Some(LinkedControl::Revert {
            session: id,
            prompt: second
        })
    );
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
    let mut linked = LinkedRequests::default();
    assert_eq!(linked.instance(), None);
    assert!(linked.record(&Link::SignIn {
        instance: "http://127.0.0.1:18101".to_owned()
    }));
    assert_eq!(linked.instance(), Some("http://127.0.0.1:18101"));
    assert_eq!(linked.control(), None);
}

#[test]
fn a_restored_session_does_not_take_the_view_a_launch_link_chose() {
    assert!(restore_shows_session(true));
    assert!(!restore_shows_session(false));
}

#[test]
fn screen_links_name_an_extension_and_optionally_one_of_its_screens() -> TestResult {
    let drive = ExtensionId::parse("drive")?;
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
fn prompt_links_carry_their_text_decoded() {
    assert_eq!(
        parse(
            SCHEME,
            "sp-harness://prompt?text=run%20the%20tests%20%26%20report"
        ),
        Ok(Link::SubmitPrompt {
            text: "run the tests & report".to_owned()
        })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://prompt"),
        Err(LinkError::MissingParameter { name: "text" })
    );
    assert_eq!(
        parse(SCHEME, "sp-harness://prompt?text=%20%20"),
        Err(LinkError::MissingParameter { name: "text" })
    );
}

#[test]
fn prompt_links_are_bounded_in_length() {
    let longest = "a".repeat(MAX_PROMPT_CHARS);
    assert_eq!(
        parse(SCHEME, &format!("sp-harness://prompt?text={longest}")),
        Ok(Link::SubmitPrompt {
            text: longest.clone()
        })
    );
    assert_eq!(
        parse(SCHEME, &format!("sp-harness://prompt?text={longest}a")),
        Err(LinkError::PromptTooLong {
            limit: MAX_PROMPT_CHARS
        })
    );
    let wide = "é".repeat(MAX_PROMPT_CHARS);
    assert!(matches!(
        parse(SCHEME, &format!("sp-harness://prompt?text={wide}")),
        Ok(Link::SubmitPrompt { .. })
    ));
}

#[test]
fn prompt_links_from_another_scheme_are_refused() {
    assert_eq!(
        parse(SCHEME, "sp-harness-dev://prompt?text=hello"),
        Err(LinkError::ForeignScheme {
            found: "sp-harness-dev".to_owned()
        })
    );
    assert!(!is_link(SCHEME, "https://prompt?text=hello"));
}

#[test]
fn only_the_dev_channel_sends_a_linked_prompt() {
    assert!(submits_prompts(Channel::Dev));
    assert!(!submits_prompts(Channel::Canary));
    assert!(!submits_prompts(Channel::Internal));
}

#[test]
fn screen_and_prompt_links_name_no_project() -> TestResult {
    let request = args(&[
        "sp-harness://screen?extension=drive",
        "sp-harness://prompt?text=hi",
    ])?;
    assert_eq!(request.links.len(), 2);
    assert_eq!(request.project_directory(SCHEME), None);
    Ok(())
}

#[test]
fn the_command_line_takes_one_directory_and_any_links() -> TestResult {
    assert_eq!(args(&[]), Ok(LaunchRequest::default()));
    let parsed = args(&["work", "sp-harness://open?dir=x", "sp-harness://settings"])?;
    assert_eq!(parsed.directory, Some(PathBuf::from("work")));
    assert_eq!(parsed.links.len(), 2);
    assert_eq!(args(&["a", "b"]), Err(ArgsError::SecondDirectory));
    assert_eq!(
        args(&["--nope"]),
        Err(ArgsError::UnknownOption {
            option: "--nope".to_owned()
        })
    );
    Ok(())
}

#[test]
fn a_link_alone_names_the_project_to_open() -> TestResult {
    let request = args(&["sp-harness://settings", "sp-harness://open?dir=%2Fwork%2Fa"])?;
    assert_eq!(
        request.project_directory(SCHEME),
        Some(PathBuf::from("/work/a"))
    );
    let explicit = args(&["/work/b", "sp-harness://open?dir=%2Fwork%2Fa"])?;
    assert_eq!(
        explicit.project_directory(SCHEME),
        Some(PathBuf::from("/work/b"))
    );
    Ok(())
}

#[test]
fn requests_round_trip_as_json() -> TestResult {
    let request = LaunchRequest {
        directory: Some(PathBuf::from("/w")),
        links: vec!["sp-harness://settings".into()],
    };
    let text = serde_json::to_string(&request)?;
    assert_eq!(serde_json::from_str::<LaunchRequest>(&text)?, request);
    assert_eq!(
        serde_json::from_str::<LaunchRequest>("{}")?,
        LaunchRequest::default()
    );
    Ok(())
}
