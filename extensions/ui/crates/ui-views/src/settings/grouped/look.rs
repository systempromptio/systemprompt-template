//! The Appearance page: the colour scheme, the colour theme, the text
//! size, motion and the language, each a group of checked rows.

use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::El;
use systemprompt_ui_sections::settings::{
    Change, Look, MotionChoice, SettingsState, TextStep, ThemeChoice,
};

use super::Send;
use super::parts::{ChoiceRow, Group, choice, held, set};
use super::root::scheme;
use super::words::PageWords;

const fn motion(choice: MotionChoice) -> (PageWords, &'static str) {
    match choice {
        MotionChoice::System => (PageWords::System, "system"),
        MotionChoice::Reduced => (PageWords::MotionReduced, "reduced"),
        MotionChoice::Full => (PageWords::MotionFull, "full"),
    }
}

const fn scheme_id(choice: ThemeChoice) -> &'static str {
    match choice {
        ThemeChoice::System => "system",
        ThemeChoice::Light => "light",
        ThemeChoice::Dark => "dark",
    }
}

const SIZES: [PageWords; 5] = [
    PageWords::SizeSmall,
    PageWords::SizeDefault,
    PageWords::SizeLarge,
    PageWords::SizeLarger,
    PageWords::SizeLargest,
];

// Why: every group here is the same shape, a list of options with one held,
// so each is the options' words, their keys and the change one makes.
fn options<S: 'static>(
    t: &Tokens,
    l: Locale,
    send: Send<S>,
    rows: impl IntoIterator<Item = (String, String, bool, Change)>,
) -> Vec<El> {
    rows.into_iter()
        .map(|(key, title, chosen, change)| {
            let row = ChoiceRow {
                key,
                title: &title,
                about: None,
                chosen,
            };
            choice(t, l, &row, set(send, change))
        })
        .collect()
}

fn groups<S: 'static>(t: &Tokens, state: &SettingsState, look: &Look, send: Send<S>) -> Vec<El> {
    let l = state.locale;
    let w = |word: PageWords| word.text(l);
    let device = [("device", state.device.name(l))];
    let schemes = ThemeChoice::ALL.into_iter().map(|option| {
        let key = format!("scheme-{}", scheme_id(option));
        let words = w(scheme(option)).to_owned();
        (key, words, look.scheme == option, Change::Scheme(option))
    });
    let themes = look.themes.iter().map(|theme| {
        (
            format!("theme-{}", theme.id),
            theme.name.clone(),
            look.theme == theme.id,
            Change::Theme(theme.id.clone()),
        )
    });
    let sizes = TextStep::ALL.into_iter().zip(SIZES).map(|(step, words)| {
        (
            format!("text-{}", step.get()),
            w(words).to_owned(),
            look.text == step,
            Change::Text(step),
        )
    });
    let motions = MotionChoice::ALL.into_iter().map(|option| {
        let (words, id) = motion(option);
        (
            format!("motion-{id}"),
            w(words).to_owned(),
            look.motion == option,
            Change::Motion(option),
        )
    });
    let languages = Locale::ALL.into_iter().map(|locale| {
        (
            format!("language-{}", locale.tag()),
            locale.endonym().to_owned(),
            look.language == locale,
            Change::Language(locale),
        )
    });
    let mut out = vec![
        Group::new("scheme", options(t, l, send, schemes))
            .header(w(PageWords::Scheme))
            .note(PageWords::SchemeNote.say(l, &device))
            .draw(t),
    ];
    out.push(
        Group::new("text", options(t, l, send, sizes))
            .header(w(PageWords::TextSize))
            .draw(t),
    );
    out.push(
        Group::new("motion", options(t, l, send, motions))
            .header(w(PageWords::Motion))
            .note(PageWords::MotionNote.say(l, &device))
            .draw(t),
    );
    out.push(
        Group::new("language", options(t, l, send, languages))
            .header(w(PageWords::Language))
            .draw(t),
    );
    if !look.themes.is_empty() {
        out.push(
            Group::new("theme", options(t, l, send, themes))
                .header(w(PageWords::ColourTheme))
                .draw(t),
        );
    }
    out
}

pub(super) fn appearance<S: 'static>(t: &Tokens, state: &SettingsState, send: Send<S>) -> Vec<El> {
    held(t, state, &state.look, send, |look| {
        groups(t, state, look, send)
    })
}
