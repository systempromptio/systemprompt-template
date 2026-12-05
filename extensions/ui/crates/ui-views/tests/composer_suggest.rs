// The composer's lists and files: "/" opening the draft asks for the
// commands and "@" before a word for the files, each only when the host
// offers it; a choice rewrites the draft in the engine's form; a paste asks
// for a copied image; each attachment names its kind and size, and a file
// the composer could not take says why in one line.

use std::path::PathBuf;

use systemprompt_models::session::run::AttachmentInput;
use systemprompt_ui_views::components::theme::rune::{Key, KeyEvent, Mods, Runtime};
use systemprompt_ui_views::composer::{
    AttachmentDetail, AttachmentKind, ComposerIntent, INPUT_KEY, Refusal, Trigger, trigger,
    with_command, with_mention,
};

use crate::conv::{BRAND, DESKTOP, Run, SessionHost, run_at};

fn typed(rt: &mut Runtime<SessionHost>, words: &str) {
    rt.key(KeyEvent {
        key: Key::Text(words.to_owned()),
        mods: Mods::default(),
    });
    rt.frame(1.0 / 60.0);
}

fn focused(host: SessionHost) -> Runtime<SessionHost> {
    let mut rt = run_at(host, DESKTOP);
    Run::tap(&mut rt, INPUT_KEY);
    rt.frame(1.0 / 60.0);
    rt
}

#[test]
fn the_draft_names_the_list_it_asks_for() {
    assert_eq!(trigger("/"), Some(Trigger::Command(String::new())));
    assert_eq!(trigger("/rev"), Some(Trigger::Command("rev".to_owned())));
    assert_eq!(
        trigger("/review now"),
        None,
        "a command with arguments asks for nothing"
    );
    assert_eq!(
        trigger("look at @src/ma"),
        Some(Trigger::Mention("src/ma".to_owned()))
    );
    assert_eq!(
        trigger("mail me@"),
        None,
        "an @ inside a word is no mention"
    );
    assert_eq!(trigger("plain words"), None);
    assert_eq!(trigger("a/b"), None, "only a leading slash is a command");
}

#[test]
fn a_choice_rewrites_the_draft_in_the_engines_form() {
    assert_eq!(with_command("compact"), "/compact ");
    assert_eq!(
        with_mention("look at @ma", "src/main.rs"),
        "look at @src/main.rs "
    );
    assert_eq!(
        with_mention("look at", "src/main.rs"),
        "look at@src/main.rs "
    );
}

#[test]
fn typing_a_slash_or_an_at_asks_for_its_list() {
    let mut rt = focused(SessionHost::new(BRAND, false));
    typed(&mut rt, "/");
    rt.update(|h, _| assert_eq!(h.c_intents, [ComposerIntent::Commands]));
    let mut rt = focused(SessionHost::new(BRAND, false));
    typed(&mut rt, "see ");
    typed(&mut rt, "@");
    rt.update(|h, _| assert_eq!(h.c_intents, [ComposerIntent::Mentions]));
}

#[test]
fn a_list_left_out_is_never_asked_for() {
    let mut host = SessionHost::new(BRAND, false);
    host.offers.commands = false;
    host.offers.mentions = false;
    let mut rt = focused(host);
    typed(&mut rt, "/");
    typed(&mut rt, " @");
    rt.update(|h, _| assert!(h.c_intents.is_empty(), "{:?}", h.c_intents));
}

fn chord(rt: &mut Runtime<SessionHost>, key: &str) {
    rt.key(KeyEvent {
        key: Key::Text(key.to_owned()),
        mods: Mods {
            cmd: true,
            ..Mods::default()
        },
    });
    rt.frame(1.0 / 60.0);
}

#[test]
fn a_paste_asks_for_a_copied_image_and_mod_u_for_files() {
    let mut rt = focused(SessionHost::new(BRAND, false));
    chord(&mut rt, "v");
    chord(&mut rt, "u");
    rt.update(|h, _| {
        assert_eq!(
            h.c_intents,
            [ComposerIntent::PasteImage, ComposerIntent::Attach]
        );
    });
}

#[test]
fn each_file_says_its_kind_and_size_and_a_refused_one_why() {
    let mut host = SessionHost::new(BRAND, false);
    host.composer.attachments = vec![AttachmentInput::Path(PathBuf::from("/work/shot.png"))];
    host.composer.details.insert(
        "shot.png".to_owned(),
        AttachmentDetail {
            kind: AttachmentKind::Image,
            bytes: 1_572_864,
        },
    );
    host.composer.refused = vec![Refusal {
        name: "huge.bin".to_owned(),
        cause: "Over the 10 MB limit".to_owned(),
    }];
    let rt = run_at(host, DESKTOP);
    let labels: Vec<String> = rt
        .elements()
        .into_iter()
        .filter(|e| e.path.contains("composer-chips") && e.role == "group")
        .filter_map(|e| e.label)
        .collect();
    assert_eq!(
        labels,
        ["shot.png, Image, 1.5 MB", "huge.bin, Over the 10 MB limit"]
    );
}
