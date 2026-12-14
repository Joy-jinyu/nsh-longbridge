//! `FilterChip`: a filter of a list or a table, as a compact pill that
//! names it ("Status") and, once applied, shows its value ("Status:
//! Approved") with a button that clears it. It opens nothing itself: it is
//! the `trigger` of the app's `Popover` or `DropdownMenu`, which holds the
//! choices. Built on `nsh/base`'s `Button` (the chip, and its clear
//! button). API: `docs/components/filter-chip.md`.

use nsh_base::button as base_button;
use nsh_core::{element::Style, element::TextPartStyle, prelude::*};

use crate::{
    components::input::vertical_hit_slop,
    foundation::{
        class::Classes,
        focus::focus_ring,
        icon::{IconName, icon_size_token, icon_view},
        labels::{self, Label},
        motion,
        press::{PressEvent, Reports, press_by},
        size::{Size, pointer},
        trigger,
        typography::{font_size_token, line_height, medium},
    },
    theme::{
        Token, kind,
        seeds::SPACING,
        semantic::{
            BACKGROUND, BORDER_WIDTH, CONTROL_HEIGHT_LG, CONTROL_HEIGHT_MD, CONTROL_HEIGHT_SM,
            CONTROL_HEIGHT_TOUCH_LG, CONTROL_HEIGHT_TOUCH_MD, CONTROL_HEIGHT_TOUCH_SM,
            CONTROL_HEIGHT_TOUCH_XS, CONTROL_HEIGHT_XS, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND,
            OPACITY_DISABLED, RADIUS_MD, RING, RING_OPACITY, SCALE_ACTIVE, SCALE_ACTIVE_SM,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The corner radius.
    FILTER_CHIP_RADIUS: Length = "filter-chip-radius" => |t| t.length(RADIUS_MD),
    /// An extra small chip's height.
    FILTER_CHIP_HEIGHT_XS: Length = "filter-chip-height-xs" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_XS), t.length(CONTROL_HEIGHT_TOUCH_XS)),
    /// A small chip's height.
    FILTER_CHIP_HEIGHT_SM: Length = "filter-chip-height-sm" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_SM), t.length(CONTROL_HEIGHT_TOUCH_SM)),
    /// A medium chip's height.
    FILTER_CHIP_HEIGHT_MD: Length = "filter-chip-height-md" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_MD), t.length(CONTROL_HEIGHT_TOUCH_MD)),
    /// A large chip's height.
    FILTER_CHIP_HEIGHT_LG: Length = "filter-chip-height-lg" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_LG), t.length(CONTROL_HEIGHT_TOUCH_LG)),
    /// An extra small chip's horizontal padding.
    FILTER_CHIP_PADDING_X_XS: Length = "filter-chip-padding-x-xs" => |t| t.length(SPACING) * 1.5,
    /// A small chip's horizontal padding.
    FILTER_CHIP_PADDING_X_SM: Length = "filter-chip-padding-x-sm" => |t| t.length(SPACING) * 2.0,
    /// A medium chip's horizontal padding.
    FILTER_CHIP_PADDING_X_MD: Length = "filter-chip-padding-x-md" => |t| t.length(SPACING) * 2.5,
    /// A large chip's horizontal padding.
    FILTER_CHIP_PADDING_X_LG: Length = "filter-chip-padding-x-lg" => |t| t.length(SPACING) * 3.0,
    /// The gap between the label, the value and the icon.
    FILTER_CHIP_GAP: Length = "filter-chip-gap" => |t| t.length(SPACING),
    /// The fill while not applied.
    FILTER_CHIP: Color = "filter-chip" => |t| t.color(BACKGROUND),
    /// The edge while not applied.
    FILTER_CHIP_BORDER: Color = "filter-chip-border" => |t| t.color(INPUT),
    /// The label (the filter's name), and the text while not applied.
    FILTER_CHIP_FOREGROUND: Color = "filter-chip-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The fill under the pointer, and while its popup is open.
    FILTER_CHIP_HOVER: Color = "filter-chip-hover" => |t| t.color(MUTED).opacity(0.5),
    /// The fill while applied: neutral, not the primary color, so a row of
    /// applied filters stays quiet.
    FILTER_CHIP_APPLIED: Color = "filter-chip-applied" => |t| t.color(MUTED),
    /// The edge while applied.
    FILTER_CHIP_APPLIED_BORDER: Color = "filter-chip-applied-border" => |t| t.color(INPUT),
    /// The value, while applied.
    FILTER_CHIP_VALUE_FOREGROUND: Color = "filter-chip-value-foreground" => |t| t.color(FOREGROUND),
    /// The chevron and the clear button's cross.
    FILTER_CHIP_ICON_FOREGROUND: Color = "filter-chip-icon-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// The edge while the keyboard focus is in it.
    FILTER_CHIP_BORDER_FOCUS: Color = "filter-chip-border-focus" => |t| t.color(RING),
    /// The focus ring.
    FILTER_CHIP_RING: Color = "filter-chip-ring" => |t| t.color(RING).opacity(t.number(RING_OPACITY)),
}

/// The props of [`FilterChip`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FilterChipProps {
    /// The filter's name, such as "Status" or "Created". Defaults to an empty string.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The filter's value in words ("Approved", "3 selected", "Last 30
    /// days"). Given, the filter is applied: the chip reads "label: value"
    /// on the applied look, and offers to clear it. Left out, it is not.
    pub value_text: Prop<Option<SharedString>>,
    /// Whether an applied chip has a button that clears it (`onClear`),
    /// in its chevron's place: under the pointer or focused, and always on
    /// touch screens. Defaults to true.
    #[prop(default = true)]
    pub cleanable: Prop<bool>,
    /// Its size (`xs`, `sm`, `md`, `lg`): height, text, icons and padding
    /// change together.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No presses, no hover feedback, at half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The main button's accessible name. Defaults to its label and value.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The clear button's accessible name. Defaults to the translated "Clear".
    pub clear_button_accessibility_label: Prop<Option<SharedString>>,
    /// Tailwind classes of the chevron or cross.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the chevron or cross.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Tailwind classes of the clear button.
    pub clear_button_class: Prop<Option<SharedString>>,
    /// The inline style of the clear button.
    #[prop(default)]
    pub clear_button_style: Prop<Style>,
    /// Tailwind classes of the label part (the filter's name).
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Tailwind classes of the value part.
    pub value_class: Prop<Option<SharedString>>,
    /// The inline style of the value part.
    #[prop(default)]
    pub value_style: Prop<TextPartStyle>,
}

/// The events of a [`FilterChip`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FilterChipEvent {
    /// The chip was pressed (a tap, a click, Space or Return): where, with
    /// which modifier keys, how many clicks and by which pointer (`null`
    /// from the keyboard). As an overlay's `trigger` the press also opens
    /// or closes it.
    #[args(event)]
    Press(PressEvent),
    /// The clear button was pressed: the app clears the filter (and so
    /// leaves out `valueText`).
    Clear,
}

/// A filter chip: a compact pill naming a filter of a list ("Status ⌄")
/// that, applied, shows its value on a neutral fill ("Status: Approved")
/// and offers to clear it. Four sizes. As the `trigger` of a `Popover` or
/// a `DropdownMenu` it opens the choices and is lit while they are open.
#[component]
pub fn FilterChip(props: FilterChipProps, cx: Scope<FilterChipEvent>) -> impl IntoElement {
    let t = theme();
    let size = move || props.size.get();
    let disabled = props.disabled;
    let applied = move || props.value_text.get().is_some();
    let height = move || t.length(height_token(size()));
    let font_size = move || t.length(font_size_token(size()));
    let icon_side = move || t.length(icon_size_token(size()));

    // An overlay's trigger: the chip's press stops at its button, not at
    // the slot's view, so it opens the overlay from here
    // (`foundation::trigger`), and is lit while it is open.
    let trigger = trigger::current();
    let in_slot = trigger.is_some();
    let popup = trigger.clone();
    let open = computed(move || popup.as_ref().is_some_and(|t| t.open()));

    let hovered = signal(false);
    let cleanable = computed(move || applied() && props.cleanable.get() && !disabled.get());
    let main = element_ref();
    let slop = move || vertical_hit_slop(t, height() - t.length(BORDER_WIDTH) * 2.0);

    let fill = move || {
        if !disabled.get() && (hovered.get() || open.get()) {
            t.color(FILTER_CHIP_HOVER)
        } else if applied() {
            t.color(FILTER_CHIP_APPLIED)
        } else {
            t.color(FILTER_CHIP)
        }
    };
    let edge = move || {
        if applied() {
            t.color(FILTER_CHIP_APPLIED_BORDER)
        } else {
            t.color(FILTER_CHIP_BORDER)
        }
    };
    let padding = move || (t.length(padding_token(size())) - t.length(BORDER_WIDTH)).max(px(0.0));

    let label = text(move || props.label.get())
        .number_of_lines(1u32)
        .flex_shrink_0()
        .app_class(move || {
            Some(
                Classes::new()
                    .color("", "text", t.color(FILTER_CHIP_FOREGROUND))
                    .then(props.label_class.get()),
            )
        })
        .inline_style(move || Style::from(props.label_style.get()));
    let value = move || {
        props.value_text.get().map(|words| {
            text(words)
                .number_of_lines(1u32)
                .flex_shrink(1.0)
                .min_w(px(0.0))
                .font_weight(medium(t))
                .app_class(move || {
                    Some(
                        Classes::new()
                            .color("", "text", t.color(FILTER_CHIP_VALUE_FOREGROUND))
                            .then(props.value_class.get()),
                    )
                })
                .inline_style(move || Style::from(props.value_style.get()))
        })
    };
    let icon = move |focused: Option<Signal<bool>>| {
        icon_view(
            t,
            move || {
                if focused.is_some_and(|f| !pointer() || hovered.get() || f.get()) {
                    IconName::X
                } else {
                    IconName::ChevronDown
                }
            },
            icon_side,
        )
        .app_class(move || {
            Some(
                Classes::new()
                    .color("", "text", t.color(FILTER_CHIP_ICON_FOREGROUND))
                    .then(props.icon_class.get()),
            )
        })
        .inline_style(move || props.icon_style.get())
    };
    let spoken = move || {
        props.accessibility_label.get().or_else(|| {
            Some(SharedString::from(match props.value_text.get() {
                Some(value) => format!("{}: {value}", props.label.get()),
                None => props.label.get().to_string(),
            }))
        })
    };

    let reports = Reports::press(move |e| {
        cx.emit(FilterChipEvent::Press(e));
        if let Some(trigger) = &trigger {
            trigger.toggle();
        }
    });
    let chip = base_button()
        .element_ref(&main)
        .disabled(disabled)
        .has_popup(move || in_slot)
        .expanded(move || in_slot.then(|| open.get()))
        .accessibility_label(spoken)
        .hit_slop(slop)
        .active(move |s| press_by(s, t, SCALE_ACTIVE, move || disabled.get()))
        .ps(padding)
        .pe(move || if cleanable.get() { px(0.0) } else { padding() })
        .flex_row()
        .items_center()
        .flex_auto()
        .min_w(px(0.0))
        .h_full()
        .gap(move || t.length(FILTER_CHIP_GAP))
        .cursor(Cursor::Default)
        .child(label)
        .child(dynamic(move || {
            applied().then(|| {
                text(":")
                    .ms(move || -t.length(FILTER_CHIP_GAP))
                    .text_color(move || t.color(FILTER_CHIP_FOREGROUND))
            })
        }))
        .child(dynamic(value))
        .child(dynamic(move || (!cleanable.get()).then(|| icon(None))));
    let chip = reports.listen(chip, move || disabled.get_untracked());

    // Keep the button in the tab order even before the pointer arrives.
    // Only the glyph changes. The gap and end padding belong to this
    // button so a press there cannot reach the overlay's trigger.
    let clear = move || {
        cleanable.get().then(|| {
            let focused = signal(false);
            let button = base_button()
                .accessibility_label(move || {
                    props
                        .clear_button_accessibility_label
                        .get()
                        .or_else(|| Some(labels::text(Label::Clear)))
                })
                .hit_slop(slop)
                .active(move |s| press_by(s, t, SCALE_ACTIVE_SM, || false))
                .app_class(move || {
                    Some(
                        Classes::new()
                            .push("items-center justify-center shrink-0 h-full")
                            .length("", "ps", t.length(FILTER_CHIP_GAP))
                            .length("", "pe", padding())
                            .then(props.clear_button_class.get()),
                    )
                })
                .inline_style(move || props.clear_button_style.get())
                .cursor(Cursor::Default)
                .child(icon(Some(focused)));
            Reports::new(
                move |e| {
                    if e.pointer_type.is_none() {
                        main.focus();
                    }
                    cx.emit(FilterChipEvent::Clear);
                },
                move |on| focused.set(on),
            )
            .listen(button, move || !cleanable.get_untracked())
        })
    };

    let root = view()
        .flex_row()
        .items_center()
        .disabled(disabled)
        .app_class(move || {
            Some(
                Classes::new()
                    .push("w-fit max-w-full shrink-0 whitespace-nowrap")
                    .length("", "h", height())
                    .length("", "rounded", t.length(FILTER_CHIP_RADIUS))
                    .length("", "border", t.length(BORDER_WIDTH))
                    .color("", "border", edge())
                    .color("", "bg", fill())
                    .length("", "text", font_size())
                    .length("", "leading", line_height(font_size()))
                    .build(),
            )
        })
        .focus_within(move |s| {
            focus_ring(
                s,
                t,
                move || t.color(FILTER_CHIP_RING),
                Some(FILTER_CHIP_BORDER_FOCUS),
            )
        })
        .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
        .on_mouse_enter(move |_: &MouseEvent| hovered.set(true))
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(chip)
        .child(dynamic(clear));
    motion::transition_all(root, t)
}

/// The height token of `size`.
pub fn height_token(size: Size) -> Token<kind::Length> {
    size.pick(
        FILTER_CHIP_HEIGHT_XS,
        FILTER_CHIP_HEIGHT_SM,
        FILTER_CHIP_HEIGHT_MD,
        FILTER_CHIP_HEIGHT_LG,
    )
}

fn padding_token(size: Size) -> Token<kind::Length> {
    size.pick(
        FILTER_CHIP_PADDING_X_XS,
        FILTER_CHIP_PADDING_X_SM,
        FILTER_CHIP_PADDING_X_MD,
        FILTER_CHIP_PADDING_X_LG,
    )
}
