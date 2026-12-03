//! The access panel's words in Dutch.

use super::AccessWords as W;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: W) -> &'static str {
    match key {
        W::Title => "Toegang",
        W::LedeDocument => {
            "De Brain bepaalt wie dit document kan openen en wijzigen. Jij: {{role}}."
        },
        W::LedeSpace => "De Brain bepaalt wie deze ruimte kan openen en wijzigen. Jij: {{role}}.",
        W::Mirror => {
            "Alleen-lezen voor iedereen hier, omdat het document vanuit Git wordt gespiegeld. Schrijftoegang wordt in de repository beheerd."
        },
        W::LevelNone => "Geen toegang",
        W::LevelRead => "Kan lezen",
        W::LevelWrite => "Kan bewerken",
        W::LevelManage => "Kan beheren",
        W::Inherited => "Geërfd",
        W::Explicit => "Expliciet",
        W::FromSpace => "Van {{space}}",
        W::FromDoc => "Ingesteld op dit document",
        W::FromThisSpace => "Ingesteld op deze ruimte",
        W::KindUser => "Persoon",
        W::KindRole => "Rol",
        W::KindGroup => "Groep",
        W::LevelOf => "Toegang voor {{group}}",
        W::Revoke => "Toegang intrekken",
        W::Explain => "Waarom?",
        W::ExplainOf => "Waarom {{name}} deze toegang heeft",
        W::AddPerson => "Delen met een persoon",
        W::AddRole => "Delen met een rol",
        W::AddGroup => "Delen met een groep",
        W::AddKind => "Met wie delen: {{kind}}",
        W::AddField => "Noem wie toegang krijgt",
        W::Add => "Delen",
        W::Pending => "Opslaan",
        W::Failed => "De wijziging is niet opgeslagen: {{cause}}",
        W::Dismiss => "Negeren",
        W::Empty => "Nog niemand heeft hier toegang, behalve de eigenaar en de beheerders.",
        W::Grants => "Wie toegang heeft",
        W::Loading => "Laden wie toegang heeft",
        W::Offline => "Offline: zo had men toegang bij de laatste keer laden",
        W::RefusedTitle => "Je kunt niet zien wie toegang heeft",
        W::RefusedCause => "Alleen wie dit document kan beheren, ziet de toegangslijst.",
        W::RefusedNext => "Vraag het iemand die het beheert.",
        W::FailedTitle => "Toegang is niet geladen",
        W::FailedNext => "Probeer het zo opnieuw.",
        W::Retry => "Opnieuw proberen",
        W::ReadOnly => {
            "Je ziet wie toegang heeft. Alleen wie dit document kan beheren, wijzigt dat."
        },
        W::Inherit => "Toegang erven van {{from}}",
        W::InheritHint => "Wie toegang heeft tot {{from}}, heeft die hier ook.",
        W::InheritOffTitle => "Stoppen met toegang erven?",
        W::InheritOffText => {
            "{{name}} neemt geen toegang meer over van {{from}}. Kopieer wat het erft om dezelfde mensen te houden, of begin met alleen de eigen rechten."
        },
        W::InheritCopy => "Geërfde toegang kopiëren",
        W::InheritEmpty => "Leeg beginnen",
        W::Cancel => "Annuleren",
        W::ExplainNone => "{{name}} heeft hier geen toegang.",
        W::ExplainLevel => "{{name}}: {{level}}",
        W::ExplainStep => "{{via}}: {{level}}",
        W::ViaOwn => "Toegekend op dit document",
        W::ViaInherited => "Geërfd van {{from}}",
        W::ViaRole => "Via de rol {{name}}",
        W::ViaGroup => "Via de groep {{name}}",
        W::ViaOwner => "Is eigenaar van de ruimte",
        W::ViaAdmin => "Is beheerder",
        W::ViaCut => "Geen toegang op {{from}} stopt wat geërfd is",
        W::Close => "Sluiten",
        W::CmdRetry => "Toegang opnieuw laden",
        W::CmdLevels => "Toegang van het gekozen item wijzigen",
        W::CmdSetLevel => "Gekozen item op lezen zetten",
        W::CmdRevoke => "Toegang van het gekozen item intrekken",
        W::CmdKinds => "Kiezen met wie te delen",
        W::CmdAdd => "Delen met wie genoemd is",
        W::CmdInheritOn => "Toegang weer erven",
        W::CmdInheritOff => "Stoppen met toegang erven",
        W::CmdCancelInherit => "Toegang blijven erven",
        W::CmdExplain => "Toegang van de gekozen persoon uitleggen",
        W::CmdCloseExplain => "Uitleg over toegang sluiten",
        W::CmdDismiss => "Mislukte wijziging sluiten",
    }
}
