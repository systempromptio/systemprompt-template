//! How a Drive error reads once reduced: as the window's problem and the
//! section's text.

use systemprompt_device::client::{ClientError, TransportFailure};
use systemprompt_drive::error::DriveError;
use systemprompt_ui_screens::build::drive::DriveFailure;
use systemprompt_ui_sections::drive::DriveProblem as Section;
use systemprompt_ui_sections::scheduled::InstanceFault;
use systemprompt_ui_views::components::locale::Locale;

use super::{DriveProblem, problem};

fn answered(status: u16) -> DriveError {
    DriveError::Client(ClientError::Protocol {
        endpoint: "documents.content",
        status: Some(status),
        what: format!("unexpected status {status}"),
        detail: None,
    })
}

#[test]
fn a_gone_file_is_the_missing_file_problem_end_to_end() {
    let heard = problem(&answered(410));
    assert_eq!(heard, DriveProblem::MissingFile);
    let section = crate::live::drive::port::problem(heard);
    assert_eq!(section, Section::MissingFile);
    let said = section.text(Locale::En);
    assert!(said.contains("missing on the instance"), "{said}");
    assert!(!said.contains("again"), "{said}");
    for locale in [Locale::Es, Locale::Fr, Locale::Nl] {
        assert_ne!(section.text(locale), said);
    }
}

#[test]
fn an_unnamed_answer_keeps_its_status() {
    let heard = problem(&answered(418));
    assert_eq!(heard, DriveProblem::Status(418));
    assert_eq!(
        crate::live::drive::port::problem(heard),
        Section::Instance(InstanceFault::Answer(Some(418)))
    );
}

#[test]
fn a_named_failure_stays_as_core_reduced_it() {
    let gone = DriveError::NotFound {
        endpoint: "documents.get",
        error_key: None,
    };
    assert_eq!(problem(&gone), DriveProblem::Failed(DriveFailure::NotFound));
    let down = DriveError::Client(ClientError::Unreachable {
        endpoint: "documents.get",
        cause: TransportFailure::Status { status: 503 },
    });
    assert_eq!(
        problem(&down),
        DriveProblem::Failed(DriveFailure::Unreachable)
    );
}
