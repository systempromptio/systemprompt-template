//! The update views' words in Dutch.

use super::UpdateFlowWords;

#[must_use]
pub(super) const fn text(key: UpdateFlowWords) -> &'static str {
    match key {
        UpdateFlowWords::PillNew => "Nieuwe versie {{version}}",
        UpdateFlowWords::PillDownloading => "{{version}} downloaden: {{percent}}%",
        UpdateFlowWords::PillDownloadingSoon => "{{version}} downloaden",
        UpdateFlowWords::PillReady => "Installeren en herstarten",
        UpdateFlowWords::PillRequired => "Herstart voor de update over {{time}}",
        UpdateFlowWords::PillFailed => "Update mislukt: opnieuw proberen",
        UpdateFlowWords::PillInstalling => "Installeren…",
        UpdateFlowWords::FlowTitle => "Versie {{version}} staat klaar",
        UpdateFlowWords::FlowRequiredTitle => "Versie {{version}} is verplicht",
        UpdateFlowWords::FlowFrom => "Je hebt versie {{current}}.",
        UpdateFlowWords::WhatsNew => "Wat is er nieuw",
        UpdateFlowWords::NotesLoading => "Nieuwe functies laden",
        UpdateFlowWords::NotesEmpty => "Deze versie noemt geen wijzigingen.",
        UpdateFlowWords::NotesOffline => {
            "Je bent offline: wat er nieuw is verschijnt zodra je weer online bent."
        },
        UpdateFlowWords::NotesRefused => "Je organisatie toont hier geen releasenotes.",
        UpdateFlowWords::NotesFailed => "Wat er nieuw is laadde niet: {{reason}}",
        UpdateFlowWords::Downloading => "Downloaden: {{percent}}%",
        UpdateFlowWords::DownloadingSoon => "Downloaden",
        UpdateFlowWords::Installing => "De update wordt geïnstalleerd. De app herstart vanzelf.",
        UpdateFlowWords::Countdown => {
            "Deze versie is verplicht: de app herstart over {{time}} om haar te installeren. Sla je werk op."
        },
        UpdateFlowWords::Failed => "De update is niet geïnstalleerd: {{reason}}",
        UpdateFlowWords::WillTonight => "De update wordt vannacht geïnstalleerd, als je weg bent.",
        UpdateFlowWords::WillOnQuit => "De update wordt geïnstalleerd zodra je de app afsluit.",
        UpdateFlowWords::Later => "Later",
        UpdateFlowWords::Tonight => "Vannacht",
        UpdateFlowWords::OnQuit => "Bij afsluiten",
        UpdateFlowWords::RestartNow => "Nu herstarten",
        UpdateFlowWords::Retry => "Opnieuw proberen",
        UpdateFlowWords::Close => "Sluiten",
        UpdateFlowWords::KeepRunning => "Blijven draaien na sluiten",
        UpdateFlowWords::KeepRunningOn => {
            "Taken op dit apparaat blijven draaien terwijl het venster dicht is."
        },
        UpdateFlowWords::KeepRunningOff => {
            "Taken op dit apparaat draaien alleen als de app open is."
        },
        UpdateFlowWords::CloseTitle => "{{app}} blijft draaien",
        UpdateFlowWords::CloseText => {
            "Het venster sluiten laat {{app}} draaien, zodat taken op dit apparaat doorgaan. Synchronisatie, Drive en bediening op afstand stoppen wanneer je afsluit. Wijzig dit in Instellingen, Updates."
        },
        UpdateFlowWords::CloseKeep => "Blijven draaien",
        UpdateFlowWords::CloseQuit => "Toch afsluiten",
        UpdateFlowWords::AboutVersion => "Versie",
        UpdateFlowWords::AboutChannel => "Kanaal",
        UpdateFlowWords::AboutCohort => "Uitrolgroep",
        UpdateFlowWords::AboutFacts => "Over deze versie",
        UpdateFlowWords::AboutCheck => "Controleren op updates",
        UpdateFlowWords::AboutChecking => "Controleren…",
        UpdateFlowWords::AboutInstall => "Herstarten om bij te werken",
        UpdateFlowWords::AboutDownload => "De update downloaden",
        UpdateFlowWords::AboutCurrent => "{{app}} is bijgewerkt.",
        UpdateFlowWords::AboutFailed => {
            "{{app}} kon niet op updates controleren. Probeer het zo opnieuw."
        },
        UpdateFlowWords::AboutDownloadingVersion => "Versie {{version}} downloaden…",
        UpdateFlowWords::AboutAvailable => "Versie {{version}} is beschikbaar.",
        UpdateFlowWords::AboutSupport => "Ondersteuning",
        UpdateFlowWords::CmdOpen => "De update tonen",
        UpdateFlowWords::CmdLater => "De update later installeren",
        UpdateFlowWords::CmdTonight => "De update vannacht installeren",
        UpdateFlowWords::CmdOnQuit => "De update bij afsluiten installeren",
        UpdateFlowWords::CmdRestart => "Herstarten om de update te installeren",
        UpdateFlowWords::CmdRetry => "De update opnieuw proberen",
        UpdateFlowWords::CmdDownload => "De update van de releasepagina downloaden",
        UpdateFlowWords::CmdToggleKeep => "Blijven draaien na sluiten, aan of uit",
        UpdateFlowWords::CmdKeep => "Blijven draaien met het venster dicht",
        UpdateFlowWords::CmdQuit => "Afsluiten wanneer het venster sluit",
        UpdateFlowWords::CmdSupport => "Ondersteuning openen",
    }
}
