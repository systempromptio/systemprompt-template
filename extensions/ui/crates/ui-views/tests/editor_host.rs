// The editor chrome's test host: the chrome state, the bubble and the link
// popover the host keeps, a field standing in for the body, and the
// intents a press sent. Every intent runs through the chrome's take first,
// the way the host's would.

use systemprompt_ui_views::components::anchored_popover::{Access, Anchor, AnchoredState};
use systemprompt_ui_views::components::mention_field::Person;
use systemprompt_ui_views::components::text_field::TextFieldProps;
use systemprompt_ui_views::components::theme::rune::{Cx, El, KeyEvent, TextEdit, Tx};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::components::theme::{Embedded, Tokens};
use systemprompt_ui_views::editor::{
    EditorChrome, EditorHost, EditorIntent, EditorParts, editor_chrome, menu_key,
};
use systemprompt_ui_views::frame::SizeClass;

use crate::views_support::tokens;

pub(crate) struct EditorApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub chrome: EditorChrome,
    pub bubble: AnchoredState,
    pub link: AnchoredState,
    pub address: TextEdit,
    pub body: TextEdit,
    pub intents: Vec<EditorIntent>,
}

pub(crate) const SPOT: Anchor = Anchor {
    x: 120.0,
    y: 240.0,
    w: 160.0,
    h: 20.0,
};

pub(crate) fn people() -> Vec<Person> {
    vec![
        Person {
            id: "u-ana".to_owned(),
            name: "Ana".to_owned(),
        },
        Person {
            id: "u-bram".to_owned(),
            name: "Bram".to_owned(),
        },
    ]
}

impl EditorApp {
    pub(crate) fn new(brand: Embedded, dark: bool, size: SizeClass) -> Self {
        Self {
            brand,
            dark,
            size,
            chrome: EditorChrome {
                words: 1_234,
                people: people(),
                ..EditorChrome::default()
            },
            bubble: AnchoredState::default(),
            link: AnchoredState::default(),
            address: TextEdit::default(),
            body: TextEdit::default(),
            intents: Vec::new(),
        }
    }

    pub(crate) fn tokens(&self) -> &'static Tokens {
        tokens(self.brand, self.dark)
    }
}

pub(crate) fn apply(app: &mut EditorApp, intent: EditorIntent) {
    let Some(intent) = app.chrome.take(intent) else {
        return;
    };
    if intent == EditorIntent::EditLink {
        app.link.offer(SPOT);
    }
    app.intents.push(intent);
}

pub(crate) const HOST: EditorHost<EditorApp> = EditorHost {
    chrome: |a| &mut a.chrome,
    link: Access {
        state: |a| &mut a.link,
        edit: |a| &mut a.address,
    },
    send: apply,
};

pub(crate) fn view(app: &EditorApp, _: &mut Cx<EditorApp>) -> El {
    let t = app.tokens();
    let mut layer = Vec::new();
    let parts = EditorParts {
        bubble: &app.bubble,
        link: &app.link,
        address: &app.address,
        size: app.size,
    };
    let body = TextFieldProps::new("editor-body-field", "Body")
        .labelless()
        .view_with(
            t,
            &app.body,
            |a: &mut EditorApp| &mut a.body,
            |input| {
                input.on_key(|a: &mut EditorApp, ev: &KeyEvent, _: &mut Tx| {
                    let Some(intent) = menu_key(&a.chrome, ev) else {
                        return false;
                    };
                    apply(a, intent);
                    true
                })
            },
        );
    let page = editor_chrome(t, &app.chrome, parts, HOST, (body, &mut layer));
    root(page, layer)
}
