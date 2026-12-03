//! What the Brain section says in Dutch.

use super::BrainSay;

#[must_use]
pub(super) const fn text(key: BrainSay) -> &'static str {
    match key {
        BrainSay::Disabled => "Het brein is niet ingeschakeld op deze instantie.",
        BrainSay::SignIn => "Meld je opnieuw aan om het brein te lezen.",
        BrainSay::Forbidden => "Dit account mag dat niet doen op de instantie.",
        BrainSay::NotFound => "De instantie heeft het niet meer.",
        BrainSay::Erased => "Dit feit is gewist.",
        BrainSay::Conflict => {
            "Het feit veranderde voordat dit aankwam. Lees het opnieuw en probeer het nog eens."
        },
        BrainSay::Invalid => "De instantie weigerde wat werd verzonden.",
        BrainSay::Limit => "De instantie vroeg dit apparaat te wachten voor een nieuwe poging.",
        BrainSay::Unreachable => "De instantie is niet bereikbaar.",
        BrainSay::Unexpected => "Het antwoord van de instantie kon niet worden gelezen.",
        BrainSay::WithheldHere => "{{what}} is nog niet beschikbaar op dit apparaat.",
        BrainSay::CanFacts => "Feiten lezen",
        BrainSay::CanProposals => "Voorstellen lezen",
        BrainSay::CanChanges => "Feiten wijzigen",
        BrainSay::DidConfirm => "Feit bevestigd.",
        BrainSay::DidDispute => "Betwisting vastgelegd.",
        BrainSay::DidRetract => "Feit ingetrokken.",
        BrainSay::DidPin => "Feit vastgezet.",
        BrainSay::DidUnpin => "Feit losgemaakt.",
        BrainSay::DidEnter => {
            "Verzonden. Het feit verschijnt zodra de instantie het heeft opgenomen."
        },
        BrainSay::DidEdit => "Velden opgeslagen.",
        BrainSay::DidErase => "Feit gewist.",
        BrainSay::DidApprove => "Voorstel goedgekeurd.",
        BrainSay::DidReject => "Voorstel afgewezen.",
        BrainSay::NeedKind => "Noem het soort feit.",
        BrainSay::NeedSubject => "Schrijf het onderwerp als soort:naam, bijvoorbeeld client:acme.",
        BrainSay::NeedFields => "Voeg minstens één veld toe.",
        BrainSay::BadField => "Regel {{line}} is niet geschreven als naam: waarde.",
        BrainSay::NeedReason => "Zeg waarom je dit feit betwist.",
    }
}
