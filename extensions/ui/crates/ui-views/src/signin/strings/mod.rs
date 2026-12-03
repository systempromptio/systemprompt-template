//! Every word the sign-in flow shows, one table per language, so the view
//! bodies hold none.

mod hold;
mod key;
mod problem;

pub(crate) use hold::{HoldWords, build_refused, key_line, pairing_fault, sync_cause};
pub(crate) use problem::{address_problem, problem};

use systemprompt_ui_components::locale::{Catalogue, Locale};

mod en;
mod es;
mod fr;
mod nl;

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum SignInWords {
        Flow,
        Welcome,
        WelcomeBody,
        Begin,
        Instance,
        Address,
        AddressHelp,
        Known,
        Continue,
        Checking,
        Browser,
        OpenBrowser,
        Waiting,
        WaitingBody,
        Code,
        CodeBody,
        Copy,
        Back,
        Success,
        OpenApp,
        Retry,
        Other,
        BrowserBody,
        SuccessBody,
        AddressEmpty,
        AddressNotAnInstance,
        UnreachableTitle,
        UnreachableCause,
        UnreachableNext,
        RefusedTitle,
        RefusedCause,
        RefusedNext,
        ExpiredTitle,
        ExpiredCause,
        ExpiredNext,
        OfflineTitle,
        OfflineCause,
        OfflineNext,
        IncompatibleTitle,
        IncompatibleCause,
        IncompatibleNext,
        RateLimitedTitle,
        RateLimitedCause,
        RateLimitedNext,
        InsecureTitle,
        InsecureCause,
        InsecureNext,
        NoHostTitle,
        NoHostCause,
        NoHostNext,
        NotEnabledTitle,
        NotEnabledCause,
        NotEnabledNext,
        UnexpectedTitle,
        UnexpectedCause,
        UnexpectedNext,
        CleartextTitle,
        CleartextCause,
        CleartextNext,
        CertificateTitle,
        CertificateCause,
        CertificateNext,
        UpdateFailedTitle,
        UpdateFailedNext,
        Fact,
        Sentence,
        CauseAndNext,
        Update,
        UpdateTitle,
        Updating,
        ThisApp,
        InstanceAccepts,
        CheckAgain,
        AskAdmin,
        UpdatingFetching,
        UpdatingPercent,
        OrLater,
        PitchHead,
        PitchIntegrated,
        PitchPersonal,
        PitchSecure,
        BrandFoot,
        Cancel,
        DeniedTitle,
        DeniedCause,
        DeniedNext,
        AccountsTitle,
        AccountsCause,
        AccountsNext,
        Choose,
        ChooseBody,
        ChooseList,
        Finish,
        Finalizing,
        FinalizingBody,
        SkillsOne,
        SkillsOther,
        AgentsOne,
        AgentsOther,
        ServersOne,
        ServersOther,
        Counts,
    }
}

impl Catalogue for SignInWords {
    fn text(self, locale: Locale) -> &'static str {
        match locale {
            Locale::En => en::text(self),
            Locale::Es => es::text(self),
            Locale::Fr => fr::text(self),
            Locale::Nl => nl::text(self),
        }
    }
}

pub(crate) const ADDRESS_HINT: &str = "acme.systemprompt.io";
pub(crate) const SUBMIT_KEYS: [&str; 1] = ["Enter"];

#[must_use]
pub(crate) fn default_hint(address: &str) -> String {
    address.to_owned()
}

#[must_use]
pub(crate) fn say<K: Catalogue>(locale: Locale, key: K, name: &'static str, value: &str) -> String {
    key.say(locale, &[(name, value)])
}

#[must_use]
pub(crate) fn fact(locale: Locale, label: &str, value: &str) -> String {
    SignInWords::Fact.say(locale, &[("label", label), ("value", value)])
}

#[must_use]
pub(crate) fn sentence(locale: Locale, cause: &str) -> String {
    say(locale, SignInWords::Sentence, "cause", cause)
}

#[must_use]
pub(crate) fn cause_and_next(locale: Locale, cause: &str, next: &str) -> String {
    SignInWords::CauseAndNext.say(locale, &[("cause", cause), ("next", next)])
}

// Why: the app restarts on its own once the installer has the update, so
// the step says so rather than offer a button.
#[must_use]
pub(crate) fn updating(locale: Locale, percent: Option<u8>) -> String {
    percent.map_or_else(
        || SignInWords::UpdatingFetching.text(locale).to_owned(),
        |percent| {
            say(
                locale,
                SignInWords::UpdatingPercent,
                "percent",
                &percent.to_string(),
            )
        },
    )
}

pub(crate) const PITCH_LINES: [SignInWords; 3] = [
    SignInWords::PitchIntegrated,
    SignInWords::PitchPersonal,
    SignInWords::PitchSecure,
];

pub(crate) use key::grouped;

// Why: what an instance offers to sync, one counted phrase per kind.
#[must_use]
pub(crate) fn counts(locale: Locale, skills: u32, agents: u32, servers: u32) -> String {
    let say = |one, other, n: u32| {
        systemprompt_ui_components::locale::Plural::new(one, other).say(locale, u64::from(n), &[])
    };
    SignInWords::Counts.say(
        locale,
        &[
            (
                "skills",
                &say(SignInWords::SkillsOne, SignInWords::SkillsOther, skills),
            ),
            (
                "agents",
                &say(SignInWords::AgentsOne, SignInWords::AgentsOther, agents),
            ),
            (
                "servers",
                &say(SignInWords::ServersOne, SignInWords::ServersOther, servers),
            ),
        ],
    )
}

#[must_use]
pub(crate) fn finalizing(locale: Locale, synced: u16, total: u16) -> String {
    SignInWords::FinalizingBody.say(
        locale,
        &[
            ("synced", &synced.to_string()),
            ("total", &total.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::SignInWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<SignInWords>();
    }
}
