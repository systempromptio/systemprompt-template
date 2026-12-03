//! The document's files: images shown in the page first, then the rest,
//! each opened through the host.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps};
use systemprompt_ui_components::locale::Catalogue;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, col};
use systemprompt_ui_components::typography;

use super::model::DocumentFile;
use super::words::{DocumentWords as W, say};
use super::{Cx, DocumentSend, KnowledgeDocumentIntent, KnowledgeDocumentPage};
use crate::governance::touch_height;

pub const KNOWLEDGE_FILES_KEY: &str = "knowledge-files";

const KIB: u64 = 1024;

fn line(f: &DocumentFile, cx: Cx) -> String {
    let size = f.size_bytes.div_ceil(KIB).to_string();
    let word = if f.inline { W::Image } else { W::File };
    say(word, cx.1, &[("name", &f.name), ("size", &size)])
}

pub(super) fn files<S: 'static>(
    t: &Tokens,
    page: &KnowledgeDocumentPage,
    cx: Cx,
    send: DocumentSend<S>,
) -> Option<El> {
    if page.files.is_empty() {
        return None;
    }
    let (size, l) = cx;
    let mut ordered: Vec<&DocumentFile> = page.files.iter().collect();
    ordered.sort_by_key(|f| !f.inline);
    let mut out = col()
        .key(KNOWLEDGE_FILES_KEY)
        .role("group")
        .label(W::Files.text(l))
        .w_full()
        .gap(t.layout.space.xs)
        .child(typography::section_title(t, size, W::Files.text(l)));
    for f in ordered {
        let id = f.id.clone();
        let kind = if f.inline {
            ButtonKind::Secondary
        } else {
            ButtonKind::Ghost
        };
        out = out.child(
            ButtonProps::new(format!("knowledge-file-{}", f.id.0), line(f, cx))
                .kind(kind)
                .view(t, move |s: &mut S| {
                    send(s, KnowledgeDocumentIntent::OpenFile(id.clone()));
                })
                .min_h(touch_height(t, size)),
        );
    }
    Some(out)
}
