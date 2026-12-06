//! The settings sections' names and the appearance page's words in Dutch.

use super::LookWords;

#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one arm per key of the catalogue, read top to bottom"
)]
pub(super) const fn text(key: LookWords) -> &'static str {
    match key {
        LookWords::TabAccount => "Account",
        LookWords::TabModels => "Modellen",
        LookWords::TabAgents => "Agents",
        LookWords::TabServers => "Servers",
        LookWords::TabPermissions => "Machtigingen",
        LookWords::TabShortcuts => "Sneltoetsen",
        LookWords::AboutAccount => {
            "Wie er is aangemeld, bij welke instantie, en onder welk beleid dit venster werkt."
        },
        LookWords::AboutModels => {
            "De modellen die deze instantie je aanbiedt; het standaardmodel start elke nieuwe sessie."
        },
        LookWords::AboutAgents => {
            "De agent waarmee elke sessie begint, de subagenten die hij kan aanroepen en je vaardigheden."
        },
        LookWords::AboutServers => {
            "De MCP-servers die dit project start en de tools die ze toevoegen."
        },
        LookWords::AboutPermissions => {
            "Wat een tool zonder te vragen mag doen: elke regel staat toe, vraagt of weigert."
        },
        LookWords::AboutAppearance => {
            "Het kleurenschema en thema, de indeling van het gesprek, tekst en beweging."
        },
        LookWords::AboutNotifications => {
            "Wat dit apparaat bereikt als de app niet op de voorgrond staat."
        },
        LookWords::AboutShortcuts => "Alle sneltoetsen, te vinden op actie of op toets.",
        LookWords::AboutUpdates => {
            "De draaiende versie, het kanaal en hoe nieuwe versies binnenkomen."
        },
        LookWords::AboutAbout => "De versie, de build en de core waarop deze app draait.",
        LookWords::Scheme => "Kleurenschema",
        LookWords::Brand => "Merk",
        LookWords::ColourTheme => "Kleurthema",
        LookWords::GroupTheme => "Thema",
        LookWords::GroupLayout => "Indeling",
        LookWords::GroupConversation => "Gesprek",
        LookWords::GroupText => "Tekst",
        LookWords::GroupMotion => "Beweging",
        LookWords::GroupLanguage => "Taal",
        LookWords::AppLanguage => "Taal van de app",
        LookWords::Timeline => "Breedte van het gesprek",
        LookWords::FollowUp => "Berichten tijdens een run",
        LookWords::CollapseLong => "Lange berichten inklappen",
        LookWords::CollapseLongAbout => {
            "Toon het begin van een lang bericht, met een manier om het uit te klappen"
        },
        LookWords::WrapCode => "Codeblokken laten teruglopen",
        LookWords::WrapCodeAbout => {
            "Laat lange coderegels teruglopen in plaats van opzij te scrollen"
        },
        LookWords::ShowAgent => "Agent tonen",
        LookWords::ShowAgentAbout => "Toon de naam van de agent bij elk antwoord",
        LookWords::UiFont => "Lettertype van de interface",
        LookWords::UiFontHint => "Naam van een lettertypefamilie; laat leeg voor die van het thema",
        LookWords::CodeFont => "Lettertype voor code",
        LookWords::CodeFontHint => {
            "Naam van een monospace-familie; laat leeg voor die van het thema"
        },
        LookWords::ThemeFont => "Lettertype van het thema",
        LookWords::FontSize => "Lettergrootte",
        LookWords::ChatSize => "Tekstgrootte van het gesprek",
        LookWords::ChatNormal => "Normaal",
        LookWords::ChatNormalAbout => "Het gesprek even groot als de rest van het venster",
        LookWords::ChatLargeAbout => {
            "Het gesprek een stap groter; de rest van het venster blijft zoals het is"
        },
        LookWords::ChatVeryLarge => "Zeer groot",
        LookWords::ChatVeryLargeAbout => {
            "Het gesprek twee stappen groter; de rest van het venster blijft zoals het is"
        },
        LookWords::Zoom => "Zoom",
        LookWords::ReduceMotion => "Beweging beperken",
        LookWords::Focused => "Smal",
        LookWords::FocusedAbout => "Een smalle kolom, het prettigst voor lopende tekst",
        LookWords::Comfortable => "Comfortabel",
        LookWords::ComfortableAbout => "Ruimte voor tekst en code naast elkaar",
        LookWords::Wide => "Breed",
        LookWords::WideAbout => "De breedste kolom, voor diffs en tabellen",
        LookWords::Queue => "Wachtrij",
        LookWords::QueueAbout => {
            "Een bericht dat tijdens een run wordt verstuurd, wacht tot de run klaar is"
        },
        LookWords::Steer => "Bijsturen",
        LookWords::SteerAbout => {
            "Een bericht dat tijdens een run wordt verstuurd, gaat mee in de lopende beurt"
        },
        LookWords::System => "Systeem",
        LookWords::SystemAbout => "Volg de instelling van het systeem",
        LookWords::MotionOn => "Aan",
        LookWords::MotionOnAbout => "Houd animaties tot een minimum beperkt",
        LookWords::MotionOff => "Uit",
        LookWords::MotionOffAbout => "Toon alle animaties",
        LookWords::SizeSmall => "Klein",
        LookWords::SizeDefault => "Standaard",
        LookWords::ChatLarge | LookWords::SizeLarge => "Groot",
        LookWords::SizeLarger => "Groter",
        LookWords::SizeLargest => "Grootst",
        LookWords::ZoomPercent => "{{percent}}%",
        LookWords::Light => "Licht",
        LookWords::Dark => "Donker",
        LookWords::GroupSidebar => "Zijbalk",
        LookWords::SidebarAbout => {
            "Vastgezette bestemmingen staan in deze volgorde in de zijbalk; de rest staat onder Meer."
        },
        LookWords::SidebarMoveUp => "Omhoog",
        LookWords::SidebarMoveDown => "Omlaag",
        LookWords::SidebarSettingsLocked => "Altijd als laatste",
        LookWords::SidebarSettings => "Instellingen",
    }
}
