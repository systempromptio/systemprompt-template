// The knowledge document test host: the page model, the editor over its
// Markdown source, the title and property fields, and the intents a press
// sent to each of the three parts.

use std::collections::BTreeMap;

use systemprompt_ui_views::components::editor::{BlockEditor, EditorLens};
use systemprompt_ui_views::components::locale::{Elapsed, Locale};
use systemprompt_ui_views::components::theme::Embedded;
use systemprompt_ui_views::components::theme::rune::{Cx, El, Runtime, TextEdit};
use systemprompt_ui_views::components::theme::rune_kit::root;
use systemprompt_ui_views::frame::SizeClass;
use systemprompt_ui_views::knowledge::document::{
    DocumentCrumb, DocumentFile, DocumentRevision, KnowledgeDocumentHost, KnowledgeDocumentIntent,
    KnowledgeDocumentPage, KnowledgeDocumentParts, KnowledgeLoad, KnowledgeProperty,
    MarkdownSource, PropertyChoice, PropertyField, WordsKind, knowledge_document,
};
use systemprompt_ui_views::knowledge::language::{
    KnowledgeLanguageIntent, LanguageFallback, LanguageVariant,
};
use systemprompt_ui_views::knowledge::modes::KnowledgeModesIntent;
use systemprompt_ui_views::transcript::RowRef;

use crate::views_support::tokens;

pub(crate) const BODY: &str = "# Backups\n\nNightly **full** backups run at _02:00_ and are kept for `30` days.\n\n- Check the size\n- Keep it for 30 days\n";

pub(crate) struct KnowledgeApp {
    pub brand: Embedded,
    pub dark: bool,
    pub size: SizeClass,
    pub page: KnowledgeDocumentPage,
    pub editor: BlockEditor,
    pub title: TextEdit,
    pub fields: BTreeMap<String, TextEdit>,
    pub sent: Vec<KnowledgeDocumentIntent>,
    pub modes: Vec<KnowledgeModesIntent>,
    pub languages: Vec<KnowledgeLanguageIntent>,
}

fn choice(value: &str, label: &str) -> PropertyChoice {
    PropertyChoice {
        value: value.to_owned(),
        label: label.to_owned(),
    }
}

fn property(name: &str, label: &str, field: PropertyField) -> KnowledgeProperty {
    KnowledgeProperty {
        name: name.to_owned(),
        label: label.to_owned(),
        field,
    }
}

fn properties() -> Vec<KnowledgeProperty> {
    vec![
        property(
            "canon",
            "Canonical state",
            PropertyField::Choice {
                options: vec![choice("verified", "Verified"), choice("draft", "Draft")],
                value: Some("verified".to_owned()),
            },
        ),
        property(
            "owner",
            "Owner",
            PropertyField::Words {
                kind: WordsKind::User,
                value: "Ana".to_owned(),
            },
        ),
        property("reviewed", "Reviewed", PropertyField::Flag(true)),
        property(
            "topics",
            "Topics",
            PropertyField::Tags {
                options: vec![choice("ops", "Operations"), choice("db", "Database")],
                values: vec!["ops".to_owned()],
            },
        ),
        property(
            "review",
            "Review on",
            PropertyField::Words {
                kind: WordsKind::Date,
                value: String::new(),
            },
        ),
    ]
}

fn variant(lang: &str, revision: Option<i32>) -> LanguageVariant {
    LanguageVariant {
        lang: lang.to_owned(),
        revision,
    }
}

pub(crate) fn page(load: KnowledgeLoad) -> KnowledgeDocumentPage {
    let mut page = KnowledgeDocumentPage::new(Locale::En);
    page.load = load;
    page.space = "Engineering".to_owned();
    page.trail = vec![DocumentCrumb {
        id: RowRef("d1".to_owned()),
        title: "Operations".to_owned(),
    }];
    page.title = "Backups".to_owned();
    page.body = BODY.to_owned();
    page.revision = Some(DocumentRevision {
        number: 4,
        by: Some("Ana".to_owned()),
        ago: Elapsed::Hours(2),
    });
    page.properties = properties();
    page.files = vec![
        DocumentFile {
            id: RowRef("f1".to_owned()),
            name: "runbook.pdf".to_owned(),
            size_bytes: 20_000,
            inline: false,
        },
        DocumentFile {
            id: RowRef("f2".to_owned()),
            name: "diagram.png".to_owned(),
            size_bytes: 4_096,
            inline: true,
        },
    ];
    page.languages.current = "en".to_owned();
    page.languages.variants = vec![
        variant("en", Some(4)),
        variant("es", Some(2)),
        variant("fr", None),
    ];
    page.languages.can_create = true;
    page
}

pub(crate) fn fallback(page: &mut KnowledgeDocumentPage) {
    page.languages.fallback = Some(LanguageFallback {
        asked: "fr".to_owned(),
        shown: "en".to_owned(),
    });
}

impl KnowledgeApp {
    pub(crate) fn new(load: KnowledgeLoad, size: SizeClass) -> Self {
        let source = MarkdownSource::new(BODY);
        let editor = BlockEditor::open("knowledge-body-editor", &source, Locale::En);
        let mut fields = BTreeMap::new();
        fields.insert("owner".to_owned(), TextEdit::default());
        Self {
            brand: Embedded::Systemprompt,
            dark: false,
            size,
            page: page(load),
            editor,
            title: TextEdit::default(),
            fields,
            sent: Vec::new(),
            modes: Vec::new(),
            languages: Vec::new(),
        }
    }
}

fn send(app: &mut KnowledgeApp, intent: KnowledgeDocumentIntent) {
    app.sent.push(intent);
}

fn modes(app: &mut KnowledgeApp, intent: KnowledgeModesIntent) {
    app.modes.push(intent);
}

fn languages(app: &mut KnowledgeApp, intent: KnowledgeLanguageIntent) {
    app.languages.push(intent);
}

const fn title(app: &mut KnowledgeApp) -> &mut TextEdit {
    &mut app.title
}

fn field<'a>(app: &'a mut KnowledgeApp, name: &str) -> &'a mut TextEdit {
    app.fields.entry(name.to_owned()).or_default()
}

const fn read(app: &KnowledgeApp) -> &BlockEditor {
    &app.editor
}

const fn write(app: &mut KnowledgeApp) -> &mut BlockEditor {
    &mut app.editor
}

const HOST: KnowledgeDocumentHost<KnowledgeApp> = KnowledgeDocumentHost {
    send,
    modes,
    language: languages,
    title,
    field,
    editor: EditorLens { read, write },
};

// Why: a kit field select keys its trigger from the key it is given, so a
// lookup by the view's key matches by prefix.
pub(crate) fn has_prefix(rt: &Runtime<KnowledgeApp>, prefix: &str) -> bool {
    rt.elements()
        .into_iter()
        .any(|e| e.key.is_some_and(|k| k.starts_with(prefix)))
}

pub(crate) fn view(app: &KnowledgeApp, _: &mut Cx<KnowledgeApp>) -> El {
    let t = tokens(app.brand, app.dark);
    let mut layer = Vec::new();
    let parts = KnowledgeDocumentParts {
        editor: &app.editor,
        title: &app.title,
        fields: &app.fields,
        size: app.size,
    };
    let page = knowledge_document(t, &app.page, parts, HOST, &mut layer);
    root(page, layer)
}
