//! How the knowledge base moves on a press. Nothing here reads a clock or
//! the network; every effect is a request handed to the port.

mod answer;

use systemprompt_ui_components::locale::Locale;
use systemprompt_ui_components::theme::rune::TextEdit;

pub use answer::answer;

use super::intent::KnowledgeIntent;
use super::model::PageRead;
use super::port::{KnowledgePort, KnowledgeRequest};
use super::state::{Answering, KnowledgeLoad, KnowledgeOver, KnowledgeState, PageOpen, Writing};
use crate::row::RowRef;

fn reread<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    if s.load != KnowledgeLoad::Ready {
        s.load = KnowledgeLoad::Loading;
    }
    port.request(KnowledgeRequest::Tree);
}

// Why: the knowledge base came on screen: it speaks the app's language,
// nothing stands over it, and its tree is read again; where the drill-down
// stood is kept.
pub fn enter<P: KnowledgePort>(port: &mut P, locale: Locale) {
    let s = port.knowledge();
    s.locale = locale;
    s.opened = None;
    s.over = None;
    s.notice = None;
    reread(port);
}

fn drill(s: &mut KnowledgeState, at: RowRef) {
    let known = if s.trail.is_empty() {
        s.spaces.iter().any(|space| space.id == at)
    } else {
        s.has_pages(&at)
    };
    if known {
        s.trail.push(at);
    }
}

pub(super) fn open<P: KnowledgePort>(port: &mut P, document: RowRef, page: Option<PageRead>) {
    let load = if page.is_some() {
        KnowledgeLoad::Ready
    } else {
        KnowledgeLoad::Loading
    };
    let read = page.is_none();
    port.knowledge().opened = Some(PageOpen {
        id: document.clone(),
        page,
        load,
    });
    let lang = None;
    if read {
        port.request(KnowledgeRequest::Read { document, lang });
    }
}

pub(super) fn close<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    if s.opened.take().is_none() {
        return;
    }
    s.over = None;
    port.request(KnowledgeRequest::Close);
}

fn language<P: KnowledgePort>(port: &mut P, index: usize) {
    let s = port.knowledge();
    let Some(open) = s.opened.as_mut() else {
        return;
    };
    let wanted = open
        .page
        .as_ref()
        .and_then(|page| page.langs.get(index).filter(|lang| **lang != page.lang))
        .cloned();
    let Some(lang) = wanted else {
        return;
    };
    open.load = KnowledgeLoad::Loading;
    let document = open.id.clone();
    port.request(KnowledgeRequest::Read {
        document,
        lang: Some(lang),
    });
}

fn search<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    let query = s.query.text.trim().to_owned();
    s.hits.clear();
    if query.is_empty() {
        s.searched = KnowledgeLoad::Idle;
        s.answer = Answering::None;
        return;
    }
    s.searched = KnowledgeLoad::Loading;
    s.answer = Answering::Asking;
    port.request(KnowledgeRequest::Search(query.clone()));
    port.request(KnowledgeRequest::Ask(query));
}

fn stand(s: &mut KnowledgeState, over: KnowledgeOver) {
    if s.writing.is_some() {
        return;
    }
    let page = s.page().filter(|page| page.may_write);
    let (title, body) = match over {
        KnowledgeOver::New if s.may_add() => (String::new(), String::new()),
        KnowledgeOver::Edit | KnowledgeOver::Bin => match page {
            Some(page) => (page.title.clone(), page.body.clone()),
            None => return,
        },
        KnowledgeOver::New => return,
    };
    s.title = TextEdit::new(title);
    s.body = TextEdit::new(body);
    s.needs_title = false;
    s.over = Some(over);
}

// Why: a page is not sent without a title; the form says so and stays.
fn titled(s: &mut KnowledgeState) -> Option<String> {
    let title = s.title.text.trim().to_owned();
    s.needs_title = title.is_empty();
    (!title.is_empty()).then_some(title)
}

fn submit_new<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    if s.over != Some(KnowledgeOver::New) || s.writing.is_some() {
        return;
    }
    let Some(title) = titled(s) else {
        return;
    };
    let Some(place) = s.place() else {
        return;
    };
    let space = place.space.id.clone();
    let parent = place.page.map(|page| page.id.clone());
    s.writing = Some(Writing::Create);
    port.request(KnowledgeRequest::Create {
        space,
        parent,
        title,
    });
}

fn save<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    if s.over != Some(KnowledgeOver::Edit) || s.writing.is_some() {
        return;
    }
    let Some(title) = titled(s) else {
        return;
    };
    let Some(page) = s.page() else {
        return;
    };
    let request = KnowledgeRequest::Save {
        document: page.id.clone(),
        lang: page.lang.clone(),
        revision: page.revision,
        title,
        body: s.body.text.clone(),
    };
    s.writing = Some(Writing::Save);
    port.request(request);
}

// Why: the bin is asked once; only its question sends it.
fn bin<P: KnowledgePort>(port: &mut P) {
    let s = port.knowledge();
    if s.over != Some(KnowledgeOver::Bin) || s.writing.is_some() {
        return;
    }
    let Some(document) = s.opened.as_ref().map(|open| open.id.clone()) else {
        return;
    };
    s.writing = Some(Writing::Bin);
    port.request(KnowledgeRequest::Bin(document));
}

pub fn dispatch<P: KnowledgePort>(port: &mut P, intent: KnowledgeIntent) {
    match intent {
        KnowledgeIntent::Refresh => reread(port),
        KnowledgeIntent::Drill(at) => drill(port.knowledge(), at),
        KnowledgeIntent::Up => {
            port.knowledge().trail.pop();
        },
        KnowledgeIntent::Open(at) => open(port, at, None),
        KnowledgeIntent::Close => close(port),
        KnowledgeIntent::Language(index) => language(port, index),
        KnowledgeIntent::Search => search(port),
        KnowledgeIntent::NewPage => stand(port.knowledge(), KnowledgeOver::New),
        KnowledgeIntent::SubmitNew => submit_new(port),
        KnowledgeIntent::EditPage => stand(port.knowledge(), KnowledgeOver::Edit),
        KnowledgeIntent::SavePage => save(port),
        KnowledgeIntent::AskBin => stand(port.knowledge(), KnowledgeOver::Bin),
        KnowledgeIntent::Bin => bin(port),
        KnowledgeIntent::Dismiss => {
            let s = port.knowledge();
            s.over = None;
            s.needs_title = false;
        },
    }
}
