//! `DescriptionList` and its parts: read-only term and details pairs (an
//! order's details, a profile, a record's metadata), the term beside its
//! details or above them, in one column or several. No behavior.
//! API: `docs/components/description-list.md`.

use nsh_core::{geometry::Axis, prelude::*};

use crate::{
    foundation::{
        class::Classes,
        icon::{provide_icon_size, provide_text_color},
        size::Size,
        typography::{font_size_token, label_or_as_is, line_height},
    },
    theme::{
        seeds::SPACING,
        semantic::{FOREGROUND, MUTED_FOREGROUND},
        theme,
    },
    tokens,
};

tokens! {
    /// A term's text.
    DESCRIPTION_LIST_TERM_FOREGROUND: Color = "description-list-term-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The details' text.
    DESCRIPTION_LIST_DETAILS_FOREGROUND: Color = "description-list-details-foreground" => |t| t.color(FOREGROUND),
    /// A term's width beside its details (`horizontal`): every term of
    /// a list as wide, so the details line up in a column.
    DESCRIPTION_LIST_TERM_WIDTH: Length = "description-list-term-width" => |t| t.length(SPACING) * 32.0,
    /// The space between a term and its details beside it (`horizontal`).
    DESCRIPTION_LIST_HORIZONTAL_ITEM_GAP: Length = "description-list-horizontal-item-gap" => |t| t.length(SPACING) * 4.0,
    /// The space between a term and its details under it (`vertical`).
    DESCRIPTION_LIST_VERTICAL_ITEM_GAP: Length = "description-list-vertical-item-gap" => |t| t.length(SPACING),
    /// The space between rows of items.
    DESCRIPTION_LIST_ROW_GAP: Length = "description-list-row-gap" => |t| t.length(SPACING) * 3.0,
    /// The space between columns of items (`columns` over 1).
    DESCRIPTION_LIST_COLUMN_GAP: Length = "description-list-column-gap" => |t| t.length(SPACING) * 8.0,
}

/// What a `DescriptionList` tells its parts.
#[derive(Clone, Copy)]
struct ListCx {
    orientation: Memo<Axis>,
}

/// The orientation of the list around: `horizontal` outside one.
fn orientation() -> Axis {
    use_context::<ListCx>().map_or(Axis::Horizontal, |cx| cx.orientation.get())
}

/// The props of [`DescriptionList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionListProps {
    /// Each term beside its details (`"horizontal"`, every term
    /// `description-list-term-width` wide) or above them (`"vertical"`).
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// How many columns of items, of equal width, filled row by row (0 is
    /// taken as 1).
    #[prop(default = 1)]
    pub columns: Prop<u32>,
    /// Its size (`xs`, `sm`, `md`, `lg`): the text of every term and
    /// details, as a control's of that size, and the icons in them.
    #[prop(default)]
    pub size: Prop<Size>,
    /// Its `DescriptionItem`s, in order.
    pub children: Prop<Children>,
}

/// A description list: term and details pairs (`DescriptionItem`, holding
/// a `DescriptionTerm` and a `DescriptionDetails`), read-only, each term
/// beside its details or above them, in `columns` columns. Not
/// interactive: the controls inside work as usual. Screen readers hear a
/// group, named by its `accessibilityLabel`, and each term before its
/// details.
#[component]
pub fn DescriptionList(props: DescriptionListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let size = computed(move || props.size.get());
    provide_icon_size(move || size.get());
    provide_context(ListCx {
        orientation: computed(move || props.orientation.get()),
    });
    view()
        .role(AccessibilityRole::Group)
        .grid()
        .grid_template_columns(move || {
            let n = props.columns.get().max(1) as usize;
            SharedString::from(vec!["minmax(0, 1fr)"; n].join(" "))
        })
        .app_class(move || {
            let font_size = t.length(font_size_token(size.get()));
            Some(
                Classes::new()
                    .push("w-full")
                    .length("", "gap-x", t.length(DESCRIPTION_LIST_COLUMN_GAP))
                    .length("", "gap-y", t.length(DESCRIPTION_LIST_ROW_GAP))
                    .length("", "text", font_size)
                    .length("", "leading", line_height(font_size))
                    .color("", "text", t.color(DESCRIPTION_LIST_DETAILS_FOREGROUND))
                    .build(),
            )
        })
        .child(props.children)
}

/// The props of [`DescriptionItem`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionItemProps {
    /// Its `DescriptionTerm` and `DescriptionDetails`.
    pub children: Prop<Children>,
}

/// One pair of a `DescriptionList`: a `DescriptionTerm` and its
/// `DescriptionDetails`, beside it or under it as the list's
/// `orientation` says. Spanning columns is the app's class
/// (`col-span-2`).
#[component]
pub fn DescriptionItem(props: DescriptionItemProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .app_class(move || {
            let c = Classes::new().push("min-w-0");
            Some(
                match orientation() {
                    Axis::Horizontal => c.push("flex-row items-baseline").length(
                        "",
                        "gap",
                        t.length(DESCRIPTION_LIST_HORIZONTAL_ITEM_GAP),
                    ),
                    Axis::Vertical => c.push("flex-col").length(
                        "",
                        "gap",
                        t.length(DESCRIPTION_LIST_VERTICAL_ITEM_GAP),
                    ),
                }
                .build(),
            )
        })
        .child(props.children)
}

/// The props of [`DescriptionTerm`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionTermProps {
    /// The term: text.
    pub children: Prop<Children>,
}

/// An item's term, the name of what its details say: muted text, beside
/// the details `description-list-term-width` wide, or above them. A string
/// child is a text in the list's text styles.
#[component]
pub fn DescriptionTerm(props: DescriptionTermProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .app_class(move || {
            let c = Classes::new().push("flex-col items-start min-w-0").color(
                "",
                "text",
                t.color(DESCRIPTION_LIST_TERM_FOREGROUND),
            );
            Some(
                match orientation() {
                    Axis::Horizontal => {
                        c.push("shrink-0")
                            .length("", "w", t.length(DESCRIPTION_LIST_TERM_WIDTH))
                    }
                    Axis::Vertical => c,
                }
                .build(),
            )
        })
        .children_each(props.children, |child, _| {
            label_or_as_is(child, || {
                text("").app_class(Some(SharedString::from("max-w-full")))
            })
        })
}

/// The props of [`DescriptionDetails`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DescriptionDetailsProps {
    /// The details: text, or the app's elements (a badge, a link, a
    /// button).
    pub children: Prop<Children>,
}

/// An item's details, what its term names: its children in a column, a
/// string child a text in the list's text styles.
#[component]
pub fn DescriptionDetails(props: DescriptionDetailsProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    view()
        .app_class(move || {
            Some(
                Classes::new()
                    .push("flex-col items-start flex-1 min-w-0")
                    .color("", "text", t.color(DESCRIPTION_LIST_DETAILS_FOREGROUND))
                    .build(),
            )
        })
        .children_each(props.children, |child, _| {
            label_or_as_is(child, || {
                text("").app_class(Some(SharedString::from("max-w-full")))
            })
        })
}
