// Pictures of every scene at Compact in both schemes, drawn headless by
// Rune's own snapshot path. Ignored by default: it needs a GPU adapter.
// Run with:
//   PHONE_PICTURES=/some/dir cargo test --locked -p systemprompt-ui-phone \
//     --test phone pictures -- --ignored
// PHONE_PICTURES_ONLY=schedule draws only the scenes whose name holds that.
// PHONE_PICTURES_SIZE=390x1800 draws a taller window, to see a whole page.

use systemprompt_ui_phone::components::theme::rune::App;
use systemprompt_ui_phone::entry::spec;

use crate::scenes;
use crate::support::COMPACT;

#[test]
#[ignore = "draws with the GPU; run on demand to look at the screens"]
fn pictures() {
    let dir =
        std::env::var("PHONE_PICTURES").unwrap_or_else(|_| "target/phone-pictures".to_owned());
    std::fs::create_dir_all(&dir).expect("a picture folder");
    let size = std::env::var("PHONE_PICTURES_SIZE")
        .unwrap_or_else(|_| format!("{}x{}", COMPACT.0, COMPACT.1));
    let only = std::env::var("PHONE_PICTURES_ONLY").unwrap_or_default();
    for (name, scene) in scenes::ALL.iter().filter(|(name, _)| name.contains(&only)) {
        for theme in ["dark", "light"] {
            let path = format!("{dir}/{name}-{theme}.png");
            let state = scene();
            App::new(spec())
                .init(move || state)
                .args(
                    [
                        "--snap", &path, "--size", &size, "--theme", theme, "--settle", "--scale",
                        "2",
                    ]
                    .map(String::from),
                )
                .try_run()
                .expect("a picture");
        }
    }
}
