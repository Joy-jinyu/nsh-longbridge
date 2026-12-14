//! `Badge`: a badge, a small mark for a status, a category or a
//! count. No behavior. API: `docs/components/badge.md`.

use nsh_core::{element::Style, element::TextPartStyle, prelude::*};

use crate::{
    foundation::{
        class::Classes,
        icon::{provide_icon_size, provide_text_color},
        size::Size,
        typography::{label_or_as_is, line_height, medium},
    },
    theme::{
        Theme,
        seeds::SPACING,
        semantic::{
            BORDER, BORDER_WIDTH, DESTRUCTIVE, DESTRUCTIVE_FOREGROUND, FOREGROUND, INFO,
            MUTED_FOREGROUND, PRIMARY, PRIMARY_FOREGROUND, SECONDARY, SECONDARY_FOREGROUND,
            SUCCESS, TEXT_CONTROL_XS, WARNING,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The default variant's fill.
    BADGE_DEFAULT: Color = "badge-default" => |t| t.color(PRIMARY),
    /// The default variant's text and icons.
    BADGE_DEFAULT_FOREGROUND: Color = "badge-default-foreground" => |t| t.color(PRIMARY_FOREGROUND),
    /// The secondary variant's fill.
    BADGE_SECONDARY: Color = "badge-secondary" => |t| t.color(SECONDARY),
    /// The secondary variant's text and icons.
    BADGE_SECONDARY_FOREGROUND: Color = "badge-secondary-foreground" => |t| t.color(SECONDARY_FOREGROUND),
    /// The destructive variant's fill: `destructive`, at 60 % in the dark.
    BADGE_DESTRUCTIVE: Color = "badge-destructive" => |t| t.light_dark(t.color(DESTRUCTIVE), t.color(DESTRUCTIVE).opacity(0.6)),
    /// The destructive variant's text and icons.
    BADGE_DESTRUCTIVE_FOREGROUND: Color = "badge-destructive-foreground" => |t| t.color(DESTRUCTIVE_FOREGROUND),
    /// The success variant's fill: `success` at 10 %, 20 % in the dark.
    BADGE_SUCCESS: Color = "badge-success" => |t| t.light_dark(t.color(SUCCESS).opacity(0.1), t.color(SUCCESS).opacity(0.2)),
    /// The success variant's text and icons: `success` mixed 60 % with
    /// `foreground`, a shade of it that reads on its tint (darker in the
    /// light appearance, lighter in the dark).
    BADGE_SUCCESS_FOREGROUND: Color = "badge-success-foreground" => |t| t.css("color-mix(in oklab, var(--success) 60%, var(--foreground))"),
    /// The warning variant's fill.
    BADGE_WARNING: Color = "badge-warning" => |t| t.light_dark(t.color(WARNING).opacity(0.1), t.color(WARNING).opacity(0.2)),
    /// The warning variant's text and icons.
    BADGE_WARNING_FOREGROUND: Color = "badge-warning-foreground" => |t| t.css("color-mix(in oklab, var(--warning) 60%, var(--foreground))"),
    /// The info variant's fill.
    BADGE_INFO: Color = "badge-info" => |t| t.light_dark(t.color(INFO).opacity(0.1), t.color(INFO).opacity(0.2)),
    /// The info variant's text and icons.
    BADGE_INFO_FOREGROUND: Color = "badge-info-foreground" => |t| t.css("color-mix(in oklab, var(--info) 60%, var(--foreground))"),
    /// The outline variant's edge.
    BADGE_OUTLINE_BORDER: Color = "badge-outline-border" => |t| t.color(BORDER),
    /// The outline variant's text and icons.
    BADGE_OUTLINE_FOREGROUND: Color = "badge-outline-foreground" => |t| t.color(FOREGROUND),
    /// The corner radius: a pill (`rounded-full`), not following
    /// the `radius` seed.
    BADGE_RADIUS: Length = "badge-radius" => |t| t.px(9999.0),
    /// The horizontal padding (`px-2`).
    BADGE_PADDING_X: Length = "badge-padding-x" => |t| t.length(SPACING) * 2.0,
    /// The vertical padding (`py-px`): with the edge, 2 from the text to
    /// the outer edge, and the badge (20) as tall as a line of `text-sm`
    /// beside it, so it does not make that line taller.
    BADGE_PADDING_Y: Length = "badge-padding-y" => |t| t.length(SPACING) * 0.25,
    /// The gap between an icon and the text.
    BADGE_GAP: Length = "badge-gap" => |t| t.length(SPACING),
    /// The text size.
    BADGE_FONT_SIZE: Length = "badge-font-size" => |t| t.length(TEXT_CONTROL_XS),
    /// The dot's width and height, with `presentation="dot"`.
    BADGE_DOT_SIZE: Length = "badge-dot-size" => |t| t.length(SPACING) * 1.5,
    /// The text and icons with `presentation="dot"`: neutral, the dot carrying the color.
    BADGE_DOT_FOREGROUND: Color = "badge-dot-foreground" => |t| t.color(FOREGROUND),
    /// The default variant's dot.
    BADGE_DEFAULT_DOT: Color = "badge-default-dot" => |t| t.color(PRIMARY),
    /// The secondary variant's dot.
    BADGE_SECONDARY_DOT: Color = "badge-secondary-dot" => |t| t.color(MUTED_FOREGROUND),
    /// The destructive variant's dot.
    BADGE_DESTRUCTIVE_DOT: Color = "badge-destructive-dot" => |t| t.color(DESTRUCTIVE),
    /// The outline variant's dot.
    BADGE_OUTLINE_DOT: Color = "badge-outline-dot" => |t| t.color(FOREGROUND),
    /// The success variant's dot.
    BADGE_SUCCESS_DOT: Color = "badge-success-dot" => |t| t.color(SUCCESS),
    /// The warning variant's dot.
    BADGE_WARNING_DOT: Color = "badge-warning-dot" => |t| t.color(WARNING),
    /// The info variant's dot.
    BADGE_INFO_DOT: Color = "badge-info-dot" => |t| t.color(INFO),
}

/// A badge's colors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgeVariant {
    /// The `primary` fill.
    #[default]
    Default,
    /// The `secondary` fill: a quieter mark.
    Secondary,
    /// The `destructive` fill: an error, a failure.
    Destructive,
    /// An edge and no fill.
    Outline,
    /// A tint of `success`: done, approved, healthy.
    Success,
    /// A tint of `warning`: needs attention, pending, expiring.
    Warning,
    /// A tint of `info`: in progress, informational.
    Info,
}

nsh_core::static_reactive!(BadgeVariant: BadgeVariant);

/// How the badge presents the variant's color.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum BadgePresentation {
    /// The usual pill.
    #[default]
    Default,
    /// A dot before neutral text, with no fill or side padding.
    Dot,
}

nsh_core::static_reactive!(BadgePresentation: BadgePresentation);

/// The props of [`Badge`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct BadgeProps {
    /// Its colors: `default`, `secondary`, `destructive`, `outline`, or
    /// a status tint (`success`, `warning`, `info`).
    #[prop(default)]
    pub variant: Prop<BadgeVariant>,
    /// The usual pill (`default`) or a colored dot before neutral text (`dot`).
    #[prop(default)]
    pub presentation: Prop<BadgePresentation>,
    /// Tailwind classes of the decorative dot.
    pub dot_class: Prop<Option<SharedString>>,
    /// The inline style of the decorative dot.
    #[prop(default)]
    pub dot_style: Prop<Style>,
    /// Tailwind classes of the label: the part each string child sits in
    /// (its text takes the label's text classes).
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// What it says: a few words, and the library's `Icon` before or after
    /// them.
    pub children: Prop<Children>,
}

/// A badge: a small pill marking a status, a category, a
/// version or a count. Seven variants, a dot form, one size, one line
/// (truncated when too long). Not interactive: it is not pressed or
/// focused.
#[component]
pub fn Badge(props: BadgeProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let variant = move || props.variant.get();
    let dot = move || props.presentation.get() == BadgePresentation::Dot;
    let font_size = move || t.length(BADGE_FONT_SIZE);
    provide_icon_size(|| Size::Xs);
    view()
        .flex_row()
        .items_center()
        .justify_center()
        .style_when(dot, |s| s.justify_start())
        // `w-fit`: as wide as its content where a column stretches
        // its children, while a row's `items-center` still centers it (an
        // `align-self` would override the row's alignment). A class, as
        // `fit-content` has no typed setter; the app's class goes over it.
        // At least as wide as it is tall, so one character (a count) makes
        // a circle, not a pill narrower than its height.
        .app_class(move || {
            if dot() {
                return Some(SharedString::from("w-fit"));
            }
            let height = line_height(font_size())
                + t.length(BADGE_PADDING_Y) * 2.0
                + t.length(BORDER_WIDTH) * 2.0;
            Some(
                Classes::new()
                    .push("w-fit")
                    .length("", "min-w", height)
                    .build(),
            )
        })
        .flex_shrink_0()
        // A long badge is cut to its parent's width with an ellipsis.
        .max_w(Length::Definite(relative(1.0)))
        .overflow_hidden()
        .gap(move || t.length(BADGE_GAP))
        // The dot form has no fill to pad: its dot lines up with the text
        // around it.
        .px(move || {
            if dot() {
                px(0.0)
            } else {
                t.length(BADGE_PADDING_X)
            }
        })
        .py(move || t.length(BADGE_PADDING_Y))
        .rounded(move || t.length(BADGE_RADIUS))
        .border(move || t.length(BORDER_WIDTH))
        .border_color(move || {
            if dot() {
                AdaptiveColor::TRANSPARENT
            } else {
                border(t, variant())
            }
        })
        .bg(move || {
            if dot() {
                AdaptiveColor::TRANSPARENT
            } else {
                fill(t, variant())
            }
        })
        .text_color(move || {
            if dot() {
                t.color(BADGE_DOT_FOREGROUND)
            } else {
                foreground(t, variant())
            }
        })
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(medium(t))
        .whitespace_nowrap()
        .child(dynamic(move || {
            dot().then(|| {
                view()
                    .flex_shrink_0()
                    .app_class(move || {
                        let side = t.length(BADGE_DOT_SIZE);
                        Some(
                            Classes::new()
                                .length("", "w", side)
                                .length("", "h", side)
                                .length("", "rounded", side * 0.5)
                                .color("", "bg", dot_color(t, variant()))
                                .then(props.dot_class.get()),
                        )
                    })
                    .inline_style(move || props.dot_style.get())
                    .accessible(false)
                    .accessibility_elements_hidden(true)
            })
        }))
        .children_each(props.children, move |child, _| {
            label_or_as_is(child, || {
                text("")
                    .number_of_lines(1u32)
                    .flex_shrink(1.0)
                    .min_w(px(0.0))
                    .app_class(props.label_class)
                    .inline_style(move || Style::from(props.label_style.get()))
            })
        })
}

fn fill(t: Theme, variant: BadgeVariant) -> AdaptiveColor {
    match variant {
        BadgeVariant::Default => t.color(BADGE_DEFAULT),
        BadgeVariant::Secondary => t.color(BADGE_SECONDARY),
        BadgeVariant::Destructive => t.color(BADGE_DESTRUCTIVE),
        BadgeVariant::Outline => AdaptiveColor::TRANSPARENT,
        BadgeVariant::Success => t.color(BADGE_SUCCESS),
        BadgeVariant::Warning => t.color(BADGE_WARNING),
        BadgeVariant::Info => t.color(BADGE_INFO),
    }
}

fn dot_color(t: Theme, variant: BadgeVariant) -> AdaptiveColor {
    match variant {
        BadgeVariant::Default => t.color(BADGE_DEFAULT_DOT),
        BadgeVariant::Secondary => t.color(BADGE_SECONDARY_DOT),
        BadgeVariant::Destructive => t.color(BADGE_DESTRUCTIVE_DOT),
        BadgeVariant::Outline => t.color(BADGE_OUTLINE_DOT),
        BadgeVariant::Success => t.color(BADGE_SUCCESS_DOT),
        BadgeVariant::Warning => t.color(BADGE_WARNING_DOT),
        BadgeVariant::Info => t.color(BADGE_INFO_DOT),
    }
}

fn foreground(t: Theme, variant: BadgeVariant) -> AdaptiveColor {
    match variant {
        BadgeVariant::Default => t.color(BADGE_DEFAULT_FOREGROUND),
        BadgeVariant::Secondary => t.color(BADGE_SECONDARY_FOREGROUND),
        BadgeVariant::Destructive => t.color(BADGE_DESTRUCTIVE_FOREGROUND),
        BadgeVariant::Outline => t.color(BADGE_OUTLINE_FOREGROUND),
        BadgeVariant::Success => t.color(BADGE_SUCCESS_FOREGROUND),
        BadgeVariant::Warning => t.color(BADGE_WARNING_FOREGROUND),
        BadgeVariant::Info => t.color(BADGE_INFO_FOREGROUND),
    }
}

fn border(t: Theme, variant: BadgeVariant) -> AdaptiveColor {
    match variant {
        BadgeVariant::Outline => t.color(BADGE_OUTLINE_BORDER),
        _ => AdaptiveColor::TRANSPARENT,
    }
}
