//! One running app per data root.
//!
//! A later start hands its arguments and working directory to the running app
//! and exits. A start that can neither claim the data root nor reach the
//! running app is refused: [`refusal`] turns the error into the message the
//! shell prints and logs and the status it exits with. The lock, the
//! endpoint and every bounded wait are core's
//! `systemprompt_device::platform::instance`; this module only turns a
//! hand-off back into a `LaunchRequest` and runs the accept loop as an owned
//! task of the services' `BackgroundTasks`, so it stops at shutdown.

use std::path::Path;

pub use systemprompt_device::platform::instance::InstanceError;
use systemprompt_device::platform::instance::{self, Acquisition, HandOff, InstanceGuard};
use systemprompt_traits::BackgroundTasks;
use tokio::sync::mpsc::UnboundedSender;

use systemprompt_harness_views::app::deeplink::{self, LaunchRequest};

const LISTEN_TASK: &str = "single-instance";

// Why: The exit status of a start the single instance refused.
pub const REFUSED_STATUS: u8 = 1;

#[derive(Debug)]
pub enum Instance {
    Primary(InstanceGuard),
    Forwarded,
}

pub async fn acquire(data_root: &Path, arguments: Vec<String>) -> Result<Instance, InstanceError> {
    match instance::acquire(data_root)? {
        Acquisition::Primary(guard) => Ok(Instance::Primary(guard)),
        Acquisition::Secondary(running) => {
            let hand_off = HandOff {
                arguments,
                working_directory: std::env::current_dir().ok(),
            };
            running.hand_off(&hand_off).await?;
            Ok(Instance::Forwarded)
        },
    }
}

/// What a refused start reports on standard error and in the log, and the
/// status the process exits with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub message: String,
    pub status: u8,
}

#[must_use]
pub fn refusal(error: &InstanceError) -> Refusal {
    let message = match error {
        InstanceError::EndpointTooLong { .. } => {
            format!("the app could not start: {error}; use a data root with a shorter path")
        },
        InstanceError::Unreachable { .. } | InstanceError::Rejected { .. } => {
            format!("the running app did not take this start: {error}")
        },
        _ => format!("the app could not start: {error}"),
    };
    Refusal {
        message,
        status: REFUSED_STATUS,
    }
}

fn request_of(scheme: &str, hand_off: HandOff) -> LaunchRequest {
    let mut request = deeplink::parse_args(scheme, hand_off.arguments).unwrap_or_else(|error| {
        tracing::warn!(error = %error, "a later start's command line not understood");
        LaunchRequest::default()
    });
    request.directory = request
        .directory
        .map(|directory| match &hand_off.working_directory {
            Some(base) if directory.is_relative() => base.join(directory),
            _ => directory,
        });
    request
}

pub fn serve(
    mut guard: InstanceGuard,
    scheme: &'static str,
    tasks: &BackgroundTasks,
    requests: UnboundedSender<LaunchRequest>,
) {
    tasks.spawn_cancellable(LISTEN_TASK, move |cancel| async move {
        loop {
            let hand_off = tokio::select! {
                () = cancel.cancelled() => return,
                hand_off = guard.accept() => hand_off,
            };
            match hand_off {
                Ok(hand_off) => {
                    if requests.send(request_of(scheme, hand_off)).is_err() {
                        return;
                    }
                },
                Err(error) => {
                    tracing::warn!(error = %error, "stopped listening for other starts");
                    return;
                },
            }
        }
    });
}
