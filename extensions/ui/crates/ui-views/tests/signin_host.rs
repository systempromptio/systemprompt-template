// The sign-in test host: the stage, the address field, the instances this
// device knows and the intents a press sent. Once signed in it draws the
// app in place of the flow, at once.

use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    Insets, KnownInstance, SignInIntent, SignInModel, SignInStage, sign_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) struct SignInHost {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub stage: SignInStage,
    pub address: TextEdit,
    pub known: Vec<KnownInstance>,
    pub insets: Insets,
    pub signed_in: bool,
    pub intents: Vec<SignInIntent>,
}

impl SignInHost {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            stage: SignInStage::Welcome,
            address: TextEdit::default(),
            known: vec![KnownInstance {
                id: RowRef("prod".to_owned()),
                name: "Production".to_owned(),
                host: "acme.systemprompt.io".to_owned(),
            }],
            insets: Insets::default(),
            signed_in: false,
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(host: &mut SignInHost, intent: SignInIntent) {
    match intent {
        SignInIntent::Begin => {
            host.stage = SignInStage::Instance {
                checking: false,
                problem: None,
            };
        },
        SignInIntent::Continue => host.signed_in = true,
        _ => {},
    }
    host.intents.push(intent);
}

const fn address(host: &mut SignInHost) -> &mut TextEdit {
    &mut host.address
}

pub(crate) fn view(host: &SignInHost, _: &mut Cx<SignInHost>) -> El {
    let t = host.tokens();
    if host.signed_in {
        return col().key("app").w_full().h_full();
    }
    let model = SignInModel {
        locale: systemprompt_ui_views::components::locale::Locale::En,
        stage: host.stage.clone(),
        address: &host.address,
        default_instance: None,
        known: &host.known,
        insets: host.insets,
    };
    sign_in(t, &model, address, host.size, apply)
}
