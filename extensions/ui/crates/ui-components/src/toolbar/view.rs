//! Drawing a toolbar: its groups, dividers, More menu and trailing slot,
//! which wraps under the groups rather than clip when the row runs short.

use super::{Tool, ToolItem, ToolbarProps, ToolbarWords};
use crate::icon_button::{IconButtonKind, IconButtonProps};
use crate::layout::edge;
use crate::locale::{Catalogue, Locale};
use crate::menu::{Menu, MenuItem};
use crate::shortcut::{Platform, format};
use crate::size_class::SizeClass;
use crate::surface::{Elevation, fill};
use crate::theme::Tokens;
use crate::theme::rune::{El, el, row};

struct More {
    key: String,
    locale: Locale,
    open: bool,
    size: SizeClass,
}

impl<I: Clone + 'static> ToolbarProps<I> {
    pub fn build<S: 'static>(
        self,
        t: &Tokens,
        layer: &mut Vec<El>,
        on_intent: impl Fn(&mut S, I) + Clone + 'static,
        on_more: impl Fn(&mut S, bool) + Clone + 'static,
    ) -> El {
        let size = self.fit.map_or(SizeClass::Regular, |(_, class)| class);
        let gone = self.overflow(t);
        let s = &t.layout.space;
        let mut bar = row()
            .key(self.key.clone())
            .role("toolbar")
            .label(self.label.clone())
            .w_full()
            .min_h(size.bar_height(t))
            .px(s.sm)
            .gap(s.xs)
            .center_y()
            .flex_wrap()
            .fill(fill(t, Elevation::Flat))
            .border_sides([s.none, s.none, edge(t), s.none], t.kit.c.border_base);
        let mut spill = Vec::new();
        let mut drawn = 0usize;
        for (g, group) in self.groups.into_iter().enumerate() {
            let mut cluster = row().key(format!("group-{g}")).gap(s.xxs).center_y();
            let mut any = false;
            for (i, item) in group.items.into_iter().enumerate() {
                match item {
                    ToolItem::Tool(tool) if gone.contains(&(g, i)) => spill.push(tool),
                    ToolItem::Tool(tool) => {
                        cluster = cluster.child(tool_button(t, (&tool, size), on_intent.clone()));
                        any = true;
                    },
                    ToolItem::Menu(menu) => {
                        cluster = cluster.child(menu.build(t, layer));
                        any = true;
                    },
                }
            }
            if !any {
                continue;
            }
            if drawn > 0 {
                bar = bar.child(divider(t, g));
            }
            bar = bar.child(cluster);
            drawn += 1;
        }
        if !spill.is_empty() {
            let more = More {
                key: format!("{}-more", self.key),
                locale: self.locale,
                open: self.more_open,
                size,
            };
            bar = bar.child(more_menu(t, layer, (&more, spill), on_intent, on_more));
        }
        bar = bar.child(el().key("spacer").grow(1.0));
        if let Some(trailing) = self.trailing {
            bar = bar.child(trailing);
        }
        bar
    }
}

fn divider(t: &Tokens, group: usize) -> El {
    el().key(format!("divider-{group}"))
        .w(edge(t))
        .h(t.icons.md)
        .fill(t.kit.c.border_muted)
        .a11y_hidden()
}

fn tool_button<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    (tool, size): (&Tool<I>, SizeClass),
    on_intent: impl Fn(&mut S, I) + 'static,
) -> El {
    let hit = size.hit_target(t);
    let mut props = IconButtonProps::new(tool.key.clone(), tool.icon, tool.label.clone())
        .kind(IconButtonKind::Ghost)
        .disabled(tool.disabled);
    if let Some(on) = tool.toggled {
        props = props.pressed(on);
    }
    if let Some(binding) = &tool.shortcut {
        props = props.shortcut(binding.clone());
    }
    let intent = tool.intent.clone();
    let button = props
        .view(t, move |s: &mut S| on_intent(s, intent.clone()))
        .min_h(hit)
        .min_w(hit);
    let button = if tool.toggled == Some(true) {
        button
            .fill(t.colors.interaction_selected)
            .radius(t.layout.control_radius)
    } else {
        button
    };
    badged(t, tool, size, button)
}

fn more_menu<S: 'static, I: Clone + 'static>(
    t: &Tokens,
    layer: &mut Vec<El>,
    (more, spill): (&More, Vec<Tool<I>>),
    on_intent: impl Fn(&mut S, I) + Clone + 'static,
    on_more: impl Fn(&mut S, bool) + Clone + 'static,
) -> El {
    let label = ToolbarWords::MoreTools.text(more.locale);
    let open = more.open;
    let toggle = on_more.clone();
    let trigger = IconButtonProps::new(more.key.clone(), &crate::glyphs::MORE, label)
        .kind(IconButtonKind::Ghost)
        .expanded(open)
        .view(t, move |s: &mut S| toggle(s, !open))
        .min_h(more.size.hit_target(t))
        .min_w(more.size.hit_target(t));
    let mut menu = Menu::new(format!("{}-menu", more.key), label, trigger)
        .open(open)
        .row_height(more.size.is_compact().then(|| more.size.hit_target(t)))
        .on_close(move |s: &mut S| on_more(s, false));
    for tool in spill {
        let mut item = MenuItem::new(tool.key.clone(), labelled(&tool))
            .icon(tool.icon)
            .disabled(tool.disabled);
        if let Some(on) = tool.toggled {
            item = item.checked(on);
        }
        if let Some(binding) = &tool.shortcut {
            item = item.shortcut(format(binding, Platform::current()));
        }
        let intent = tool.intent.clone();
        let send = on_intent.clone();
        menu = menu.item(item.on_select(move |s: &mut S| send(s, intent.clone())));
    }
    menu.build(t, layer)
}

// Why: a count a tool carries is drawn beside its icon, keyed by the tool,
// so a walk and a reader find it.
pub(crate) fn badged<I>(t: &Tokens, tool: &Tool<I>, size: SizeClass, button: El) -> El {
    match &tool.badge {
        Some(count) => row()
            .key(format!("{}-badged", tool.key))
            .center_y()
            .child(button)
            .child(
                crate::typography::meta(t, size, count.clone()).key(format!("{}-count", tool.key)),
            ),
        None => button,
    }
}

// Why: folded into a menu, the count follows the tool's name.
pub(crate) fn labelled<I>(tool: &Tool<I>) -> String {
    tool.badge.as_ref().map_or_else(
        || tool.label.clone(),
        |count| format!("{} {count}", tool.label),
    )
}
