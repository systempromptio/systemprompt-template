//! Entry point for the systemprompt.io template binary.
//!
//! Thin by design: the binary is the reference composition with the
//! template's web extension added as an install member.

use std::process::ExitCode;

use systemprompt_web_extension::WebExtension;

fn main() -> Result<ExitCode, systemprompt::RunError> {
    systemprompt::reference().with(WebExtension).run()
}
