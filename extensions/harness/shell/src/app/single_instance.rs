//! One running app per data root.
//!
//! A later start hands its arguments and working directory to the running app
//! and exits, whether or not the hand-off was acknowledged. The lock, the
//! endpoint and every bounded wait are core's
//! `systemprompt_device::platform::instance`; this module only turns a
//! hand-off back into a `LaunchRequest` and runs the accept loop as an owned
//! task of the services' `BackgroundTasks`, so it stops at shutdown.

use std::path::Path;

use systemprompt_device::platform::instance::{
    self, Acquisition, HandOff, InstanceError, InstanceGuard,
};
use systemprompt_traits::BackgroundTasks;
use tokio::sync::mpsc::UnboundedSender;

use systemprompt_harness_views::app::deeplink::{self, LaunchRequest};

const LISTEN_TASK: &str = "single-instance";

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
            if let Err(error) = running.hand_off(&hand_off).await {
                tracing::warn!(error = %error, "the running app did not take this start");
            }
            Ok(Instance::Forwarded)
        },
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
