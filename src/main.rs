//! Entry point for the systemprompt.io template binary: runs the composition
//! of the flavour this build selected, and (in a flavour with agent runs) the
//! `headless` entry the `Remote` runtime starts this same binary as.

use std::process::ExitCode;

fn main() -> Result<ExitCode, systemprompt::RunError> {
    #[cfg(feature = "flavour-agents")]
    {
        let mut args = std::env::args().skip(1);
        if args.next().as_deref() == Some(systemprompt::remote::HEADLESS) {
            return Ok(systemprompt::remote::headless(
                args.collect(),
                systemprompt::remote::reference_role(),
            ));
        }
    }
    systemprompt_template::composition().run()
}
