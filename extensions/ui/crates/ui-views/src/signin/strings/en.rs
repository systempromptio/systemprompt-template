//! The sign-in flow's words in English.

use super::SignInWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: SignInWords) -> &'static str {
    match key {
        SignInWords::Flow => "Sign in",
        SignInWords::Welcome => "Welcome to Enterprise Demo",
        SignInWords::WelcomeBody => {
            "Sign in to your organisation's instance to start a governed session."
        },
        SignInWords::Begin => "Get started",
        SignInWords::Instance => "Your instance",
        SignInWords::Address => "Instance address",
        SignInWords::AddressHelp => "The address your administrator gave you.",
        SignInWords::Known => "Used on this device",
        SignInWords::Continue => "Continue",
        SignInWords::Checking => "Checking the instance",
        SignInWords::Browser => "Sign in with your browser",
        SignInWords::OpenBrowser => "Open the browser",
        SignInWords::Waiting => "Waiting for the browser",
        SignInWords::WaitingBody => {
            "Finish signing in on the page that opened. This window moves on by itself."
        },
        SignInWords::Code => "Your code",
        SignInWords::CodeBody => "Enter this code on the sign-in page when it asks for one.",
        SignInWords::Copy => "Copy the code",
        SignInWords::Back => "Back",
        SignInWords::Success => "Signed in",
        SignInWords::OpenApp => "Open Enterprise Demo",
        SignInWords::Retry => "Try again",
        SignInWords::Other => "Use another instance",
        SignInWords::BrowserBody => {
            "{{instance}} signs you in on a page in your browser, so your password never passes through this app."
        },
        SignInWords::SuccessBody => {
            "You are signed in to {{instance}}. Its policy now governs every session here."
        },
        SignInWords::AddressEmpty => "Enter an address, such as acme.systemprompt.io.",
        SignInWords::AddressNotAnInstance => {
            "No instance answers at this address. Check the spelling, or ask your administrator for it."
        },
        SignInWords::UnreachableTitle => "Instance unreachable",
        SignInWords::UnreachableCause => "{{address}} did not answer",
        SignInWords::UnreachableNext => "Check the address and your connection, then try again.",
        SignInWords::RefusedTitle => "Sign-in refused",
        SignInWords::RefusedCause => "The instance did not accept this sign-in",
        SignInWords::RefusedNext => "Try again, or ask your administrator to check your account.",
        SignInWords::ExpiredTitle => "Code expired",
        SignInWords::ExpiredCause => "The sign-in took longer than the code lasts",
        SignInWords::ExpiredNext => "Try again for a new code.",
        SignInWords::OfflineTitle => "Offline",
        SignInWords::OfflineCause => "This device has no connection",
        SignInWords::OfflineNext => "Connect to a network; the flow resumes when you try again.",
        SignInWords::IncompatibleTitle => "Update needed",
        SignInWords::IncompatibleCause => "This app is older than the instance supports",
        SignInWords::IncompatibleNext => "Install the newest version of this app, then sign in.",
        SignInWords::RateLimitedTitle => "Too many attempts",
        SignInWords::RateLimitedCause => "The instance asked this device to wait",
        SignInWords::RateLimitedNext => "Wait a minute, then try again.",
        SignInWords::InsecureTitle => "Nowhere safe to keep the sign-in",
        SignInWords::InsecureCause => {
            "This device's secure store (the system keychain) is locked or unavailable"
        },
        SignInWords::InsecureNext => "Unlock or turn on the system keychain, then try again.",
        SignInWords::NoHostTitle => "No desktop sign-in here",
        SignInWords::NoHostCause => "This instance does not serve the desktop app",
        SignInWords::NoHostNext => {
            "Enter the address of an instance that does, or ask your administrator to enable it."
        },
        SignInWords::NotEnabledTitle => "Not enabled for you",
        SignInWords::NotEnabledCause => {
            "This instance has not enabled the desktop app for your account"
        },
        SignInWords::NotEnabledNext => {
            "Ask your administrator to enable it for you, then try again."
        },
        SignInWords::UnexpectedTitle => "Sign-in stopped",
        SignInWords::UnexpectedCause => "The sign-in could not be kept on this device",
        SignInWords::UnexpectedNext => "Try again; if it stops again, ask your administrator.",
        SignInWords::CleartextTitle => "Unencrypted address refused",
        SignInWords::CleartextCause => {
            "{{address}} is a plain http address, which this app does not send a sign-in to"
        },
        SignInWords::CleartextNext => "Enter the https address of the instance.",
        SignInWords::CertificateTitle => "Certificate refused",
        SignInWords::CertificateCause => {
            "{{address}} presented a certificate this device does not trust"
        },
        SignInWords::CertificateNext => {
            "Check the address, or ask your administrator about the instance's certificate."
        },
        SignInWords::UpdateFailedTitle => "Update stopped",
        SignInWords::UpdateFailedNext => {
            "If it stops again, ask your administrator for the update."
        },
        SignInWords::Fact => "{{label}}: {{value}}",
        SignInWords::Sentence => "{{cause}}.",
        SignInWords::CauseAndNext => "{{cause}}. {{next}}",
        SignInWords::Update => "Get the update",
        SignInWords::UpdateTitle => "Update this app to sign in",
        SignInWords::Updating => "Updating this app",
        SignInWords::ThisApp => "This app",
        SignInWords::InstanceAccepts => "Instance accepts",
        SignInWords::CheckAgain => "Check again",
        SignInWords::AskAdmin => "Ask your administrator for the update.",
        SignInWords::UpdatingFetching => {
            "Fetching the update from your instance. The app restarts on its own."
        },
        SignInWords::UpdatingPercent => {
            "Downloading and checking the update ({{percent}}%). The app restarts on its own."
        },
        SignInWords::OrLater => "{{floor}} or later",
        SignInWords::PitchHead => "One AI system, everywhere you work.",
        SignInWords::PitchIntegrated => {
            "Integrated. One sign-in and one policy across desktop, phone, web and terminal."
        },
        SignInWords::PitchPersonal => "Personal. Your models, your skills, your agents.",
        SignInWords::PitchSecure => "Secure. Checked before it runs, recorded after.",
        SignInWords::BrandFoot => {
            "Enterprise Demo {{version}} · Demo build, licensed by systemprompt.io"
        },
        SignInWords::Cancel => "Cancel",
        SignInWords::DeniedTitle => "Sign-in declined",
        SignInWords::DeniedCause => "The sign-in was declined in the browser",
        SignInWords::DeniedNext => "Try again, and accept the sign-in on the page that opens.",
        SignInWords::AccountsTitle => "Accounts not loaded",
        SignInWords::AccountsCause => "This app could not load the accounts kept on this device",
        SignInWords::AccountsNext => "Try again.",
        SignInWords::Choose => "Choose an instance",
        SignInWords::ChooseBody => {
            "Choose the instance this workspace works with. You can add more later in Settings."
        },
        SignInWords::ChooseList => "Instance",
        SignInWords::Finish => "Finish",
        SignInWords::Finalizing => "Finishing setup",
        SignInWords::FinalizingBody => "Syncing your skills and agents ({{synced}}/{{total}})",
        SignInWords::SkillsOne => "{{count}} skill",
        SignInWords::SkillsOther => "{{count}} skills",
        SignInWords::AgentsOne => "{{count}} agent",
        SignInWords::AgentsOther => "{{count}} agents",
        SignInWords::ServersOne => "{{count}} MCP server",
        SignInWords::ServersOther => "{{count}} MCP servers",
        SignInWords::Counts => "{{skills}} · {{agents}} · {{servers}}",
    }
}
