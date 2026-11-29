//! Theme generator. A stub until F1a wave B: prints its version, and fails on
//! `--check` so no gate can pass against it by accident.

use std::process::ExitCode;

fn main() -> ExitCode {
    println!("themegen {}", env!("CARGO_PKG_VERSION"));
    if std::env::args().skip(1).any(|a| a == "--check") {
        eprintln!("themegen: --check is not implemented until F1a wave B");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
