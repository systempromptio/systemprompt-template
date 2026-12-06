//! The inbox's words in Dutch.

use super::NoticeWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: NoticeWords) -> &'static str {
    match key {
        NoticeWords::Inbox => "Inbox",
        NoticeWords::Summary => "Wat er gebeurde terwijl je weg was, nieuwste eerst.",
        NoticeWords::List => "Meldingen",
        NoticeWords::MarkAll => "Alles als gelezen markeren",
        NoticeWords::More => "Oudere tonen",
        NoticeWords::Empty => "Niets nieuws.",
        NoticeWords::Unavailable => "Inbox niet beschikbaar",
        NoticeWords::Retry => "Opnieuw proberen",
        NoticeWords::Toasts => "Meldingen terwijl je werkt",
        NoticeWords::Open => "Openen",
        NoticeWords::UnreadRow => "Ongelezen: {{title}}",
        NoticeWords::AllRead => "Alles gelezen",
        NoticeWords::UnreadOne | NoticeWords::UnreadOther => "{{count}} ongelezen",
        NoticeWords::UnreadCappedOne | NoticeWords::UnreadCappedOther => "{{count}}+ ongelezen",
        NoticeWords::Today => "Vandaag",
        NoticeWords::Yesterday => "Gisteren",
        NoticeWords::PreviousWeek => "Afgelopen 7 dagen",
        NoticeWords::PreviousMonth => "Afgelopen 30 dagen",
        NoticeWords::Older => "Ouder",
        NoticeWords::Marking => "Opslaan",
        NoticeWords::MarkRefused => "Niet opgeslagen",
        NoticeWords::ActionFailed => "Die wijziging is niet opgeslagen. {{cause}}",
        NoticeWords::PushAsk => {
            "Sta meldingen toe om te horen over goedkeuringen en voltooide runs."
        },
        NoticeWords::PushAllow => "Toestaan",
        NoticeWords::PushDenied => "Meldingen staan uit voor deze app.",
        NoticeWords::PushSettings => "Instellingen openen",
        NoticeWords::PushUnavailable => "Deze versie kan geen meldingen ontvangen.",
        NoticeWords::PushReady => "Deze telefoon is niet geregistreerd voor meldingen.",
        NoticeWords::PushRegister => "Registreren",
        NoticeWords::PushRegistering => "Deze telefoon wordt geregistreerd voor meldingen",
        NoticeWords::PushRevoke => "Stoppen",
        NoticeWords::PushRevoked => "Meldingen zijn gestopt op deze telefoon.",
        NoticeWords::PushFailed => {
            "Deze telefoon kon niet worden geregistreerd voor meldingen. {{cause}}"
        },
        NoticeWords::PushRefused => "Het meldingstoken van deze telefoon is geweigerd.",
        NoticeWords::PushRegistered => "Geregistreerd voor meldingen via {{provider}} {{when}}.",
        NoticeWords::Opening => "De melding wordt geopend",
        NoticeWords::OpenUnknown => "Deze melding staat niet meer op de instantie.",
        NoticeWords::OpenFailed => "De melding kon niet worden geopend.",
        NoticeWords::OpenUnavailable => {
            "Deze melding leidt naar {{destination}}, dat dit apparaat niet aanbiedt."
        },
        NoticeWords::BackToInbox => "Terug naar de inbox",
        NoticeWords::NotStated => {
            "De instantie heeft nog niet laten weten of ze dit hier aanbiedt."
        },
        NoticeWords::Closed => "{{destination}} niet beschikbaar",
        NoticeWords::CmdOpen => "De geselecteerde melding openen",
        NoticeWords::CmdRead => "De geselecteerde melding als gelezen markeren",
        NoticeWords::CmdAll => "Alle meldingen als gelezen markeren",
        NoticeWords::CmdRefresh => "De inbox vernieuwen",
        NoticeWords::CmdMore => "Oudere meldingen tonen",
        NoticeWords::CmdAsk => "Toegang tot de inbox aanvragen",
        NoticeWords::CmdAllowPush => "Meldingen toestaan op dit apparaat",
        NoticeWords::CmdOsPush => "De meldingsinstellingen van het systeem openen",
        NoticeWords::CmdRegisterPush => "Pushmeldingen inschakelen",
        NoticeWords::CmdRevokePush => "Pushmeldingen uitschakelen",
        NoticeWords::CmdRetryMark => "De melding opnieuw als gelezen markeren",
        NoticeWords::CmdRetryOpening => "De melding opnieuw openen",
        NoticeWords::CmdOpenReference => "Het genoemde gesprek openen",
        NoticeWords::PushAskTitle => "Krijg meldingen op deze telefoon",
        NoticeWords::PushDeniedTitle => "Meldingen staan uit",
        NoticeWords::PushFailedTitle => "Meldingen konden niet worden ingeschakeld",
        NoticeWords::EmptyTitle => "Je bent helemaal bij.",
        NoticeWords::EmptyNext => {
            "Vermeldingen, resultaten en verzoeken voor jou verschijnen hier."
        },
        NoticeWords::Loading => "Meldingen laden",
        NoticeWords::StaleSince => "Getoond van {{when}}. {{cause}}",
        NoticeWords::Refresh => "Vernieuwen",
        NoticeWords::NotHere => "Hier niet beschikbaar",
        NoticeWords::UnreadMark => "Ongelezen",
        NoticeWords::RowSaid => "{{title}}, {{body}}, {{when}}",
        NoticeWords::Detail => "Melding",
        NoticeWords::Received => "{{day}}, {{when}}",
        NoticeWords::FilterLabel => "Tonen",
        NoticeWords::FilterAll => "Alle",
        NoticeWords::FilterUnread => "Ongelezen",
        NoticeWords::Sources => "Bronnen",
        NoticeWords::SourceDrive => "Drive",
        NoticeWords::SourceMessages => "Berichten",
        NoticeWords::SourceScheduled => "Gepland",
        NoticeWords::SourceCrm => "CRM",
        NoticeWords::SourceBrain => "Brain",
        NoticeWords::SourceSystem => "Systeem",
        NoticeWords::GroupShared => "{{actor}} heeft {{count}} bestanden gedeeld",
        NoticeWords::GroupMentioned => "{{actor}} heeft je {{count}} keer genoemd",
        NoticeWords::GroupPublished => "{{actor}} heeft {{count}} updates gepubliceerd",
        NoticeWords::GroupIssueReported => "{{actor}} heeft {{count}} problemen gemeld",
        NoticeWords::GroupIssueChanged => "{{actor}} heeft {{count}} problemen bijgewerkt",
        NoticeWords::GroupOther => "{{count}} meldingen van {{actor}}",
        NoticeWords::GroupUnread => "{{count}} ongelezen",
        NoticeWords::MarkGroup => "Markeren als gelezen",
        NoticeWords::Expand => "Items tonen",
        NoticeWords::Collapse => "Items verbergen",
        NoticeWords::HideRead => "Gelezen verbergen",
        NoticeWords::Counts => "{{unread}} ongelezen · {{total}} totaal",
        NoticeWords::NoMatchTitle => "Niets komt overeen met dit filter.",
        NoticeWords::NoMatchNext => "Kies Alle of een andere bron om meer te zien.",
        NoticeWords::AllHiddenTitle => "Alles is gelezen.",
        NoticeWords::AllHiddenNext => {
            "Gelezen meldingen zijn verborgen. Zet Gelezen verbergen uit om ze te zien."
        },
        NoticeWords::ByAgent => "{{actor}} (agent)",
        NoticeWords::SummaryMany => "{{count}} nieuwe meldingen",
    }
}
