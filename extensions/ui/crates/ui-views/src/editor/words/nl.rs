//! The document editor's words in Dutch.

use super::ChromeWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: ChromeWords) -> &'static str {
    match key {
        ChromeWords::Editor => "Documenteditor",
        ChromeWords::Toolbar => "Opmaak",
        ChromeWords::Style => "Alineastijl",
        ChromeWords::Paragraph => "Tekst",
        ChromeWords::Heading1 => "Kop 1",
        ChromeWords::Heading2 => "Kop 2",
        ChromeWords::Heading3 => "Kop 3",
        ChromeWords::Bulleted => "Lijst met opsommingstekens",
        ChromeWords::Numbered => "Genummerde lijst",
        ChromeWords::Quote => "Citaat",
        ChromeWords::CodeBlock => "Codeblok",
        ChromeWords::Divider => "Scheidingslijn",
        ChromeWords::PageBreak => "Pagina-einde",
        ChromeWords::Table => "Tabel",
        ChromeWords::Undo => "Ongedaan maken",
        ChromeWords::Redo => "Opnieuw",
        ChromeWords::Bold => "Vet",
        ChromeWords::Italic => "Cursief",
        ChromeWords::Underline => "Onderstrepen",
        ChromeWords::Strike => "Doorhalen",
        ChromeWords::InlineCode => "Code in regel",
        ChromeWords::ClearFormat => "Opmaak wissen",
        ChromeWords::Link => "Link",
        ChromeWords::RemoveLink => "Link verwijderen",
        ChromeWords::LinkTitle => "Linkadres (https, mailto of het pad van een pagina)",
        ChromeWords::Indent => "Inspringen",
        ChromeWords::Outdent => "Uitspringen",
        ChromeWords::More => "Meer hulpmiddelen",
        ChromeWords::Comment => "Reageren",
        ChromeWords::Bubble => "Hulpmiddelen voor de selectie",
        ChromeWords::Slash => "Een blok invoegen",
        ChromeWords::SlashEmpty => "Geen blok past bij “{{query}}”",
        ChromeWords::Mention => "Iemand vermelden",
        ChromeWords::MentionEmpty => "Niemand past bij “{{query}}”",
        ChromeWords::TableTools => "Tabelhulpmiddelen",
        ChromeWords::AddRow => "Rij toevoegen",
        ChromeWords::RemoveRow => "Rij verwijderen",
        ChromeWords::AddColumn => "Kolom toevoegen",
        ChromeWords::RemoveColumn => "Kolom verwijderen",
        ChromeWords::HeaderRow => "Koptekstrij",
        ChromeWords::ShowSource => "Markdown",
        ChromeWords::ShowRich => "Opgemaakte tekst",
        ChromeWords::SourceNote => {
            "De Markdown van dit document, alleen lezen. Bewerk in opgemaakte tekst."
        },
        ChromeWords::Words => "{{count}} woorden",
        ChromeWords::Status => "Opslagstatus",
        ChromeWords::Saving => "Opslaan…",
        ChromeWords::Saved => "Opgeslagen",
        ChromeWords::Unsaved => "Niet-opgeslagen wijzigingen",
        ChromeWords::Offline => "Offline: {{count}} wijzigingen wachten om verstuurd te worden",
        ChromeWords::AccessChanged => {
            "Je toegang is gewijzigd; niet-verstuurde wijzigingen zijn niet bewaard"
        },
        ChromeWords::Retry => "Nu proberen",
        ChromeWords::ReadOnly => "Alleen lezen",
        ChromeWords::ReasonView => {
            "Je kunt dit document bekijken, niet bewerken. Vraag de eigenaar om bewerkrechten."
        },
        ChromeWords::ReasonComment => "Je kunt op dit document reageren, het niet bewerken.",
        ChromeWords::ReasonRevoked => {
            "Je bewerkrechten zijn ingetrokken terwijl het document open was."
        },
        ChromeWords::ReasonFormat => "Dit deel van het document kan hier niet bewerkt worden.",
        ChromeWords::CmdMenuUp => "Omhoog in het open menu",
        ChromeWords::CmdMenuDown => "Omlaag in het open menu",
        ChromeWords::CmdMenuPick => "De gemarkeerde keuze nemen",
        ChromeWords::CmdMenuClose => "Het open menu sluiten",
        ChromeWords::CmdStyles => "De alineastijlen tonen",
        ChromeWords::CmdMore => "Meer hulpmiddelen tonen",
        ChromeWords::CmdPerson => "Deze persoon vermelden",
        ChromeWords::CmdSaveLink => "De link toepassen",
        ChromeWords::CmdSource => "Wisselen tussen opgemaakte tekst en Markdown",
        ChromeWords::CmdRetry => "De wachtende wijzigingen nu versturen",
    }
}
