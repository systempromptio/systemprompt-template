//! The in-process tours the host runs without a window: every tour state
//! over the matrix, and the live view held to the native bar.

use systemprompt_ui_desktop::live::tour as live_tour;
use systemprompt_ui_desktop::tour;
use systemprompt_ui_views::components::theme::{UiTheme, install};

use crate::cli::Cli;

pub(crate) fn tour_run(cli: &Cli, mode: tour::run::Mode) -> Result<(), String> {
    let plan = tour::run::Plan {
        mode,
        out: &cli.out,
        dir: &cli.expect,
        groups: &cli.groups,
        jobs: cli.jobs,
    };
    let (failures, cells) = tour::run::run(&plan);
    for failure in &failures {
        eprintln!("ui-tour: FAIL {failure}");
    }
    if !failures.is_empty() {
        return Err(format!(
            "ui-tour: {} failed assertions over {cells} state cells",
            failures.len()
        ));
    }
    let states = tour::states()
        .filter(|s| cli.groups.is_empty() || cli.groups.iter().any(|g| g == s.group))
        .count();
    println!("ui-tour: {states} states, {cells} cells, every tree assertion holds");
    Ok(())
}

// Why: a violation exits 1, apart from a run that could not start (2).
pub(crate) fn tour_live(cli: &Cli) -> Result<(), String> {
    let root = cli
        .data_root
        .as_deref()
        .ok_or_else(|| "--tour live needs --data-root <dir>".to_owned())?;
    install(UiTheme::embedded(cli.brand));
    let observed = live_tour::observe(root)?;
    let broken = live_tour::hold(&observed, cli.brand);
    for violation in &broken {
        eprintln!("ui-tour live: FAIL {violation}");
    }
    if !broken.is_empty() {
        eprintln!(
            "ui-tour live: {} violations of the native bar",
            broken.len()
        );
        std::process::exit(1);
    }
    println!(
        "ui-tour live: {} scenes, {} cells each, the native bar holds",
        live_tour::SCENES.len(),
        live_tour::cells(cli.brand).len()
    );
    Ok(())
}
