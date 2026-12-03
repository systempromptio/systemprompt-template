//! Settings on the phone: the shared section's state, the look this phone
//! keeps for itself, and the choices the client is still saving.
//!
//! The scheme and the notification switch are the mobile core's
//! preferences, saved through the client; the colour theme, the text size,
//! motion and the language are kept in the device's own store under one
//! key. Which page is open is the route stack's, as for every pushed page.

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::{
    BRAND_COLOURS, TextPrefs, colour_themes, set_colour_theme, set_text,
};
use systemprompt_ui_sections::settings::{
    Change, ChoiceTicket, Device, MotionChoice, SettingsState, TextStep, ThemeChoice,
};

use super::PhoneState;
use crate::model::ThemeWord;

// Why: the key the look is kept under, beside the core's own settings.
pub const LOOK_KEY: &str = "systemprompt.look";

/// The look this phone keeps for itself between launches.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeptLook {
    // Why: None is the brand's own colours.
    pub theme: Option<String>,
    pub text: TextStep,
    pub motion: MotionChoice,
}

const fn motion_word(motion: MotionChoice) -> &'static str {
    match motion {
        MotionChoice::System => "system",
        MotionChoice::Reduced => "reduced",
        MotionChoice::Full => "full",
    }
}

fn motion_of(word: &str) -> Option<MotionChoice> {
    MotionChoice::ALL
        .into_iter()
        .find(|motion| motion_word(*motion) == word)
}

impl KeptLook {
    // Why: one line, `theme;step;motion;language`, so a field a later build
    // adds is one more part and an older line still reads.
    #[must_use]
    pub fn kept(&self, locale: Locale) -> String {
        format!(
            "{};{};{};{}",
            self.theme.as_deref().unwrap_or(BRAND_COLOURS),
            self.text.get(),
            motion_word(self.motion),
            locale.tag()
        )
    }

    // Why: a part that does not read is its default, never a refusal of
    // the whole line; a colour theme this build lacks is the brand's.
    #[must_use]
    pub fn read(kept: &str) -> (Self, Option<Locale>) {
        let mut parts = kept.split(';');
        let theme = parts
            .next()
            .filter(|id| *id != BRAND_COLOURS && colour_themes().iter().any(|t| t.id == *id))
            .map(str::to_owned);
        let text = parts
            .next()
            .and_then(|step| step.parse().ok())
            .map_or_else(TextStep::default, TextStep::new);
        let motion = parts.next().and_then(motion_of).unwrap_or_default();
        let locale = parts.next().and_then(Locale::parse);
        (
            Self {
                theme,
                text,
                motion,
            },
            locale,
        )
    }
}

/// What Settings holds on the phone.
#[derive(Debug)]
pub struct PhoneSettings {
    pub page: SettingsState,
    pub look: KeptLook,
    // Why: choices handed to the client, settled when its preferences
    // answer with them or say the save failed.
    pub(super) waiting: Vec<(ChoiceTicket, Change)>,
}

impl Default for PhoneSettings {
    fn default() -> Self {
        Self {
            page: SettingsState::on(Device::PHONE),
            look: KeptLook::default(),
            waiting: Vec::new(),
        }
    }
}

pub(super) const fn choice(theme: ThemeWord) -> ThemeChoice {
    match theme {
        ThemeWord::System => ThemeChoice::System,
        ThemeWord::Light => ThemeChoice::Light,
        ThemeWord::Dark => ThemeChoice::Dark,
    }
}

pub(super) const fn word(choice: ThemeChoice) -> ThemeWord {
    match choice {
        ThemeChoice::System => ThemeWord::System,
        ThemeChoice::Light => ThemeWord::Light,
        ThemeChoice::Dark => ThemeWord::Dark,
    }
}

impl PhoneState {
    // Why: the theme's colour set and type scale are the process's, so only
    // a phone with a client (the running app) sets them; one without (a
    // test, a picture) keeps the choice and leaves the process as it is.
    pub(super) fn apply_look(&self) -> bool {
        if self.client.is_none() {
            return true;
        }
        let look = &self.settings.look;
        set_text(TextPrefs {
            size_step: look.text.get(),
            ..TextPrefs::default()
        });
        set_colour_theme(look.theme.as_deref()).is_ok()
    }

    pub(super) fn keep_look(&self) -> bool {
        let kept = self.settings.look.kept(self.locale);
        self.platform.write_kept(LOOK_KEY, &kept)
    }

    // Why: at launch, what the device kept is the look before any page is
    // drawn; a language kept there is the one the person chose.
    pub(super) fn restore_look(&mut self) {
        let Some(kept) = self.platform.read_kept(LOOK_KEY) else {
            return;
        };
        let (look, locale) = KeptLook::read(&kept);
        self.settings.look = look;
        if let Some(locale) = locale {
            self.locale = locale;
        }
        if !self.apply_look() {
            self.settings.look.theme = None;
        }
    }
}
