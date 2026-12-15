//! `Item` and its parts: a row of a list or of a settings page, laid out as
//! a media (an icon, an avatar, an image), a title and a description, and
//! actions at the end; a header and a footer on lines of their own. No
//! behavior. API: `docs/components/item.md`.

use nsh_core::prelude::*;

use crate::{
    foundation::{
        class::Classes,
        icon::{
            icon_size_here, icon_size_token, provide_icon_side, provide_icon_size,
            provide_text_color, text_color_here,
        },
        size::Size,
        typography::{font_size_token, label_or_as_is, line_height, medium},
    },
    theme::{
        seeds::SPACING,
        semantic::{
            BORDER, BORDER_WIDTH, FOREGROUND, MUTED, MUTED_FOREGROUND, RADIUS_MD, RADIUS_SM,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The `outline` item's edge.
    ITEM_OUTLINE_BORDER: Color = "item-outline-border" => |t| t.color(BORDER),
    /// The `muted` item's fill.
    ITEM_MUTED: Color = "item-muted" => |t| t.color(MUTED).opacity(0.5),
    /// The description's text.
    ITEM_DESCRIPTION_FOREGROUND: Color = "item-description-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The fill of the media's square (`variant="icon"`).
    ITEM_MEDIA: Color = "item-media" => |t| t.color(MUTED),
    /// The edge of the media's square (`variant="icon"`).
    ITEM_MEDIA_BORDER: Color = "item-media-border" => |t| t.color(BORDER),
    /// The icon in the media's square (`variant="icon"`).
    ITEM_MEDIA_FOREGROUND: Color = "item-media-foreground" => |t| t.color(FOREGROUND),
    /// The item's corner radius (seen with `outline` and `muted`).
    ITEM_RADIUS: Length = "item-radius" => |t| t.length(RADIUS_MD),
    /// An extra small item's padding at the sides.
    ITEM_PADDING_X_XS: Length = "item-padding-x-xs" => |t| t.length(SPACING) * 3.0,
    /// A small item's padding at the sides (`px-4`).
    ITEM_PADDING_X_SM: Length = "item-padding-x-sm" => |t| t.length(SPACING) * 4.0,
    /// A medium item's padding at the sides (`p-4`).
    ITEM_PADDING_X_MD: Length = "item-padding-x-md" => |t| t.length(SPACING) * 4.0,
    /// A large item's padding at the sides.
    ITEM_PADDING_X_LG: Length = "item-padding-x-lg" => |t| t.length(SPACING) * 5.0,
    /// An extra small item's padding above and below.
    ITEM_PADDING_Y_XS: Length = "item-padding-y-xs" => |t| t.length(SPACING) * 2.0,
    /// A small item's padding above and below (`py-3`).
    ITEM_PADDING_Y_SM: Length = "item-padding-y-sm" => |t| t.length(SPACING) * 3.0,
    /// A medium item's padding above and below (`p-4`).
    ITEM_PADDING_Y_MD: Length = "item-padding-y-md" => |t| t.length(SPACING) * 4.0,
    /// A large item's padding above and below.
    ITEM_PADDING_Y_LG: Length = "item-padding-y-lg" => |t| t.length(SPACING) * 5.0,
    /// The gap between an extra small item's parts.
    ITEM_GAP_XS: Length = "item-gap-xs" => |t| t.length(SPACING) * 2.0,
    /// The gap between a small item's parts (`gap-2.5`).
    ITEM_GAP_SM: Length = "item-gap-sm" => |t| t.length(SPACING) * 2.5,
    /// The gap between a medium item's parts (`gap-4`).
    ITEM_GAP_MD: Length = "item-gap-md" => |t| t.length(SPACING) * 4.0,
    /// The gap between a large item's parts.
    ITEM_GAP_LG: Length = "item-gap-lg" => |t| t.length(SPACING) * 4.0,
    /// The gap between the title and the description.
    ITEM_CONTENT_GAP: Length = "item-content-gap" => |t| t.length(SPACING),
    /// The gap between the title's words and what sits beside them (a
    /// badge).
    ITEM_TITLE_GAP: Length = "item-title-gap" => |t| t.length(SPACING) * 2.0,
    /// The gap between the actions.
    ITEM_ACTIONS_GAP: Length = "item-actions-gap" => |t| t.length(SPACING) * 2.0,
    /// The gap between the header's children.
    ITEM_HEADER_GAP: Length = "item-header-gap" => |t| t.length(SPACING) * 2.0,
    /// The gap between the footer's children.
    ITEM_FOOTER_GAP: Length = "item-footer-gap" => |t| t.length(SPACING) * 2.0,
    /// The side of the media's square (`variant="icon"`).
    ITEM_MEDIA_SIZE: Length = "item-media-size" => |t| t.length(SPACING) * 8.0,
    /// The side of icons in the media's square (`variant="icon"`).
    ITEM_MEDIA_ICON_SIZE: Length = "item-media-icon-size" => |t| t.length(SPACING) * 4.0,
    /// The side of the media's image (`variant="image"`).
    ITEM_MEDIA_IMAGE_SIZE: Length = "item-media-image-size" => |t| t.length(SPACING) * 10.0,
}

/// How an `Item` is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ItemVariant {
    /// No edge, no fill: the item on the surface it is on.
    #[default]
    Default,
    /// An edge around it.
    Outline,
    /// A faint fill.
    Muted,
}

nsh_core::static_reactive!(ItemVariant: ItemVariant);

/// How an `ItemMedia` draws its content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum ItemMediaVariant {
    /// Its content as it is (an avatar, an icon at the item's size).
    #[default]
    Default,
    /// An icon in a bordered, tinted square.
    Icon,
    /// An image cut to a square with rounded corners.
    Image,
}

nsh_core::static_reactive!(ItemMediaVariant: ItemMediaVariant);

/// What an `Item` gives its parts: its size, and how many descriptions it
/// holds (its media then sits at the top, beside the title).
#[derive(Debug, Clone, Copy)]
struct InItem {
    size: Memo<Size>,
    descriptions: Signal<u32>,
}

/// The size of the item around here, `md` outside one: read it in the
/// component's body, then in bindings.
fn item_size() -> impl Fn() -> Size + Copy {
    let size = use_context::<InItem>().map(|c| c.size);
    move || size.map_or(Size::Md, |s| s.get())
}

/// The props of [`ItemGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemGroupProps {
    /// Its items, a `Separator` between them where they need one.
    pub children: Prop<Children>,
}

/// A list of items: a column, announced as a list.
#[component]
pub fn ItemGroup(props: ItemGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::List)
        .flex_col()
        .child(props.children)
}

/// The props of [`Item`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemProps {
    /// How it is drawn: `default` no edge and no fill, `outline` an edge,
    /// `muted` a faint fill.
    #[prop(default)]
    pub variant: Prop<ItemVariant>,
    /// Its size (`xs`, `sm`, `md`, `lg`): its padding, the gap between its
    /// parts, its text and its icons.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Its parts: `ItemMedia`, `ItemContent`, `ItemActions`, and
    /// `ItemHeader` / `ItemFooter` on lines of their own.
    pub children: Prop<Children>,
}

/// An item: a row of a list or of a settings page, laid out as an
/// `ItemMedia`, an `ItemContent` (`ItemTitle`, `ItemDescription`) and
/// `ItemActions`; an `ItemHeader` and an `ItemFooter` take a line of their
/// own. Not interactive: the controls inside work as usual.
#[component]
pub fn Item(props: ItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let size_prop = props.size;
    let size = computed(move || size_prop.get());
    provide_context(InItem {
        size,
        descriptions: signal(0u32),
    });
    provide_icon_size(move || size.get());
    // Inside a part that colors its text (a card, a dialog), keep its
    // color; elsewhere NSH's own text color is black in both appearances.
    let colored = text_color_here();
    provide_text_color();
    let variant = props.variant;
    let font_size = move || t.length(font_size_token(size.get()));
    let root = view()
        .flex_row()
        .flex_wrap()
        .items_center()
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .app_class(move || {
            let s = size.get();
            let classes = Classes::new()
                .length(
                    "",
                    "px",
                    t.length(s.pick(
                        ITEM_PADDING_X_XS,
                        ITEM_PADDING_X_SM,
                        ITEM_PADDING_X_MD,
                        ITEM_PADDING_X_LG,
                    )),
                )
                .length(
                    "",
                    "py",
                    t.length(s.pick(
                        ITEM_PADDING_Y_XS,
                        ITEM_PADDING_Y_SM,
                        ITEM_PADDING_Y_MD,
                        ITEM_PADDING_Y_LG,
                    )),
                )
                .length(
                    "",
                    "gap",
                    t.length(s.pick(ITEM_GAP_XS, ITEM_GAP_SM, ITEM_GAP_MD, ITEM_GAP_LG)),
                )
                .length("", "rounded", t.length(ITEM_RADIUS))
                .length("", "border", t.length(BORDER_WIDTH));
            let classes = match variant.get() {
                ItemVariant::Default => classes.push("border-transparent"),
                ItemVariant::Outline => classes
                    .color("", "border", t.color(ITEM_OUTLINE_BORDER))
                    .push("bg-transparent"),
                ItemVariant::Muted => {
                    classes
                        .push("border-transparent")
                        .color("", "bg", t.color(ITEM_MUTED))
                }
            };
            Some(classes.build())
        });
    let root = if colored {
        root
    } else {
        root.text_color(move || t.color(FOREGROUND))
    };
    root.child(props.children)
}

/// The props of [`ItemMedia`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemMediaProps {
    /// How it is drawn: `default` its content as it is; `icon` an icon in
    /// a bordered, tinted square; `image` an image cut to a square.
    #[prop(default)]
    pub variant: Prop<ItemMediaVariant>,
    /// Its content: an `Icon`, an `Avatar`, an `Image`.
    pub children: Prop<Children>,
}

/// An item's picture, at its start: an icon in a square
/// (`variant="icon"`), an image cut to a square (`variant="image"`), or
/// its content as it is. When the item has a description, centered on
/// the title's first line (or starting with it, when taller). Decorative: hidden from screen readers.
#[component]
pub fn ItemMedia(props: ItemMediaProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let variant = props.variant;
    // The square's icons take its icon size; as it is, an icon takes the
    // item's.
    let here = icon_size_here();
    provide_icon_side(move || {
        if variant.get() == ItemMediaVariant::Icon {
            t.length(ITEM_MEDIA_ICON_SIZE)
        } else {
            t.length(icon_size_token(here.get()))
        }
    });
    let described = use_context::<InItem>().map(|c| c.descriptions);
    let top = move || described.is_some_and(|d| d.get() > 0);
    let size = item_size();
    let title_line = move || line_height(t.length(font_size_token(size())));
    view()
        .accessible(false)
        .accessibility_elements_hidden(true)
        .flex_row()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        // Beside a description, at the top and at least as tall as the
        // title's line: content smaller than the line is centered on it,
        // larger content starts with it.
        .style_when(top, move |s| s.self_start().min_h(title_line))
        // Classes, so the app's class goes over them (`size-12
        // rounded-full`).
        .app_class(move || {
            let classes = Classes::new().length("", "gap", t.length(SPACING) * 2.0);
            let classes = match variant.get() {
                ItemMediaVariant::Default => classes,
                ItemMediaVariant::Icon => classes
                    .length("", "size", t.length(ITEM_MEDIA_SIZE))
                    .length("", "rounded", t.length(RADIUS_SM))
                    .length("", "border", t.length(BORDER_WIDTH))
                    .color("", "border", t.color(ITEM_MEDIA_BORDER))
                    .color("", "bg", t.color(ITEM_MEDIA))
                    .color("", "text", t.color(ITEM_MEDIA_FOREGROUND)),
                ItemMediaVariant::Image => classes
                    .length("", "size", t.length(ITEM_MEDIA_IMAGE_SIZE))
                    .length("", "rounded", t.length(RADIUS_SM))
                    .push("overflow-hidden"),
            };
            Some(classes.build())
        })
        .child(props.children)
}

/// The props of [`ItemContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemContentProps {
    /// Its parts: `ItemTitle`, `ItemDescription`.
    pub children: Prop<Children>,
}

/// An item's words: the title over the description, taking the room the
/// media and the actions leave.
#[component]
pub fn ItemContent(props: ItemContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .flex_col()
        .flex_1()
        .min_w(px(0.0))
        .gap(move || t.length(ITEM_CONTENT_GAP))
        .child(props.children)
}

/// The props of [`ItemTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemTitleProps {
    /// The title: text, and what sits beside it (a badge).
    pub children: Prop<Children>,
}

/// An item's title: medium weight, at the item's text size. A string
/// child is its words; an element child (a badge) sits beside them.
#[component]
pub fn ItemTitle(props: ItemTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let size = item_size();
    let font_size = move || t.length(font_size_token(size()));
    view()
        .flex_row()
        .items_center()
        .gap(move || t.length(ITEM_TITLE_GAP))
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(medium(t))
        .app_class(Some("w-fit max-w-full".into()))
        .children_each(props.children, |child, _| {
            label_or_as_is(child, || text(""))
        })
}

/// The props of [`ItemDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemDescriptionProps {
    /// The description: text.
    pub children: Prop<Children>,
}

/// An item's description, under its title: muted text, cut after two
/// lines (`class="line-clamp-none"` keeps every line).
#[component]
pub fn ItemDescription(props: ItemDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    if let Some(InItem { descriptions, .. }) = use_context::<InItem>() {
        descriptions.update(|n| *n += 1);
        cleanup(move || {
            // The item may go first (a page taken down whole).
            if let Some(n) = untracked(|| descriptions.try_get()) {
                descriptions.try_set(n.saturating_sub(1));
            }
        });
    }
    let t = theme();
    let size = item_size();
    let font_size = move || t.length(font_size_token(size()));
    text("")
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .app_class(move || {
            Some(
                Classes::new()
                    .push("line-clamp-2")
                    .color("", "text", t.color(ITEM_DESCRIPTION_FOREGROUND))
                    .build(),
            )
        })
        .child(props.children)
}

/// The props of [`ItemActions`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemActionsProps {
    /// The actions: buttons, a switch, a menu's trigger.
    pub children: Prop<Children>,
}

/// An item's actions, at its end: a row.
#[component]
pub fn ItemActions(props: ItemActionsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .flex_row()
        .items_center()
        .gap(move || t.length(ITEM_ACTIONS_GAP))
        .child(props.children)
}

/// The props of [`ItemHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemHeaderProps {
    /// Its content: an image across the item, a label and a menu.
    pub children: Prop<Children>,
}

/// A line across the top of an item, above its media, content and actions:
/// a row, its children spread to its ends.
#[component]
pub fn ItemHeader(props: ItemHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(move || t.length(ITEM_HEADER_GAP))
        .app_class(Some("basis-full".into()))
        .child(props.children)
}

/// The props of [`ItemFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ItemFooterProps {
    /// Its content: a note, buttons.
    pub children: Prop<Children>,
}

/// A line across the bottom of an item, below its media, content and
/// actions: a row, its children spread to its ends.
#[component]
pub fn ItemFooter(props: ItemFooterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(move || t.length(ITEM_FOOTER_GAP))
        .app_class(Some("basis-full".into()))
        .child(props.children)
}
