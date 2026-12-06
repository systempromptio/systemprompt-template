//! Every word a live page's frame and prompts show, in the four languages.

use systemprompt_ui_components::locale::{Catalogue, Locale};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum LiveWords {
        Page,
        Frame,
        Publisher,
        Calls,
        NoCalls,
        Reads,
        Writes,
        ConsentTitle,
        ConsentText,
        ConsentLater,
        ConfirmTitle,
        ConfirmText,
        ConfirmConnector,
        AllowOnce,
        AllowAlways,
        Deny,
        Pending,
        RefusedTitle,
        RefusedNext,
        UnavailableTitle,
        Unavailable,
        Retry,
        CmdAllowOnce,
        CmdAllowAlways,
        CmdDeny,
        CmdRetry,
        CmdForget,
        Refresh,
        CmdRefresh,
    }
}

impl Catalogue for LiveWords {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per key and language, read top to bottom"
    )]
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En, Self::Page) => "Live page",
            (Locale::En, Self::Frame) => "{{name}}, live page",
            (Locale::En, Self::Publisher) => "Published by {{name}}",
            (Locale::En, Self::Calls) => "What it may call",
            (Locale::En, Self::NoCalls) => "This page uses no connectors.",
            (Locale::En, Self::Reads) => "{{tool}} on {{server}}, reads",
            (Locale::En, Self::Writes) => "{{tool}} on {{server}}, may change data",
            (Locale::En, Self::ConsentTitle) => "Allow this page to use your connectors?",
            (Locale::En, Self::ConsentText) => {
                "It reads and acts as you, with your own access, through:"
            },
            (Locale::En, Self::ConsentLater) => {
                "You can change this later in the page's permissions."
            },
            (Locale::En, Self::ConfirmTitle) => "Allow this action?",
            (Locale::En, Self::ConfirmText) => {
                "The page wants to run {{tool}} on {{server}} as you. It may change data there."
            },
            (Locale::En, Self::ConfirmConnector) => {
                "Allowing it also allows the page to use {{server}}."
            },
            (Locale::En, Self::AllowOnce) => "Allow once",
            (Locale::En, Self::AllowAlways) => "Always allow",
            (Locale::En, Self::Deny) => "Don't allow",
            (Locale::En, Self::Pending) => "Loading the live page",
            (Locale::En, Self::RefusedTitle) => "This live page is blocked",
            (Locale::En, Self::RefusedNext) => {
                "Ask an administrator to allow it, or open the stored page."
            },
            (Locale::En, Self::UnavailableTitle) => "Live pages are unavailable",
            (Locale::En, Self::Unavailable) => {
                "This instance serves no live pages yet; the stored page shows instead."
            },
            (Locale::En, Self::Refresh) => "Refresh data",
            (Locale::En, Self::CmdRefresh) => "Refresh the live page's data",
            (Locale::En, Self::Retry) => "Try again",
            (Locale::En, Self::CmdAllowOnce) => "Allow the live page this once",
            (Locale::En, Self::CmdAllowAlways) => "Always allow the live page",
            (Locale::En, Self::CmdDeny) => "Refuse the live page",
            (Locale::En, Self::CmdRetry) => "Load the live page again",
            (Locale::En, Self::CmdForget) => {
                "Forget the decision on the live page's first connector"
            },
            (Locale::Es, Self::Page) => "Página en vivo",
            (Locale::Es, Self::Frame) => "{{name}}, página en vivo",
            (Locale::Es, Self::Publisher) => "Publicada por {{name}}",
            (Locale::Es, Self::Calls) => "Lo que puede llamar",
            (Locale::Es, Self::NoCalls) => "Esta página no usa conectores.",
            (Locale::Es, Self::Reads) => "{{tool}} en {{server}}, lee",
            (Locale::Es, Self::Writes) => "{{tool}} en {{server}}, puede cambiar datos",
            (Locale::Es, Self::ConsentTitle) => "¿Permitir que esta página use tus conectores?",
            (Locale::Es, Self::ConsentText) => {
                "Lee y actúa en tu nombre, con tu propio acceso, a través de:"
            },
            (Locale::Es, Self::ConsentLater) => {
                "Puedes cambiarlo después en los permisos de la página."
            },
            (Locale::Es, Self::ConfirmTitle) => "¿Permitir esta acción?",
            (Locale::Es, Self::ConfirmText) => {
                "La página quiere ejecutar {{tool}} en {{server}} en tu nombre. Puede cambiar datos allí."
            },
            (Locale::Es, Self::ConfirmConnector) => {
                "Permitirlo también deja que la página use {{server}}."
            },
            (Locale::Es, Self::AllowOnce) => "Permitir una vez",
            (Locale::Es, Self::AllowAlways) => "Permitir siempre",
            (Locale::Es, Self::Deny) => "No permitir",
            (Locale::Es, Self::Pending) => "Cargando la página en vivo",
            (Locale::Es, Self::RefusedTitle) => "Esta página en vivo está bloqueada",
            (Locale::Es, Self::RefusedNext) => {
                "Pide a un administrador que la permita, o abre la página guardada."
            },
            (Locale::Es, Self::UnavailableTitle) => "Las páginas en vivo no están disponibles",
            (Locale::Es, Self::Unavailable) => {
                "Esta instancia aún no sirve páginas en vivo; se muestra la página guardada."
            },
            (Locale::Es, Self::Refresh) => "Actualizar datos",
            (Locale::Es, Self::CmdRefresh) => "Actualizar los datos de la página en vivo",
            (Locale::Es, Self::Retry) => "Reintentar",
            (Locale::Es, Self::CmdAllowOnce) => "Permitir la página en vivo esta vez",
            (Locale::Es, Self::CmdAllowAlways) => "Permitir siempre la página en vivo",
            (Locale::Es, Self::CmdDeny) => "Rechazar la página en vivo",
            (Locale::Es, Self::CmdRetry) => "Cargar de nuevo la página en vivo",
            (Locale::Es, Self::CmdForget) => {
                "Olvidar la decisión sobre el primer conector de la página en vivo"
            },
            (Locale::Fr, Self::Page) => "Page dynamique",
            (Locale::Fr, Self::Frame) => "{{name}}, page dynamique",
            (Locale::Fr, Self::Publisher) => "Publiée par {{name}}",
            (Locale::Fr, Self::Calls) => "Ce qu'elle peut appeler",
            (Locale::Fr, Self::NoCalls) => "Cette page n'utilise aucun connecteur.",
            (Locale::Fr, Self::Reads) => "{{tool}} sur {{server}}, lecture",
            (Locale::Fr, Self::Writes) => "{{tool}} sur {{server}}, peut modifier des données",
            (Locale::Fr, Self::ConsentTitle) => "Autoriser cette page à utiliser vos connecteurs ?",
            (Locale::Fr, Self::ConsentText) => {
                "Elle lit et agit en votre nom, avec votre propre accès, via :"
            },
            (Locale::Fr, Self::ConsentLater) => {
                "Vous pourrez changer cela dans les autorisations de la page."
            },
            (Locale::Fr, Self::ConfirmTitle) => "Autoriser cette action ?",
            (Locale::Fr, Self::ConfirmText) => {
                "La page veut exécuter {{tool}} sur {{server}} en votre nom. Elle peut y modifier des données."
            },
            (Locale::Fr, Self::ConfirmConnector) => {
                "L'autoriser permet aussi à la page d'utiliser {{server}}."
            },
            (Locale::Fr, Self::AllowOnce) => "Autoriser une fois",
            (Locale::Fr, Self::AllowAlways) => "Toujours autoriser",
            (Locale::Fr, Self::Deny) => "Ne pas autoriser",
            (Locale::Fr, Self::Pending) => "Chargement de la page dynamique",
            (Locale::Fr, Self::RefusedTitle) => "Cette page dynamique est bloquée",
            (Locale::Fr, Self::RefusedNext) => {
                "Demandez à un administrateur de l'autoriser, ou ouvrez la page enregistrée."
            },
            (Locale::Fr, Self::UnavailableTitle) => "Les pages dynamiques sont indisponibles",
            (Locale::Fr, Self::Unavailable) => {
                "Cette instance ne sert pas encore de pages dynamiques ; la page enregistrée s'affiche."
            },
            (Locale::Fr, Self::Refresh) => "Actualiser les données",
            (Locale::Fr, Self::CmdRefresh) => "Actualiser les données de la page dynamique",
            (Locale::Fr, Self::Retry) => "Réessayer",
            (Locale::Fr, Self::CmdAllowOnce) => "Autoriser la page dynamique cette fois",
            (Locale::Fr, Self::CmdAllowAlways) => "Toujours autoriser la page dynamique",
            (Locale::Fr, Self::CmdDeny) => "Refuser la page dynamique",
            (Locale::Fr, Self::CmdRetry) => "Recharger la page dynamique",
            (Locale::Fr, Self::CmdForget) => {
                "Oublier la décision sur le premier connecteur de la page dynamique"
            },
            (Locale::Nl, Self::Page) => "Live pagina",
            (Locale::Nl, Self::Frame) => "{{name}}, live pagina",
            (Locale::Nl, Self::Publisher) => "Gepubliceerd door {{name}}",
            (Locale::Nl, Self::Calls) => "Wat ze mag aanroepen",
            (Locale::Nl, Self::NoCalls) => "Deze pagina gebruikt geen connectoren.",
            (Locale::Nl, Self::Reads) => "{{tool}} op {{server}}, leest",
            (Locale::Nl, Self::Writes) => "{{tool}} op {{server}}, kan gegevens wijzigen",
            (Locale::Nl, Self::ConsentTitle) => "Mag deze pagina je connectoren gebruiken?",
            (Locale::Nl, Self::ConsentText) => {
                "Ze leest en handelt als jou, met je eigen toegang, via:"
            },
            (Locale::Nl, Self::ConsentLater) => {
                "Je kunt dit later wijzigen in de rechten van de pagina."
            },
            (Locale::Nl, Self::ConfirmTitle) => "Deze actie toestaan?",
            (Locale::Nl, Self::ConfirmText) => {
                "De pagina wil {{tool}} op {{server}} als jou uitvoeren. Ze kan daar gegevens wijzigen."
            },
            (Locale::Nl, Self::ConfirmConnector) => {
                "Toestaan geeft de pagina ook toegang tot {{server}}."
            },
            (Locale::Nl, Self::AllowOnce) => "Eén keer toestaan",
            (Locale::Nl, Self::AllowAlways) => "Altijd toestaan",
            (Locale::Nl, Self::Deny) => "Niet toestaan",
            (Locale::Nl, Self::Pending) => "De live pagina laden",
            (Locale::Nl, Self::RefusedTitle) => "Deze live pagina is geblokkeerd",
            (Locale::Nl, Self::RefusedNext) => {
                "Vraag een beheerder om haar toe te staan, of open de opgeslagen pagina."
            },
            (Locale::Nl, Self::UnavailableTitle) => "Live pagina's zijn niet beschikbaar",
            (Locale::Nl, Self::Unavailable) => {
                "Deze instantie biedt nog geen live pagina's; de opgeslagen pagina wordt getoond."
            },
            (Locale::Nl, Self::Refresh) => "Gegevens vernieuwen",
            (Locale::Nl, Self::CmdRefresh) => "De gegevens van de live pagina vernieuwen",
            (Locale::Nl, Self::Retry) => "Opnieuw proberen",
            (Locale::Nl, Self::CmdAllowOnce) => "De live pagina deze keer toestaan",
            (Locale::Nl, Self::CmdAllowAlways) => "De live pagina altijd toestaan",
            (Locale::Nl, Self::CmdDeny) => "De live pagina weigeren",
            (Locale::Nl, Self::CmdRetry) => "De live pagina opnieuw laden",
            (Locale::Nl, Self::CmdForget) => {
                "De beslissing over de eerste connector van de live pagina vergeten"
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LiveWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<LiveWords>();
    }
}
