//! The preferences as grouped sections: Appearance as a segmented choice
//! of System, Light and Dark; Notifications as a switch; About with the
//! instance, the version, the app build and the core release; and Sign
//! out as a danger row that asks once before it signs out.

use systemprompt_ui_components::feedback::Tone as Status;
use systemprompt_ui_components::grouped::{self, GroupedCard, GroupedRow};
use systemprompt_ui_components::notice::{Callout, CalloutTone, InlineNotice};
use systemprompt_ui_components::theme::rune::{El, Haptic, TextStyle, col, row, text};

use super::super::Ctx;
use super::super::states::grouped_page;
use crate::model::ThemeWord;
use crate::state::{Intent, PhoneState};

fn segment(c: &Ctx<'_>, theme: ThemeWord, chosen: bool) -> El {
    let t = c.t;
    let p = &t.phone;
    let font = if chosen {
        TextStyle {
            weight: t.headings.title.weight,
            ..t.kit.ty.ui
        }
    } else {
        t.kit.ty.ui
    };
    let mut el = row()
        .key(format!("theme-{}", theme.label().to_lowercase()))
        .role("radio")
        .label(theme.label())
        .checked(chosen)
        .grow(1.0)
        .min_h(c.size.hit_target(t))
        .center()
        .radius(t.layout.control_radius)
        .focusable(true)
        // Why: the track is already the pressed tone, so a press shows as
        // the raised tone the chosen segment takes.
        .press_fill(p.raised)
        .child(text(theme.label()).font(font).color(p.text).a11y_hidden());
    if chosen {
        el = el.fill(p.raised).border(t.layout.hairline, p.hairline);
    }
    systemprompt_ui_components::motion::pressable(t, systemprompt_ui_components::focus::ring(t, el))
        .on_press_tx(move |s: &mut PhoneState, tx| {
            if !chosen {
                tx.haptic(Haptic::Selection);
            }
            s.set_theme(theme);
        })
}

fn appearance(c: &Ctx<'_>, s: &PhoneState) -> El {
    let t = c.t;
    let sp = &t.layout.space;
    let segments = ThemeWord::ALL
        .into_iter()
        .map(|theme| segment(c, theme, s.preferences.theme == theme));
    col()
        .key("appearance")
        .w_full()
        .padding(sp.xs)
        .radius(t.kit.radius.md)
        .fill(t.phone.grouped_card)
        .child(
            row()
                .key("themes")
                .role("radiogroup")
                .label("Appearance")
                .w_full()
                .padding(sp.xxs)
                .gap(sp.xxs)
                .radius(t.layout.control_radius)
                .fill(t.phone.pressed)
                .children(segments),
        )
}

pub fn preferences(c: &Ctx<'_>, s: &PhoneState) -> El {
    let model = &s.preferences;
    let t = c.t;
    let on = model.notifications;
    let notifications = GroupedRow::new("notifications", "Notifications")
        .label("Notifications")
        .trailing(grouped::toggle(t, on))
        .on_press_tx(move |s: &mut PhoneState, tx| {
            tx.haptic(Haptic::Selection);
            s.send(Intent::SetNotifications(!on));
        })
        .build(t)
        .role("switch")
        .checked(on);
    let mut children = vec![
        grouped::section_label(t, "appearance-heading", "Appearance"),
        appearance(c, s),
        grouped::section_label(t, "notifications-heading", "Notifications"),
        GroupedCard::new("notifications-card", grouped::inset(t, None))
            .rows([notifications])
            .build(t),
    ];
    if model.save_failed {
        children.push(
            InlineNotice::new(
                "save-failed",
                "That setting could not be kept on this phone.",
            )
            .size_class(c.size)
            .build(t),
        );
    }
    let instance = format!("Instance: {}", model.instance);
    let version = format!("Version: {}", model.version);
    let build = format!("Build: {}", model.build);
    let core = format!("Core: {}", model.core_version);
    children.push(grouped::section_label(t, "about-heading", "About"));
    children.push(
        GroupedCard::new("about", grouped::inset(t, None))
            .rows([
                GroupedRow::new("about-instance", "Instance")
                    .meta(model.instance.clone())
                    .label(instance)
                    .build(t),
                GroupedRow::new("about-version", "Version")
                    .meta(model.version.clone())
                    .label(version)
                    .build(t),
                GroupedRow::new("about-build", "Build")
                    .meta(model.build.clone())
                    .label(build)
                    .build(t),
                GroupedRow::new("about-core", "Core")
                    .meta(model.core_version.clone())
                    .label(core)
                    .build(t),
            ])
            .build(t),
    );
    let mut sign_out = GroupedRow::new("sign-out", "Sign out")
        .title_ink(Status::Danger.colors(t).fg)
        .label(if model.signing_out {
            "Signing out"
        } else {
            "Sign out"
        });
    if !model.signing_out {
        sign_out = sign_out.on_press(PhoneState::sign_out);
    }
    if s.confirm_sign_out && !model.signing_out {
        children.push(
            Callout::new(
                "sign-out-confirm",
                CalloutTone::Warning,
                format!("Sign out of {}?", model.instance),
                "This phone forgets the sign-in; you sign in again to use the instance.",
            )
            .next_step("Press Sign out again to sign out, or Back to stay signed in.")
            .size_class(c.size)
            .build(t),
        );
    }
    children.push(
        GroupedCard::new("account-actions", grouped::inset(t, None))
            .rows([sign_out.build(t).busy(model.signing_out)])
            .build(t),
    );
    grouped_page(c, s, "preferences", "Settings", children)
}
