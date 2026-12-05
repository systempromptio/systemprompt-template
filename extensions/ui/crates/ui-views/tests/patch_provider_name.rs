// The upstream patch that names the gateway: a model whose provider is the
// gateway's own id and that the instance does not name is grouped under
// Governance in the window's language, never under the product's id.

use systemprompt_models::session::run::{ModelProvider, ModelSpec};
use systemprompt_ui_views::components::locale::Locale;
use systemprompt_ui_views::pickers::model_items_in;

use crate::dp::models;

fn gateway(name: Option<&str>) -> Vec<ModelSpec> {
    let mut list = models();
    for model in &mut list {
        model.provider = Some(ModelProvider {
            id: "systemprompt".into(),
            name: name.map(str::to_owned),
        });
    }
    list
}

#[test]
fn patch_the_unnamed_gateway_reads_as_governance_in_each_language() {
    for (locale, word) in [
        (Locale::En, "Governance"),
        (Locale::Es, "Gobernanza"),
        (Locale::Fr, "Gouvernance"),
        (Locale::Nl, "Governance"),
    ] {
        let items = model_items_in(locale, &gateway(None), None, &[]);
        assert!(items.iter().all(|i| i.group == word), "{locale:?}");
    }
}

#[test]
fn patch_a_named_gateway_keeps_the_name_the_instance_gives() {
    let items = model_items_in(Locale::En, &gateway(Some("Acme gateway")), None, &[]);
    assert!(items.iter().all(|i| i.group == "Acme gateway"));
}
