//! Tests for the link parser's prompt links and the launch request: the
//! prompt's text and its bound, the channel that sends it, and the project
//! a request opens.

use std::path::PathBuf;

use systemprompt_harness_brand::Channel;

use super::*;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const SCHEME: &str = "sp-harness";

fn args(list: &[&str]) -> Result<LaunchRequest, ArgsError> {
    parse_args(SCHEME, list.iter().map(|value| (*value).to_owned()))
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
