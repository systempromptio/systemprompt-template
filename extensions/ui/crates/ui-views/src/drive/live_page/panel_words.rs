//! Every word the permissions panel and the status line show, in the four
//! languages.

use systemprompt_ui_components::locale::{Catalogue, Locale};

systemprompt_ui_components::catalogue_keys! {
    pub(crate) enum PanelWords {
        Title,
        Granted,
        AskFirst,
        Blocked,
        Forget,
        ForgetLabel,
        CallsLeft,
        Reading,
        Withheld,
    }
}

impl Catalogue for PanelWords {
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En, Self::Title) => "Permissions",
            (Locale::En, Self::Granted) => "{{server}}: allowed",
            (Locale::En, Self::AskFirst) => "{{server}}: asks first",
            (Locale::En, Self::Blocked) => "{{server}}: blocked",
            (Locale::En, Self::Forget) => "Forget",
            (Locale::En, Self::ForgetLabel) => "Forget the decision on {{server}}",
            (Locale::En, Self::CallsLeft) => "{{left}} of {{limit}} calls left",
            (Locale::En, Self::Reading) => "Reading: {{heading}}",
            (Locale::En, Self::Withheld) => {
                "This page asked for its script library, which this instance does not serve yet."
            },
            (Locale::Es, Self::Title) => "Permisos",
            (Locale::Es, Self::Granted) => "{{server}}: permitido",
            (Locale::Es, Self::AskFirst) => "{{server}}: pregunta antes",
            (Locale::Es, Self::Blocked) => "{{server}}: bloqueado",
            (Locale::Es, Self::Forget) => "Olvidar",
            (Locale::Es, Self::ForgetLabel) => "Olvidar la decisión sobre {{server}}",
            (Locale::Es, Self::CallsLeft) => "Quedan {{left}} de {{limit}} llamadas",
            (Locale::Es, Self::Reading) => "Leyendo: {{heading}}",
            (Locale::Es, Self::Withheld) => {
                "Esta página pidió su biblioteca de scripts, que esta instancia aún no sirve."
            },
            (Locale::Fr, Self::Title) => "Autorisations",
            (Locale::Fr, Self::Granted) => "{{server}} : autorisé",
            (Locale::Fr, Self::AskFirst) => "{{server}} : demande d'abord",
            (Locale::Fr, Self::Blocked) => "{{server}} : bloqué",
            (Locale::Fr, Self::Forget) => "Oublier",
            (Locale::Fr, Self::ForgetLabel) => "Oublier la décision sur {{server}}",
            (Locale::Fr, Self::CallsLeft) => "{{left}} appels restants sur {{limit}}",
            (Locale::Fr, Self::Reading) => "Lecture : {{heading}}",
            (Locale::Fr, Self::Withheld) => {
                "Cette page a demandé sa bibliothèque de scripts, que cette instance ne sert pas encore."
            },
            (Locale::Nl, Self::Title) => "Machtigingen",
            (Locale::Nl, Self::Granted) => "{{server}}: toegestaan",
            (Locale::Nl, Self::AskFirst) => "{{server}}: vraagt eerst",
            (Locale::Nl, Self::Blocked) => "{{server}}: geblokkeerd",
            (Locale::Nl, Self::Forget) => "Vergeten",
            (Locale::Nl, Self::ForgetLabel) => "De beslissing over {{server}} vergeten",
            (Locale::Nl, Self::CallsLeft) => "Nog {{left}} van {{limit}} aanroepen",
            (Locale::Nl, Self::Reading) => "Aan het lezen: {{heading}}",
            (Locale::Nl, Self::Withheld) => {
                "Deze pagina vroeg om haar scriptbibliotheek, die deze instantie nog niet levert."
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PanelWords;
    use systemprompt_ui_components::locale::parity::assert_parity;

    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        assert_parity::<PanelWords>();
    }
}
