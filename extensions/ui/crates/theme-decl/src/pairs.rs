//! The contrast pair table `validate` measures.
//!
//! Large text is headings and display type. They are set in
//! the primary and accent text roles, which also sit on a pressed surface (a
//! pressed tab or row label).
//!
//! The accent splits by use (owner ruling F-D12): `accent.base` decorates
//! (borders, rings, icons, the brand name), so it is measured as a non-text
//! colour on every frame ground; `accent.fill` is the surface that carries
//! `text.on_accent`, which is measured there and on the fill's hover and
//! active states only; and `text.accent` is accent-coloured text.
//!
//! Copyright (c) systemprompt.io — Business Source License 1.1.
//! See <https://systemprompt.io> for licensing details.

use crate::roles::{
    AccentRole, BorderRole, ControlRole, DiffRole, IconRole, Role, SelectionRole, StatusRole,
    SurfaceRole, SyntaxRole, TextRole, Tone,
};
use crate::validate::{ContrastPair, PairKind};

const TEXT_GROUNDS: [SurfaceRole; 6] = [
    SurfaceRole::App,
    SurfaceRole::Panel,
    SurfaceRole::Raised,
    SurfaceRole::Sunken,
    SurfaceRole::Hover,
    SurfaceRole::Selected,
];
const FRAME_GROUNDS: [SurfaceRole; 4] = [
    SurfaceRole::App,
    SurfaceRole::Panel,
    SurfaceRole::Raised,
    SurfaceRole::Sunken,
];
const BODY_TEXT: [TextRole; 3] = [TextRole::Primary, TextRole::Secondary, TextRole::Muted];
const CODE_GROUNDS: [Role; 4] = [
    Role::Surface(SurfaceRole::Sunken),
    Role::Surface(SurfaceRole::Raised),
    Role::Diff(DiffRole::AddedBg),
    Role::Diff(DiffRole::RemovedBg),
];

#[must_use]
pub fn contrast_pairs() -> Vec<ContrastPair> {
    let mut pairs = Vec::new();
    text_pairs(&mut pairs);
    status_pairs(&mut pairs);
    accent_pairs(&mut pairs);
    frame_pairs(&mut pairs);
    control_pairs(&mut pairs);
    code_pairs(&mut pairs);
    large_text_pairs(&mut pairs);
    pairs
}

fn push(pairs: &mut Vec<ContrastPair>, fg: Role, bg: Role, kind: PairKind) {
    pairs.push(ContrastPair { fg, bg, kind });
}

fn text_pairs(pairs: &mut Vec<ContrastPair>) {
    let levels = [
        TextRole::Primary,
        TextRole::Secondary,
        TextRole::Muted,
        TextRole::Accent,
    ];
    for ground in TEXT_GROUNDS {
        for level in levels {
            push(
                pairs,
                Role::Text(level),
                Role::Surface(ground),
                PairKind::Text,
            );
        }
    }
}

fn status_pairs(pairs: &mut Vec<ContrastPair>) {
    for tone in Tone::ALL {
        let status = |role| Role::Status(*tone, role);
        push(
            pairs,
            status(StatusRole::Fg),
            status(StatusRole::Bg),
            PairKind::Text,
        );
        push(
            pairs,
            status(StatusRole::OnSolid),
            status(StatusRole::Solid),
            PairKind::Text,
        );
        for ground in TEXT_GROUNDS {
            push(
                pairs,
                status(StatusRole::Fg),
                Role::Surface(ground),
                PairKind::Text,
            );
        }
    }
}

fn accent_pairs(pairs: &mut Vec<ContrastPair>) {
    push(
        pairs,
        Role::Text(TextRole::Accent),
        Role::Accent(AccentRole::Subtle),
        PairKind::Text,
    );
    for fill in [AccentRole::Fill, AccentRole::Hover, AccentRole::Active] {
        push(
            pairs,
            Role::Text(TextRole::OnAccent),
            Role::Accent(fill),
            PairKind::Text,
        );
    }
}

fn frame_pairs(pairs: &mut Vec<ContrastPair>) {
    for ground in FRAME_GROUNDS {
        let ground = Role::Surface(ground);
        push(
            pairs,
            Role::Border(BorderRole::Focus),
            ground,
            PairKind::Focus,
        );
        push(
            pairs,
            Role::Border(BorderRole::Strong),
            ground,
            PairKind::Border,
        );
        push(
            pairs,
            Role::Control(ControlRole::Border),
            ground,
            PairKind::Border,
        );
        push(
            pairs,
            Role::Control(ControlRole::Checked),
            ground,
            PairKind::Border,
        );
        push(
            pairs,
            Role::Accent(AccentRole::Base),
            ground,
            PairKind::Border,
        );
        for icon in [
            IconRole::Primary,
            IconRole::Secondary,
            IconRole::Muted,
            IconRole::Accent,
        ] {
            push(pairs, Role::Icon(icon), ground, PairKind::Icon);
        }
    }
    push(
        pairs,
        Role::Icon(IconRole::OnAccent),
        Role::Accent(AccentRole::Fill),
        PairKind::Icon,
    );
}

fn control_pairs(pairs: &mut Vec<ContrastPair>) {
    let field = Role::Control(ControlRole::Background);
    push(
        pairs,
        Role::Control(ControlRole::Foreground),
        field,
        PairKind::Text,
    );
    push(
        pairs,
        Role::Control(ControlRole::Placeholder),
        field,
        PairKind::Text,
    );
    push(
        pairs,
        Role::Control(ControlRole::OnChecked),
        Role::Control(ControlRole::Checked),
        PairKind::Icon,
    );
}

fn code_pairs(pairs: &mut Vec<ContrastPair>) {
    for syntax in SyntaxRole::ALL {
        for ground in CODE_GROUNDS {
            push(pairs, Role::Syntax(*syntax), ground, PairKind::Text);
        }
    }
    for ground in [DiffRole::AddedBg, DiffRole::RemovedBg, DiffRole::HunkBg] {
        for level in BODY_TEXT {
            push(pairs, Role::Text(level), Role::Diff(ground), PairKind::Text);
        }
    }
    push(
        pairs,
        Role::Diff(DiffRole::AddedFg),
        Role::Diff(DiffRole::AddedBg),
        PairKind::Text,
    );
    push(
        pairs,
        Role::Diff(DiffRole::RemovedFg),
        Role::Diff(DiffRole::RemovedBg),
        PairKind::Text,
    );
    push(
        pairs,
        Role::Text(TextRole::Primary),
        Role::Selection(SelectionRole::Background),
        PairKind::Text,
    );
}

fn large_text_pairs(pairs: &mut Vec<ContrastPair>) {
    for level in [TextRole::Primary, TextRole::Accent] {
        push(
            pairs,
            Role::Text(level),
            Role::Surface(SurfaceRole::Active),
            PairKind::LargeText,
        );
    }
}
