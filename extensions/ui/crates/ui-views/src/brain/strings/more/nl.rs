//! The Brain's words for its wired reads and governing actions, in Dutch.

use super::MoreWords;

#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
#[must_use]
pub(super) const fn text(key: MoreWords) -> &'static str {
    match key {
        MoreWords::ReadRefused => {
            "Je account mag dit deel van het Brain niet zien; een beheerder bepaalt wie het leest."
        },
        MoreWords::OverviewIntro => "Hoeveel de agents van je team weten en of ze het gebruiken.",
        MoreWords::RecalledRecently => "Opgeroepen, 30 dagen",
        MoreWords::Disputed => "Betwist",
        MoreWords::ColFacts => "Actuele feiten",
        MoreWords::NeverRecalledTitle => "{{kind}}: nooit opgeroepen",
        MoreWords::NeverRecalledWhy => {
            "Deze feiten zijn actueel, maar nog geen agentsessie heeft er een gekregen. Oproepen houdt ze misschien tegen, of geen sessie vraagt naar hun onderwerpen."
        },
        MoreWords::NeverRecalledNext => {
            "Open de feiten en lees Waarom het wordt opgeroepen bij een ervan."
        },
        MoreWords::OpenItsFacts => "Feiten openen",
        MoreWords::InUse => "In gebruik",
        MoreWords::OverviewEmptyTitle => "Nog niets bekend",
        MoreWords::FactsIntro => "Zoek een feit, zie waar het vandaan komt en handel ernaar.",
        MoreWords::GraphIntro => {
            "De onderwerpen van je feiten en de verbanden die feiten ertussen leggen."
        },
        MoreWords::GraphEmptyTitle => "Nog geen verbanden",
        MoreWords::GraphEmpty => {
            "Verbanden komen van feiten waarvan de velden een ander onderwerp noemen, zoals een besluit dat zijn klant noemt. Zodra zulke feiten bestaan, verschijnen ze hier."
        },
        MoreWords::SubjectsOne => "{{count}} onderwerp",
        MoreWords::SubjectsOther => "{{count}} onderwerpen",
        MoreWords::LinksOne => "{{count}} verband",
        MoreWords::LinksOther => "{{count}} verbanden",
        MoreWords::GraphCount => "{{subjects}}, {{links}}",
        MoreWords::GraphCountCut => "{{subjects}}, {{links}}; de meest verbonden worden getoond",
        MoreWords::Unsorted => "Geen soort",
        MoreWords::GraphFind => "Een onderwerp zoeken",
        MoreWords::GraphFindHint => "Een onderwerp zoeken op naam of soort:id",
        MoreWords::Depth => "Hoe ver te kijken",
        MoreWords::DepthOne => "Buren",
        MoreWords::DepthTwo => "Twee stappen",
        MoreWords::Layout => "Indeling",
        MoreWords::Clustered => "Per soort",
        MoreWords::Radial => "Radiaal",
        MoreWords::Fit => "Passend maken",
        MoreWords::GraphFilters => "De graaf beperken",
        MoreWords::SubjectFacts => "Feiten over dit onderwerp",
        MoreWords::SubjectNone => "Geen feiten die je kunt zien gaan over dit onderwerp.",
        MoreWords::BackToGraph => "Terug naar de graaf",
        MoreWords::ActivityIntro => "Wat het Brain elke agentsessie gaf, en wat het achterhield.",
        MoreWords::CorrectedWord => "De agent heeft het gecorrigeerd",
        MoreWords::CitedWord => "De agent heeft het geciteerd",
        MoreWords::MoreRecalls => "Eerdere oproepen laden",
        MoreWords::NothingHeld => "Er is niets achtergehouden.",
        MoreWords::NothingGiven => "Er zijn geen feiten gegeven.",
        MoreWords::FactsHeld => "{{count}} feiten",
        MoreWords::Resolve => "Afhandelen",
        MoreWords::ResolveAsk => {
            "Beslis over deze betwisting. Toekennen trekt het feit in. Afwijzen bevestigt het feit opnieuw zodra er geen andere betwisting meer openstaat."
        },
        MoreWords::ResolveNote => "Notitie voor het verslag (optioneel)",
        MoreWords::Uphold => "Toekennen: feit intrekken",
        MoreWords::Dismiss => "Afwijzen: het feit blijft",
        MoreWords::Resolving => "Bezig…",
        MoreWords::Cancel => "Annuleren",
        MoreWords::ResolveRefused => "De betwisting is niet afgehandeld",
        MoreWords::DisputeSaid => "{{kind}}: {{reason}}",
        MoreWords::Replay => "De afgelopen 30 dagen opnieuw afspelen",
        MoreWords::ReplayTitle => "Wat de huidige regels in de afgelopen 30 dagen deden",
        MoreWords::ReplaySaid => {
            "Gebeurtenissen opnieuw gelezen met de huidige regels in de afgelopen 30 dagen: {{events}}. Ze zouden {{create}} feiten maken, {{revise}} herzien en {{dispute}} betwisten; {{unchanged}} blijven zoals ze zijn. Er is niets gewijzigd."
        },
        MoreWords::ReplayFailed => "Niet af te spelen: {{skipped}}.",
        MoreWords::Close => "Sluiten",
        MoreWords::FieldOptional => "{{label}} (optioneel)",
        MoreWords::HintDate => "Een datum, zoals 2026-12-31",
        MoreWords::HintNumber => "Een getal",
        MoreWords::HintEntity => "Een ander onderwerp waar dit feit naar verwijst, als soort:id",
        MoreWords::HintChoice => "Een van de waarden die deze soort declareert",
        MoreWords::Yes => "Ja",
        MoreWords::No => "Nee",
        MoreWords::FixedField => "{{label}} (identificeert het feit, kan niet veranderen)",
        MoreWords::FormSubjectOf => "Over welke {{subject}} het gaat",
        MoreWords::FormPickKind => "Kies eerst de soort feit; de velden volgen.",
        MoreWords::EditFields => "Velden bewerken",
        MoreWords::SaveFields => "Velden opslaan",
        MoreWords::Saving => "Opslaan…",
        MoreWords::Erase => "Wissen",
        MoreWords::Erasing => "Wissen…",
        MoreWords::EraseAsk => {
            "Dit feit definitief wissen? Het wordt verwijderd en kan nooit meer worden vastgelegd. Dit kan niet ongedaan worden gemaakt."
        },
        MoreWords::EraseYes => "Definitief wissen",
        MoreWords::EditRefused => "De velden zijn niet opgeslagen",
        MoreWords::CmdMoreRecalls => "Brain: eerdere oproepen laden",
        MoreWords::CmdTopic => "Brain: feiten op dit onderwerp filteren",
        MoreWords::CmdGraphKind => "Brain-graaf: alleen deze soort tonen",
        MoreWords::CmdGraphTopic => "Brain-graaf: alleen dit onderwerp tonen",
        MoreWords::CmdDepthOne => "Brain-graaf: alleen buren",
        MoreWords::CmdDepthTwo => "Brain-graaf: twee stappen",
        MoreWords::CmdClustered => "Brain-graaf: per soort indelen",
        MoreWords::CmdRadial => "Brain-graaf: radiaal indelen",
        MoreWords::CmdGraphFind => "Brain-graaf: een onderwerp zoeken",
        MoreWords::CmdGraphFit => "Brain-graaf: passend maken",
        MoreWords::CmdGraphPickClose => "Brain-graaf: de kiezer sluiten",
        MoreWords::CmdCloseSubject => "Brain-graaf: onderwerp sluiten",
        MoreWords::CmdAskResolve => "Brain: deze betwisting afhandelen",
        MoreWords::CmdUphold => "Brain: betwisting toekennen en feit intrekken",
        MoreWords::CmdDismiss => "Brain: betwisting afwijzen, het feit blijft",
        MoreWords::CmdCancelResolve => "Brain: stoppen met afhandelen",
        MoreWords::CmdReplay => {
            "Brain: de afgelopen 30 dagen opnieuw afspelen met de huidige regels"
        },
        MoreWords::CmdCloseReplay => "Brain: herhaling sluiten",
        MoreWords::CmdAskErase => "Brain: dit feit wissen",
        MoreWords::CmdErase => "Brain: dit feit definitief wissen",
        MoreWords::CmdEditFields => "Brain: velden van dit feit bewerken",
        MoreWords::CmdSaveFields => "Brain: velden opslaan",
        MoreWords::CmdCancelEdit => "Brain: stoppen met velden bewerken",
        MoreWords::CmdFormFlag => "Brain: dit veld van het nieuwe feit omzetten",
        MoreWords::CmdEditFlag => "Brain: dit veld van het feit omzetten",
        MoreWords::Today => "Vandaag",
        MoreWords::Yesterday => "Gisteren",
        MoreWords::AllStatuses => "Alle",
        MoreWords::FactsHeldOne => "{{count}} feit",
        MoreWords::SessionLine => "Sessie {{session}}",
        MoreWords::OpenKindFacts => "De feiten van een soort openen",
        MoreWords::KindRates => "Geciteerd {{cited}}, gecorrigeerd {{corrected}}",
        MoreWords::TabTaxonomy => "Taxonomie",
        MoreWords::CmdTabTaxonomy => "Brain: toon de taxonomie",
        MoreWords::TaxonomyIntro => {
            "Hoe het Brain is ingedeeld: de soorten feiten die het bewaart, de onderwerpen waaronder ze vallen en hoe soorten aan elkaar linken."
        },
        MoreWords::TaxonomyKinds => "Soorten",
        MoreWords::ColWhat => "Wat het bevat",
        MoreWords::NeverWord => "Nooit",
        MoreWords::TaxonomyTopics => "Onderwerpen",
        MoreWords::TopicsEmpty => "Er zijn geen onderwerpen gedeclareerd.",
        MoreWords::TaxonomyLinks => "Hoe soorten linken",
        MoreWords::LinksEmpty => "Nog geen feit linkt de ene soort aan de andere.",
        MoreWords::KindLink => "{{from}} → {{to}}",
        MoreWords::LinkVia => "Via {{field}}",
        MoreWords::TaxonomyGaps => {
            "Synoniemen, belangrijkheidsgewichten en doelgroepen van onderwerpen worden hier nog niet getoond."
        },
        MoreWords::KindPick => "Soort",
        MoreWords::TopicPick => "Onderwerp",
        MoreWords::AllKinds => "Alle soorten",
        MoreWords::AllTopics => "Alle onderwerpen",
        MoreWords::PickedKind => "Soort: {{name}}",
        MoreWords::PickedTopic => "Onderwerp: {{name}}",
        MoreWords::ActiveFilters => "Alleen getoond",
        MoreWords::Summary => "Samenvatting",
        MoreWords::SubjectWord => "Onderwerp van het feit",
        MoreWords::History => "Geschiedenis",
        MoreWords::EnteredBy => "Ingevoerd door {{name}}",
        MoreWords::EnteredByTeam => "Ingevoerd door een teamlid",
        MoreWords::ByTeammate => "Een teamlid",
        MoreWords::ByBrain => "Het Brain",
        MoreWords::MoreActions => "Meer acties",
        MoreWords::FieldDays => "{{count}} dagen",
        MoreWords::GoneFact => {
            "Een feit dat inmiddels is verwijderd of buiten wat u mag lezen valt"
        },
        MoreWords::GoneTitle => "Dit feit is niet beschikbaar",
        MoreWords::GoneCause => {
            "Het is mogelijk gewist of vervangen, of het hoort bij een project of groep die uw account niet leest. Beheerder zijn verruimt niet wat het Brain u toont."
        },
        MoreWords::RecallGroupOne => "{{count}} oproep in deze sessie",
        MoreWords::RecallGroupOther => "{{count}} oproepen in deze sessie",
        MoreWords::KindsByFacts => "Soorten op actuele feiten",
        MoreWords::NeverRecalledHead => "Nooit opgeroepen",
    }
}
