//! Buttons and icon buttons.

use systemprompt_ui_components::button::{ButtonKind, ButtonProps, ButtonSize};
use systemprompt_ui_components::icon_button::{IconButtonKind, IconButtonProps};
use systemprompt_ui_components::theme::Tokens;
use systemprompt_ui_components::theme::rune::{El, row};
use systemprompt_ui_components::theme::rune_kit::State;

use crate::story::{Story, ignore, page};

fn button(t: &Tokens, props: &ButtonProps) -> El {
    page(t, row().child(props.view(t, ignore)))
}

fn save() -> ButtonProps {
    ButtonProps::new("save", "Save").kind(ButtonKind::Primary)
}

fn icon(t: &Tokens, props: &IconButtonProps) -> El {
    page(t, row().child(props.view(t, ignore)))
}

fn more(t: &Tokens) -> IconButtonProps {
    IconButtonProps::new("more", t.kit.glyph.chevron_down, "More actions").shortcut("Mod+K")
}

pub(super) const STORIES: &[Story] = &[
    story!(
        "button/default",
        "Button",
        "save",
        "A primary button at rest: one named button that takes a press, not disabled or busy.",
        |t, _| button(t, &save())
    ),
    story!(
        "button/hover",
        "Button, hover",
        "save",
        "The hover look forced on a primary button; the tree is the rest state's.",
        |t, _| button(t, &save().shown(State::Hover))
    ),
    story!(
        "button/pressed",
        "Button, pressed",
        "save",
        "The pressed look forced on a primary button; still enabled.",
        |t, _| button(t, &save().shown(State::Pressed))
    ),
    story!(
        "button/focus",
        "Button, focus",
        "save",
        "The focus ring forced on a primary button.",
        |t, _| button(t, &save().shown(State::Focus))
    ),
    story!(
        "button/disabled",
        "Button, disabled",
        "save",
        "A disabled button: it says disabled and drops out of the Tab order.",
        |t, _| button(t, &save().disabled(true))
    ),
    story!(
        "button/busy",
        "Button, busy",
        "save",
        "A busy button keeps its label and its Tab stop, is marked busy and is not disabled.",
        |t, _| button(t, &save().busy(true))
    ),
    story!(
        "button/secondary",
        "Button, secondary",
        "cancel",
        "The secondary kind: a plain named button.",
        |t, _| button(
            t,
            &ButtonProps::new("cancel", "Cancel").kind(ButtonKind::Secondary)
        )
    ),
    story!(
        "button/ghost",
        "Button, ghost",
        "cancel",
        "The ghost kind: a plain named button.",
        |t, _| button(
            t,
            &ButtonProps::new("cancel", "Cancel").kind(ButtonKind::Ghost)
        )
    ),
    story!(
        "button/danger",
        "Button, danger",
        "delete",
        "The danger kind: a named, enabled button.",
        |t, _| button(
            t,
            &ButtonProps::new("delete", "Delete").kind(ButtonKind::Danger)
        )
    ),
    story!(
        "button/danger-quiet",
        "Button, quiet danger",
        "sign-out",
        "The quiet destructive kind: danger-coloured words on no fill, a named, enabled button.",
        |t, _| button(
            t,
            &ButtonProps::new("sign-out", "Sign out").kind(ButtonKind::DangerQuiet)
        )
    ),
    story!(
        "button/small",
        "Button, small",
        "save",
        "The small size: the same button, smaller.",
        |t, _| button(t, &save().size(ButtonSize::Small))
    ),
    story!(
        "button/medium",
        "Button, medium",
        "save",
        "The medium size, the default.",
        |t, _| button(t, &save().size(ButtonSize::Medium))
    ),
    story!(
        "button/large",
        "Button, large",
        "save",
        "The large size: the same button, larger.",
        |t, _| button(t, &save().size(ButtonSize::Large))
    ),
    story!(
        "button/default-action",
        "Button, default action",
        "save",
        "The window's default button: Return presses it; still one named, enabled button.",
        |t, _| button(t, &save().default_action())
    ),
    story!(
        "icon-button/default",
        "Icon button",
        "more",
        "An icon-only button carries its label for readers.",
        |t, _| icon(t, &more(t))
    ),
    story!(
        "icon-button/hover",
        "Icon button, hover",
        "more",
        "The hover look forced on an icon button.",
        |t, _| icon(t, &more(t).kind(IconButtonKind::Ghost).shown(State::Hover))
    ),
    story!(
        "icon-button/focus",
        "Icon button, focus",
        "more",
        "The focus ring forced on an icon button.",
        |t, _| icon(t, &more(t).shown(State::Focus))
    ),
    story!(
        "icon-button/disabled",
        "Icon button, disabled",
        "close",
        "A disabled icon button says so and leaves the Tab order.",
        |t, _| icon(
            t,
            &IconButtonProps::new("close", t.kit.glyph.close, "Close")
                .kind(IconButtonKind::Muted)
                .disabled(true)
        )
    ),
    story!(
        "icon-button/pressed",
        "Icon button, pressed",
        "pin",
        "A toggle icon button that is on reports its pressed state.",
        |t, _| icon(
            t,
            &IconButtonProps::new("pin", t.kit.glyph.check, "Pin sidebar")
                .kind(IconButtonKind::Ghost)
                .pressed(true)
        )
    ),
    story!(
        "icon-button/expanded",
        "Icon button, expanded",
        "more",
        "An icon button that opens a menu reports it open.",
        |t, _| icon(t, &more(t).expanded(true))
    ),
];
