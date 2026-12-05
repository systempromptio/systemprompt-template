use systemprompt_harness::client::screen::composer::{
    Intent, Submission, SubmitRoute, classify, slash_command, submit_route,
};
use systemprompt_models::session::run::{AttachmentInput, CommandInfo, Delivery};
use systemprompt_models::session::{ArtifactId, FormSubmission};

fn commands() -> Vec<CommandInfo> {
    ["compact", "review"]
        .into_iter()
        .map(|name| CommandInfo {
            name: name.to_owned(),
            description: None,
            builtin: true,
        })
        .collect()
}

#[test]
fn known_slash_commands_are_split_from_their_arguments() {
    assert_eq!(
        slash_command("/review src/lib.rs  ", &commands()),
        Some(("review".to_owned(), "src/lib.rs".to_owned()))
    );
    assert_eq!(
        slash_command("  /compact", &commands()),
        Some(("compact".to_owned(), String::new()))
    );
}

#[test]
fn unknown_commands_and_plain_text_stay_prompts() {
    assert_eq!(slash_command("/deploy now", &commands()), None);
    assert_eq!(slash_command("please /review", &commands()), None);
    assert_eq!(slash_command("/", &commands()), None);
}

#[test]
fn a_command_with_attachments_is_sent_as_a_prompt() {
    let mut submission = Submission::text("/review", Delivery::Steer);
    assert!(matches!(
        classify(submission.clone(), &commands()),
        Intent::Command(_)
    ));
    submission
        .attachments
        .push(AttachmentInput::Path("a.png".into()));
    assert!(matches!(
        classify(submission, &commands()),
        Intent::Prompt(_)
    ));
}

#[test]
fn a_command_with_a_form_is_sent_as_a_prompt() {
    let mut submission = Submission::text("/review", Delivery::Steer);
    submission.form = Some(form());
    assert!(matches!(
        classify(submission, &commands()),
        Intent::Prompt(_)
    ));
}

fn form() -> FormSubmission {
    FormSubmission {
        artifact_id: ArtifactId::new("art-1"),
        version: 1,
        values: Vec::new(),
    }
}

#[test]
fn blank_submissions_are_empty() {
    assert!(Submission::text("  \n", Delivery::Queue).is_empty());
    assert!(!Submission::text("hi", Delivery::Queue).is_empty());
    assert!(!Submission::form(form(), Delivery::Queue).is_empty());
}

#[test]
fn a_blank_submission_goes_nowhere() {
    assert_eq!(
        submit_route(Submission::text("  ", Delivery::Queue), true, &commands()),
        SubmitRoute::Nothing
    );
}

#[test]
fn without_a_session_a_submission_starts_one() {
    let submission = Submission::text("/review", Delivery::Queue);
    assert_eq!(
        submit_route(submission.clone(), false, &commands()),
        SubmitRoute::NewSession(submission)
    );
}

#[test]
fn with_a_session_a_submission_is_classified() {
    let route = submit_route(
        Submission::text("/review a.rs", Delivery::Queue),
        true,
        &commands(),
    );
    let SubmitRoute::Session(Intent::Command(call)) = route else {
        panic!("expected a command for the session");
    };
    assert_eq!(call.name, "review");
    assert_eq!(call.arguments, "a.rs");
    assert_eq!(call.delivery, Delivery::Queue);
}
