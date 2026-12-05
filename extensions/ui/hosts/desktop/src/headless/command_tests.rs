//! Tests for the headless subcommands run against in-memory live paths.

use std::path::PathBuf;
use std::sync::Arc;

use systemprompt_device::secure::MemorySealer;
use systemprompt_harness::command::{ExitStatus, Streams};
use systemprompt_traits::CancellationToken;

use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("harness-headless-{name}-{}", std::process::id()))
}

fn test_host(name: &str) -> (LivePaths, HeadlessHost) {
    let dir = scratch(name);
    let paths = LivePaths::under(dir.join("root"), dir.join("home"));
    let mut host = host(systemprompt_harness_brand::identity(), &paths, None, None);
    host.sealer = Arc::new(MemorySealer::for_tests());
    (paths, host)
}

#[test]
fn the_host_runs_over_the_window_data_root() {
    let (paths, host) = test_host("root");
    let identity = systemprompt_harness_brand::identity();
    assert_eq!(host.data_root, paths.root);
    assert_eq!(host.home, paths.home);
    assert_eq!(host.info.product, identity.product());
    assert_eq!(host.info.display_name, identity.display_name());
    assert_eq!(host.layout.project_dir, identity.config_dir_name());
    assert_eq!(host.host.as_str(), crate::live::product::HOST);
    assert!(host.verdicts_enabled);
    assert_eq!(host.registrations.len(), WIRED.len());
    let root = host.root(None);
    assert_eq!(root.store_file(), paths.store_file());
    assert_eq!(root.accounts_file(), paths.accounts_file());
    let chosen = host.root(Some(paths.home.as_path()));
    assert_eq!(chosen.root, paths.home);
}

#[test]
fn the_default_paths_are_the_brand_data_root() {
    let identity = systemprompt_harness_brand::identity();
    assert_eq!(live_paths(identity).root, identity.data_root());
}

async fn run(
    host: &HeadlessHost,
    list: &[&str],
    input: &'static [u8],
) -> (ExitStatus, String, String) {
    let mut output = Vec::new();
    let mut errors = Vec::new();
    let streams = Streams {
        input,
        output: &mut output,
        errors: &mut errors,
    };
    let status = systemprompt_harness::command::execute(
        host,
        args(list),
        streams,
        &CancellationToken::new(),
    )
    .await;
    (
        status,
        String::from_utf8_lossy(&output).into_owned(),
        String::from_utf8_lossy(&errors).into_owned(),
    )
}

fn block_on<F: Future>(future: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_or_else(
            |error| panic!("a test runtime: {error}"),
            |runtime| runtime.block_on(future),
        )
}

#[test]
fn login_without_stdin_is_a_usage_error_with_exit_64() {
    let (_, host) = test_host("login");
    let (status, output, errors) = block_on(run(
        &host,
        &["login", "--instance", "http://127.0.0.1:1"],
        b"",
    ));
    assert_eq!(status, ExitStatus::Usage);
    assert_eq!(status.code(), 64);
    assert_eq!(output, "");
    assert!(errors.contains("login --stdin"), "{errors}");
}

#[test]
fn run_without_a_workspace_or_prompt_is_a_usage_error() {
    let (_, host) = test_host("run");
    for list in [
        &["run"][..],
        &["run", "--prompt", "hi"],
        &["run", "--workspace", "/w"],
        &["run", "--nope"],
    ] {
        let (status, output, errors) = block_on(run(&host, list, b""));
        assert_eq!(status, ExitStatus::Usage, "{list:?}");
        assert!(output.is_empty(), "{list:?}");
        assert!(errors.contains("usage:"), "{errors}");
    }
}
