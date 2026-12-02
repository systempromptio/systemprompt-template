//! The motion audit's command line.
//!   systemprompt-ui-motion-audit [--out DIR] [--budgets FILE] [--flow ID]...
//!       run the flows (all by default), print the table and the measured
//!       budgets, write report.json and report.txt under DIR, and exit 1
//!       on motion outside the allowed table (N1), a U2 failure or a
//!       measurement over a frozen budget
//!   systemprompt-ui-motion-audit --self-test
//!       run the broken fixtures, each of which must fail; exit 1 if one
//!       passes
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary's command-line output and exit code"
)]

use std::path::PathBuf;
use std::process::ExitCode;
use std::{env, fs};

use systemprompt_ui_motion_audit::budgets::{self, Budgets};
use systemprompt_ui_motion_audit::error::AuditError;
use systemprompt_ui_motion_audit::report::{self, Report};
use systemprompt_ui_motion_audit::{fixtures, flows};

const USAGE: &str =
    "usage: systemprompt-ui-motion-audit [--out DIR] [--budgets FILE] [--flow ID]... | --self-test";

struct Args {
    out: Option<PathBuf>,
    budgets: Option<PathBuf>,
    only: Vec<String>,
    self_test: bool,
}

#[derive(Debug, thiserror::Error)]
enum ArgsError {
    #[error("{0} needs a value")]
    Needs(String),
    #[error("unknown argument {0}")]
    Unknown(String),
}

fn args() -> Result<Args, ArgsError> {
    let mut a = Args {
        out: None,
        budgets: None,
        only: Vec::new(),
        self_test: false,
    };
    let mut it = env::args().skip(1);
    while let Some(arg) = it.next() {
        let mut value = || it.next().ok_or_else(|| ArgsError::Needs(arg.clone()));
        match arg.as_str() {
            "--out" => a.out = Some(PathBuf::from(value()?)),
            "--budgets" => a.budgets = Some(PathBuf::from(value()?)),
            "--flow" => a.only.push(value()?),
            "--self-test" => a.self_test = true,
            _ => return Err(ArgsError::Unknown(arg)),
        }
    }
    Ok(a)
}

const fn profile() -> &'static str {
    if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    }
}

fn self_test() -> ExitCode {
    let mut wrong = 0;
    for flow in fixtures::all() {
        let r = report::run(flow);
        let failed = !r.motion_pass;
        println!(
            "  {}  {} (N1 {})",
            if failed { "ok   " } else { "WRONG" },
            r.id,
            r.motion_pass
        );
        wrong += usize::from(!failed);
    }
    println!("motion-audit: self-test, {wrong} fixture(s) passed that must fail");
    if wrong == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn audit(a: &Args) -> Result<bool, AuditError> {
    let budgets = a.budgets.as_deref().map(Budgets::load).transpose()?;
    let chosen: Vec<_> = flows::all()
        .into_iter()
        .filter(|f| a.only.is_empty() || a.only.iter().any(|id| id == f.id()))
        .collect();
    if chosen.is_empty() {
        return Err(AuditError::NoFlow(a.only.clone()));
    }
    let flows: Vec<_> = chosen.into_iter().map(report::run).collect();
    let measured: Vec<_> = flows.iter().map(|f| (f.id, &f.timing)).collect();
    let over_budget = budgets
        .as_ref()
        .map(|b| b.over(&measured))
        .unwrap_or_default();
    let frozen = budgets::measured(&measured);
    let report = Report {
        profile: profile(),
        over_budget,
        budgets_provisional: budgets.as_ref().is_none_or(|b| b.provisional),
        flows,
    };
    let table = report.table();
    print!("{table}");
    let pasted = serde_json::to_string_pretty(&frozen).map_err(AuditError::json("budgets"))?;
    println!(
        "motion-audit: measured budgets ({} build), in budgets.json's shape:\n{pasted}",
        profile()
    );
    if let Some(dir) = &a.out {
        fs::create_dir_all(dir).map_err(AuditError::io(dir))?;
        let path = dir.join("report.json");
        let json = serde_json::to_string_pretty(&report).map_err(AuditError::json(&path))?;
        fs::write(&path, json + "\n").map_err(AuditError::io(&path))?;
        let path = dir.join("report.txt");
        fs::write(&path, table).map_err(AuditError::io(&path))?;
        let path = dir.join("measured-budgets.json");
        fs::write(&path, pasted + "\n").map_err(AuditError::io(&path))?;
    }
    Ok(!report.failed())
}

fn main() -> ExitCode {
    let a = match args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("motion-audit: {e}\n{USAGE}");
            return ExitCode::from(2);
        },
    };
    if a.self_test {
        return self_test();
    }
    match audit(&a) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("motion-audit: FAILED");
            ExitCode::FAILURE
        },
        Err(e) => {
            eprintln!("motion-audit: {e}");
            ExitCode::FAILURE
        },
    }
}
