// The sign-in test host: the stage, the address field, the instances this
// device knows and the intents a press sent. Once signed in it draws the
// sidebar head, whose mark carries the same matched id as the flow's, so
// the success flight has somewhere to land.

use systemprompt_ui_views::components::surface::brand_mark;
use systemprompt_ui_views::components::theme::rune::{Cx, El, TextEdit, col, row};
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::composer::Insets;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::signin::{
    BRAND_MATCH, KnownInstance, SignInIntent, SignInModel, SignInStage, sign_in,
};
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

// The frame's mark is to take the same long-travel spring the flow's mark
// does (reported for the frame lane); this stand-in mirrors it.
const FLIGHT_SCALE: f32 = 2.0;

pub struct SignInHost {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub stage: SignInStage,
    pub address: TextEdit,
    pub known: Vec<KnownInstance>,
    pub insets: Insets,
    pub signed_in: bool,
    pub reduced: bool,
    pub intents: Vec<SignInIntent>,
}

impl SignInHost {
    pub fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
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
            reduced: false,
            intents: Vec::new(),
        }
    }

    pub fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub fn apply(host: &mut SignInHost, intent: SignInIntent) {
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

fn address(host: &mut SignInHost) -> &mut TextEdit {
    &mut host.address
}

pub fn view(host: &SignInHost, cx: &mut Cx<SignInHost>) -> El {
    let t = host.tokens();
    cx.reduced_motion(host.reduced);
    if host.signed_in {
        return col().key("app").w_full().h_full().child(
            row()
                .key("sidebar-top")
                .pl(t.layout.space.md)
                .pt(t.layout.space.md)
                .child(
                    brand_mark(t, "brand-mark", t.icons.lg)
                        .matched(BRAND_MATCH)
                        .matched_motion(
                            t.motion
                                .morph
                                .with_duration(t.motion.morph.duration * FLIGHT_SCALE),
                        ),
                ),
        );
    }
    let model = SignInModel {
        stage: host.stage.clone(),
        address: &host.address,
        known: &host.known,
        insets: host.insets,
        reduced_motion: host.reduced,
    };
    sign_in(t, &model, address, host.size, apply)
}
