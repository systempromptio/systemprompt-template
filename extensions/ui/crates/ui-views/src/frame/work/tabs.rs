//! The document tabs beside a chat in the working pane.
//!
//! One tab per open document, pressed to show it, closed by its own button,
//! reordered through the kit's drag list, and those past the pane's width
//! listed in an overflow menu. The selected tab always stays in the strip.

use systemprompt_identifiers::DocumentId;
use systemprompt_ui_components::drag_list::{Axis, DragItem, DragList, DragState};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::locale::{Catalogue, Locale};
use systemprompt_ui_components::menu::{Menu, MenuItem};
use systemprompt_ui_components::size_class::SizeClass;
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::glyphs as kit_glyphs;
use systemprompt_ui_components::{glyphs, typography};

use crate::transcript::{Binding, IntoMake, Make, RowRef, chord, palette};

// Why: a tab's width in body-text ems, a short document name and its close.
const TAB_EMS: f32 = 10.0;

systemprompt_ui_components::catalogue_keys! {
    /// A word the document tab strip draws.
    pub(crate) enum TabWords {
        Strip,
        Close,
        More,
        CmdNext,
        CmdPrevious,
        CmdClose,
        CmdSelect,
        CmdEarlier,
        CmdLater,
        CmdOverflow,
    }
}

impl Catalogue for TabWords {
    fn text(self, locale: Locale) -> &'static str {
        match (locale, self) {
            (Locale::En, Self::Strip) => "Open documents",
            (Locale::En, Self::Close) => "Close {{name}}",
            (Locale::En, Self::More) => "{{count}} more documents",
            (Locale::En, Self::CmdNext) => "Show the next document",
            (Locale::En, Self::CmdPrevious) => "Show the previous document",
            (Locale::En, Self::CmdClose) => "Close this document's tab",
            (Locale::En, Self::CmdSelect) => "Show this document",
            (Locale::En, Self::CmdEarlier) => "Move this tab earlier",
            (Locale::En, Self::CmdLater) => "Move this tab later",
            (Locale::En, Self::CmdOverflow) => "List every open document",
            (Locale::Es, Self::Strip) => "Documentos abiertos",
            (Locale::Es, Self::Close) => "Cerrar {{name}}",
            (Locale::Es, Self::More) => "{{count}} documentos más",
            (Locale::Es, Self::CmdNext) => "Mostrar el documento siguiente",
            (Locale::Es, Self::CmdPrevious) => "Mostrar el documento anterior",
            (Locale::Es, Self::CmdClose) => "Cerrar la pestaña de este documento",
            (Locale::Es, Self::CmdSelect) => "Mostrar este documento",
            (Locale::Es, Self::CmdEarlier) => "Mover esta pestaña antes",
            (Locale::Es, Self::CmdLater) => "Mover esta pestaña después",
            (Locale::Es, Self::CmdOverflow) => "Listar todos los documentos abiertos",
            (Locale::Fr, Self::Strip) => "Documents ouverts",
            (Locale::Fr, Self::Close) => "Fermer {{name}}",
            (Locale::Fr, Self::More) => "{{count}} autres documents",
            (Locale::Fr, Self::CmdNext) => "Afficher le document suivant",
            (Locale::Fr, Self::CmdPrevious) => "Afficher le document précédent",
            (Locale::Fr, Self::CmdClose) => "Fermer l'onglet de ce document",
            (Locale::Fr, Self::CmdSelect) => "Afficher ce document",
            (Locale::Fr, Self::CmdEarlier) => "Déplacer cet onglet plus tôt",
            (Locale::Fr, Self::CmdLater) => "Déplacer cet onglet plus loin",
            (Locale::Fr, Self::CmdOverflow) => "Lister tous les documents ouverts",
            (Locale::Nl, Self::Strip) => "Open documenten",
            (Locale::Nl, Self::Close) => "{{name}} sluiten",
            (Locale::Nl, Self::More) => "Nog {{count}} documenten",
            (Locale::Nl, Self::CmdNext) => "Het volgende document tonen",
            (Locale::Nl, Self::CmdPrevious) => "Het vorige document tonen",
            (Locale::Nl, Self::CmdClose) => "Het tabblad van dit document sluiten",
            (Locale::Nl, Self::CmdSelect) => "Dit document tonen",
            (Locale::Nl, Self::CmdEarlier) => "Dit tabblad naar voren schuiven",
            (Locale::Nl, Self::CmdLater) => "Dit tabblad naar achteren schuiven",
            (Locale::Nl, Self::CmdOverflow) => "Alle open documenten tonen",
        }
    }
}

/// One open document's tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocTab {
    pub id: DocumentId,
    pub title: String,
}

/// The tabs beside one chat: their order, the one shown, the drag in
/// flight and whether the overflow menu is open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DocTabs {
    pub locale: Locale,
    pub tabs: Vec<DocTab>,
    pub selected: Option<DocumentId>,
    pub drag: DragState,
    pub overflow: bool,
}

impl DocTabs {
    // Why: the tabs drawn in `width` and those the overflow lists, by
    // index; the selected one is swapped in when it would fall past.
    #[must_use]
    pub fn split(&self, t: &Tokens, (width, size): (f32, SizeClass)) -> (Vec<usize>, Vec<usize>) {
        let control = crate::look::control_height(t, size);
        let em = t.kit.ty.ui.size;
        let pitch = em.mul_add(TAB_EMS, t.layout.space.xs.mul_add(2.0, control));
        let room = ((width - control) / pitch).floor().max(1.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a small positive count of tabs"
        )]
        let fit = (room as usize).min(self.tabs.len());
        let mut shown: Vec<usize> = (0..fit).collect();
        let mut rest: Vec<usize> = (fit..self.tabs.len()).collect();
        let chosen = self
            .tabs
            .iter()
            .position(|d| Some(&d.id) == self.selected.as_ref());
        if let (Some(at), Some(last)) = (chosen, shown.last_mut())
            && at >= fit
        {
            rest.retain(|i| *i != at);
            rest.insert(0, *last);
            *last = at;
        }
        (shown, rest)
    }
}

/// What a press or a key on the tab strip asks the host to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabIntent {
    Select(RowRef),
    Close(RowRef),
    MoveEarlier(RowRef),
    MoveLater(RowRef),
    Next,
    Previous,
    ToggleOverflow,
}

impl IntoMake<Self> for TabIntent {
    fn into_make(self) -> Make<Self> {
        Make::Plain(self)
    }
}

#[must_use]
pub fn tab_bindings(locale: Locale) -> Vec<Binding<TabIntent>> {
    use TabWords as W;
    vec![
        palette(TabIntent::Select, W::CmdSelect.text(locale)),
        chord(TabIntent::Close, "Mod+W"),
        palette(TabIntent::Close, W::CmdClose.text(locale)),
        palette(TabIntent::MoveEarlier, W::CmdEarlier.text(locale)),
        palette(TabIntent::MoveLater, W::CmdLater.text(locale)),
        chord(TabIntent::Next, "Ctrl+Tab"),
        palette(TabIntent::Next, W::CmdNext.text(locale)),
        chord(TabIntent::Previous, "Ctrl+Shift+Tab"),
        palette(TabIntent::Previous, W::CmdPrevious.text(locale)),
        palette(TabIntent::ToggleOverflow, W::CmdOverflow.text(locale)),
    ]
}

/// The host's lens onto its tabs' drag, its reorder and its handler.
#[derive(Debug)]
pub struct TabHost<S> {
    pub drag: fn(&mut S) -> &mut DragState,
    pub moved: fn(&mut S, usize, usize),
    pub send: fn(&mut S, TabIntent),
}

impl<S> Clone for TabHost<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for TabHost<S> {}

fn tab<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    doc: &DocTab,
    (size, send): (SizeClass, fn(&mut S, TabIntent)),
) -> El {
    let l = tabs.locale;
    let id = doc.id.as_str();
    let chosen = tabs.selected.as_ref() == Some(&doc.id);
    let (pick, shut) = (RowRef(id.to_owned()), RowRef(id.to_owned()));
    let close = IconButtonProps::new(
        format!("doc-tab-close-{id}"),
        &kit_glyphs::CLOSE,
        TabWords::Close.say(l, &[("name", doc.title.as_str())]),
    )
    .kind(IconButtonKind::Ghost)
    .view(t, move |s: &mut S| send(s, TabIntent::Close(shut.clone())));
    let name = if chosen {
        typography::body_strong(t, size, doc.title.clone())
    } else {
        typography::body(t, size, doc.title.clone())
    };
    row()
        .key(format!("doc-tab-{id}"))
        .role("tab")
        .label(doc.title.clone())
        .focus_selected(chosen)
        .w(t.kit.ty.ui.size * TAB_EMS)
        .gap(t.layout.space.xxs)
        .center_y()
        .child(
            name.truncate()
                .grow(1.0)
                .shrink()
                .min_w(t.layout.space.none),
        )
        .child(close)
        .on_press(move |s: &mut S| send(s, TabIntent::Select(pick.clone())))
}

#[must_use]
pub fn doc_tabs<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    (width, size): (f32, SizeClass),
    host: TabHost<S>,
    layer: &mut Vec<El>,
) -> El {
    let l = tabs.locale;
    let (shown, rest) = tabs.split(t, (width, size));
    let mut list = DragList::new("doc-tabs", TabWords::Strip.text(l), host.drag, host.moved)
        .axis(Axis::Horizontal)
        .locale(l)
        .size_class(size);
    for i in shown {
        let doc = &tabs.tabs[i];
        list = list.item(DragItem {
            id: doc.id.as_str().to_owned(),
            label: doc.title.clone(),
            body: tab(t, tabs, doc, (size, host.send)),
        });
    }
    let strip = list.build(t, &tabs.drag, layer);
    let mut bar = row()
        .key("doc-tab-strip")
        .role("tablist")
        .label(TabWords::Strip.text(l))
        .w_full()
        .center_y()
        .child(strip);
    if !rest.is_empty() {
        bar = bar.child(overflow(t, tabs, &rest, host.send, layer));
    }
    bar
}

fn overflow<S: 'static>(
    t: &Tokens,
    tabs: &DocTabs,
    rest: &[usize],
    send: fn(&mut S, TabIntent),
    layer: &mut Vec<El>,
) -> El {
    let l = tabs.locale;
    let count = rest.len().to_string();
    let label = TabWords::More.say(l, &[("count", count.as_str())]);
    let trigger = IconButtonProps::new("doc-tab-more", &glyphs::MORE, label.clone())
        .kind(IconButtonKind::Ghost)
        .expanded(tabs.overflow)
        .view(t, move |s: &mut S| send(s, TabIntent::ToggleOverflow));
    let mut menu = Menu::new("doc-tab-overflow", label, trigger)
        .open(tabs.overflow)
        .on_close(move |s: &mut S| send(s, TabIntent::ToggleOverflow));
    for i in rest {
        let doc = &tabs.tabs[*i];
        let row = RowRef(doc.id.as_str().to_owned());
        menu = menu.item(
            MenuItem::new(
                format!("doc-tab-more-{}", doc.id.as_str()),
                doc.title.clone(),
            )
            .on_select(move |s: &mut S| send(s, TabIntent::Select(row.clone()))),
        );
    }
    menu.build(t, layer)
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_language_answers_every_key_with_the_same_placeholders() {
        systemprompt_ui_components::locale::parity::assert_parity::<super::TabWords>();
    }
}
