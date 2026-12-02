//! themegen: turns a theme declaration into every generated artefact (the web
//! token files, the Android colour resources, the iOS colour catalogue and the
//! theme JSON schema), and with `--check` proves the files on disk match a
//! fresh generation byte for byte (gate G2).
#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "the binary's command-line output and exit code"
)]

mod android;
mod android_fonts;
mod android_neutrals;
mod android_pairs;
mod android_res;
mod android_shape;
mod android_type;
mod args;
mod error;
mod mobile;
mod outputs;
mod placement;
mod web;

use std::process::ExitCode;

use args::{Args, Mode};
use error::Error;

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(error) => {
            eprintln!("themegen: {error}");
            ExitCode::from(2)
        },
    }
}

fn run() -> Result<ExitCode, Error> {
    let args = Args::parse(std::env::args().skip(1))?;
    match args.mode {
        Mode::Help => {
            println!("{}", args::USAGE);
            Ok(ExitCode::SUCCESS)
        },
        Mode::Version => {
            println!("themegen {}", env!("CARGO_PKG_VERSION"));
            for (id, digest) in outputs::theme_digests(&args.theme_dir)? {
                println!("{id} {digest}");
            }
            Ok(ExitCode::SUCCESS)
        },
        Mode::Generate => {
            let set = outputs::generate(&args)?;
            for name in &set.unplaced {
                eprintln!("themegen: {name} has no placement; written to the fallback file");
            }
            outputs::write_all(&set.files)?;
            println!(
                "themegen: wrote {} files for theme {}",
                set.files.len(),
                args.theme
            );
            Ok(ExitCode::SUCCESS)
        },
        Mode::Check => {
            let set = outputs::generate(&args)?;
            let differences = outputs::check_all(&set.files)?;
            if differences.is_empty() {
                println!(
                    "themegen: {} generated files match theme {}",
                    set.files.len(),
                    args.theme
                );
                Ok(ExitCode::SUCCESS)
            } else {
                for difference in &differences {
                    eprintln!("themegen: {difference}");
                }
                eprintln!(
                    "themegen: {} files differ; run `just ui-themegen`",
                    differences.len()
                );
                Ok(ExitCode::FAILURE)
            }
        },
    }
}
