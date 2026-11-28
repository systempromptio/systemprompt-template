//! What the composer footer names the agent, and the launch options the app
//! takes.

use systemprompt_harness_views::app::deeplink::{ArgsError, parse_args};
use systemprompt_harness_views::pickers::state::agent_label;

#[test]
#[ignore = "parity ledger: the agent label is the agent name as written, not title-cased per word"]
fn the_agent_label_is_title_cased_per_word() {
    assert_eq!(agent_label(Some("code-review")), "Code-Review");
}

#[test]
fn a_launch_option_naming_an_agent_or_a_model_is_refused_as_unknown() {
    for option in ["--agent", "--model"] {
        let parsed = parse_args("systemprompt", [option.to_owned(), "plan".to_owned()]);
        assert_eq!(
            parsed,
            Err(ArgsError::UnknownOption {
                option: option.to_owned()
            })
        );
    }
}
