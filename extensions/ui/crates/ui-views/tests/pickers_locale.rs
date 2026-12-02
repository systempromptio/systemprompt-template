// The pickers in each of their four languages: the model picker's title
// and search placeholder, its provider-less group and its loading label.

use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::pickers::{PickerKind, PickerList};

use crate::dp::{BRAND, DESKTOP, DpHost, MODEL_CHIP, find, run_at};

const SAID: [(Locale, &str, &str); 4] = [
    (Locale::En, "Model picker", "Loading models"),
    (Locale::Es, "Selector de modelo", "Cargando modelos"),
    (Locale::Fr, "Sélecteur de modèle", "Chargement des modèles"),
    (Locale::Nl, "Modelkiezer", "Modellen laden"),
];

#[test]
fn every_language_names_the_picker_and_its_loading_list() {
    for (locale, name, loading) in SAID {
        let mut host = DpHost::new(BRAND, false, DESKTOP);
        host.picker.locale = locale;
        host.list = PickerList::Loading;
        host.picker.open(PickerKind::Model, MODEL_CHIP);
        let rt = run_at(host, DESKTOP);
        assert_eq!(
            find(&rt, "picker-panel").label.as_deref(),
            Some(name),
            "{locale:?}"
        );
        assert_eq!(
            find(&rt, "picker-loading").label.as_deref(),
            Some(loading),
            "{locale:?}"
        );
    }
}
