//! The Themes settings page: every built-in palette, each shown in its light
//! and dark form, and the one in use. Choosing applies it at once, keeps the
//! colour scheme, and is written through `SettingsStore::update`.

use gpui_kit::{
    AnyElement, AnyView, App, AppContext as _, Context, Entity, IntoElement, ParentElement as _,
    Render, SharedString, Styled as _, Task, Window, div, px,
};
use systemprompt_harness_shared::components::Button;
use systemprompt_harness_shared::theme::{self, radius, space, text as type_scale, tokens};
use systemprompt_harness_shared::{BrandTheme, IconName, Palette, Scheme};

use crate::app::{Services, runtime};
use crate::settings::{SettingsPage, layout};
use crate::state::AppState;
use crate::strings::settings as text;

const SWATCH_WIDTH: f32 = 150.0;
const SWATCH_HEIGHT: f32 = 56.0;
const CHIP: f32 = 14.0;

pub(super) fn settings_page() -> SettingsPage {
    SettingsPage {
        id: "themes",
        title: text::THEMES,
        icon: IconName::Sparkle,
        build,
    }
}

fn build(
    _app: Entity<AppState>,
    services: Services,
    _window: &mut Window,
    cx: &mut App,
) -> AnyView {
    cx.new(|cx| ThemesPage::new(services, cx)).into()
}

struct ThemesPage {
    services: Services,
    _settings: Task<()>,
}

impl ThemesPage {
    fn new(services: Services, cx: &Context<Self>) -> Self {
        let settings = runtime::pump(
            cx,
            services.settings().subscribe(),
            |_, _, cx| cx.notify(),
            |_, _, cx| cx.notify(),
        );
        Self {
            services,
            _settings: settings,
        }
    }

    fn theme_card(
        &self,
        index: usize,
        choice: &'static BrandTheme,
        chosen: bool,
        cx: &App,
    ) -> AnyElement {
        let store = self.services.settings().clone();
        let control = if chosen {
            Button::new(("settings-theme-use", index))
                .label(text::THEME_IN_USE)
                .icon(IconName::Check)
                .small()
                .disabled(true)
        } else {
            Button::new(("settings-theme-use", index))
                .label(text::THEME_USE)
                .small()
                .on_click(move |_, _, cx| {
                    store.update(|settings| settings.set_theme(choice));
                    theme::apply(cx, choice, theme::scheme(cx));
                })
        };
        let header = layout::row(
            text::theme_name(choice.id),
            Some(SharedString::new_static(text::theme_body(choice.id))),
            control,
            cx,
        );
        let swatches = div()
            .flex()
            .flex_row()
            .gap(space::LG)
            .child(swatch(&choice.light, Scheme::Light, cx))
            .child(swatch(&choice.dark, Scheme::Dark, cx));
        layout::card(
            text::theme_name(choice.id),
            vec![header, swatches.into_any_element()],
        )
    }
}

fn swatch(palette: &Palette, scheme: Scheme, cx: &App) -> AnyElement {
    let current = *tokens(cx);
    let chip = |color| {
        div()
            .size(px(CHIP))
            .rounded(radius::SM)
            .bg(color)
            .border_1()
            .border_color(palette.border.subtle)
    };
    div()
        .flex()
        .flex_col()
        .gap(space::XS)
        .child(
            div()
                .flex()
                .flex_col()
                .justify_between()
                .w(px(SWATCH_WIDTH))
                .h(px(SWATCH_HEIGHT))
                .p(space::SM)
                .rounded(radius::MD)
                .border_1()
                .border_color(current.border.subtle)
                .bg(palette.surface.app)
                .child(
                    div()
                        .text_size(type_scale::SMALL)
                        .text_color(palette.text.primary)
                        .child(text::THEME_SAMPLE),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap(space::XS)
                        .child(chip(palette.accent.base))
                        .child(chip(palette.surface.panel))
                        .child(chip(palette.surface.raised))
                        .child(chip(palette.text.secondary)),
                ),
        )
        .child(
            div()
                .text_size(type_scale::SMALL)
                .text_color(current.text.muted)
                .child(text::scheme(scheme)),
        )
        .into_any_element()
}

impl Render for ThemesPage {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let chosen = self.services.settings().get().theme().id;
        let body = BrandTheme::all()
            .into_iter()
            .enumerate()
            .map(|(index, choice)| self.theme_card(index, choice, choice.id == chosen, cx))
            .collect();
        layout::page("settings-themes", text::THEMES, text::THEMES_BODY, body, cx)
    }
}
