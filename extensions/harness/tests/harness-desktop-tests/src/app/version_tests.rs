use systemprompt_harness_brand::Identity;
use systemprompt_harness_shell::app::version;
use systemprompt_harness_views::app::headless::{self, Invocation};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|arg| (*arg).to_owned()).collect()
}

#[test]
fn the_long_and_the_short_flag_ask_for_the_version() {
    assert!(version::requested(&args(&["--version"])));
    assert!(version::requested(&args(&["-V"])));
    assert!(version::requested(&args(&["--version", "/work/project"])));
}

#[test]
fn only_the_first_argument_asks_for_the_version() {
    assert!(!version::requested(&[]));
    assert!(!version::requested(&args(&["-v"])));
    assert!(!version::requested(&args(&["--Version"])));
    assert!(!version::requested(&args(&["/work/project", "--version"])));
    assert!(!version::requested(&args(&["run", "--version"])));
}

#[test]
fn a_version_request_is_not_a_subcommand() {
    assert_eq!(
        headless::invocation(args(&["--version"])),
        Invocation::Window
    );
    assert_eq!(headless::invocation(args(&["-V"])), Invocation::Window);
}

#[test]
fn the_line_is_the_display_name_then_the_version() {
    let identity = systemprompt_harness_brand::identity();
    assert_eq!(
        version::line(identity),
        format!("{} {}", identity.display_name(), identity.version())
    );
    for (brand, channel) in Identity::ALL {
        let build = Identity::of(brand, channel);
        let line = version::line(build);
        assert!(line.starts_with("systemprompt Harness"), "{line}");
        assert!(line.ends_with(build.version()), "{line}");
        assert!(!line.contains('\n'), "{line}");
    }
}
