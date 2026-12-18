//! `Tabs`, `TabsList`, `TabsTrigger` and `TabsContent`: tabs on
//! `nsh/base`'s `Tabs` and `Tab` (one stop of the keyboard focus, the
//! arrows, Home and End, the tablist and tab roles and their states for
//! screen readers). `nsh/base` holds no value and no content: `Tabs` holds
//! the value, `TabsContent` the panels, and the list an indicator that
//! travels to the selected trigger. A `TabsClose` in a trigger makes it
//! closable (`onClose`). API: `docs/components/tabs.md`.

use std::{
    cell::Cell,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
};

use nsh_base::{
    radio as base_radio, radio_group as base_radio_group, tab as base_tab, tabs as base_tabs,
    terminal::is_terminal,
};
use nsh_core::{
    element::{
        LayoutTransition, OrderWatch, Spring, Style, TextPartStyle, after_render, watch_order,
    },
    geometry::Axis,
    keymap::When,
    prelude::*,
};

use crate::{
    components::{
        button::{BUTTON_GHOST_HOVER, content_gap},
        dropdown_menu::{dropdown_menu, dropdown_menu_radio_group, dropdown_menu_radio_item},
    },
    foundation::{
        class::Classes,
        focus::focus_ring,
        icon::{IconName, icon_size_token, icon_view, provide_icon_size, provide_text_color},
        labels::{self, Label},
        motion,
        press::{PressEvent, Reports, press_by},
        shadow,
        size::{Size, pointer},
        typography::{font_size_token, font_weight, label_or_as_is, line_height, medium, semibold},
    },
    theme::{
        TRANSPARENT, Token,
        host::host_choice,
        kind,
        seeds::SPACING,
        semantic::{
            ACCENT, BACKGROUND, BORDER, BORDER_WIDTH, CONTROL_HEIGHT_LG, CONTROL_HEIGHT_MD,
            CONTROL_HEIGHT_SM, CONTROL_HEIGHT_TOUCH_LG, CONTROL_HEIGHT_TOUCH_MD,
            CONTROL_HEIGHT_TOUCH_SM, CONTROL_HEIGHT_TOUCH_XS, CONTROL_HEIGHT_XS,
            FONT_WEIGHT_MEDIUM, FOREGROUND, INPUT, MUTED, MUTED_FOREGROUND, OPACITY_DISABLED,
            PRIMARY, RADIUS_LG, RADIUS_SM, RADIUS_XL, RING, RING_OPACITY, RING_WIDTH,
            SCALE_ACTIVE_SM, SECONDARY, TEXT_XL,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The space between the list and the panels.
    TABS_GAP: Length = "tabs-gap" => |t| t.length(SPACING) * 2.0,
    /// The list's fill (the `default` variant).
    TABS_LIST: Color = "tabs-list" => |t| t.color(MUTED),
    /// The list's edge (the `default` variant): none. Drawn inside the
    /// list, over its fill, so it takes no room.
    TABS_LIST_BORDER: Color = "tabs-list-border" => |_| TRANSPARENT,
    /// The list's corner radius (the `default` variant).
    TABS_LIST_RADIUS: Length = "tabs-list-radius" => |t| t.length(RADIUS_LG),
    /// The space between the list's edge and its triggers, even on every
    /// side (`spacing` × 0.5: the selected trigger sits in the track as a
    /// `sm` control in a `md` one, its corners `radius-md` in `radius-lg`).
    TABS_LIST_PADDING: Length = "tabs-list-padding" => |t| t.length(SPACING) * 0.5,
    /// An extra small list's height.
    TABS_LIST_HEIGHT_XS: Length = "tabs-list-height-xs" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_XS), t.length(CONTROL_HEIGHT_TOUCH_XS)),
    /// A small list's height.
    TABS_LIST_HEIGHT_SM: Length = "tabs-list-height-sm" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_SM), t.length(CONTROL_HEIGHT_TOUCH_SM)),
    /// A medium list's height.
    TABS_LIST_HEIGHT_MD: Length = "tabs-list-height-md" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_MD), t.length(CONTROL_HEIGHT_TOUCH_MD)),
    /// A large list's height (`h-9`).
    TABS_LIST_HEIGHT_LG: Length = "tabs-list-height-lg" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_LG), t.length(CONTROL_HEIGHT_TOUCH_LG)),
    /// A trigger's corner radius: concentric with the list's. Drawn between
    /// 0 and half the trigger's height.
    TABS_TRIGGER_RADIUS: Length = "tabs-trigger-radius" => |t| t.length(TABS_LIST_RADIUS) - t.length(TABS_LIST_PADDING),
    /// A trigger's horizontal padding (`px-2`).
    TABS_TRIGGER_PADDING_X: Length = "tabs-trigger-padding-x" => |t| t.length(SPACING) * 2.0,
    /// A trigger's text and icon at rest: `foreground` at 60 %,
    /// `muted-foreground` in the dark.
    TABS_TRIGGER_FOREGROUND: Color = "tabs-trigger-foreground" => |t| t.light_dark(t.color(FOREGROUND).opacity(0.6), t.color(MUTED_FOREGROUND)),
    /// A trigger's label weight (and the "More" button's). Read when the
    /// trigger is made.
    TABS_TRIGGER_FONT_WEIGHT: Number = "tabs-trigger-font-weight" => |t| t.number(FONT_WEIGHT_MEDIUM),
    /// The selected trigger's label weight. Read when the trigger is made.
    TABS_TRIGGER_SELECTED_FONT_WEIGHT: Number = "tabs-trigger-selected-font-weight" => |t| t.number(TABS_TRIGGER_FONT_WEIGHT),
    /// A trigger's text and icon under the pointer.
    TABS_TRIGGER_HOVER_FOREGROUND: Color = "tabs-trigger-hover-foreground" => |t| t.color(FOREGROUND),
    /// The selected trigger's fill (the `default` variant): `background`,
    /// `input` at 30 % in the dark.
    TABS_TRIGGER_SELECTED: Color = "tabs-trigger-selected" => |t| t.light_dark(t.color(BACKGROUND), t.color(INPUT).opacity(0.3)),
    /// The selected trigger's text and icon.
    TABS_TRIGGER_SELECTED_FOREGROUND: Color = "tabs-trigger-selected-foreground" => |t| t.color(FOREGROUND),
    /// The selected trigger's edge (the `default` variant): none, `input`
    /// in the dark.
    TABS_TRIGGER_SELECTED_BORDER: Color = "tabs-trigger-selected-border" => |t| t.light_dark(TRANSPARENT, t.color(INPUT)),
    /// The selected trigger's shadow level (2: `sm`; the `default` variant).
    TABS_TRIGGER_SELECTED_SHADOW: Number = "tabs-trigger-selected-shadow" => |t| t.value(2.0),
    /// A trigger's edge while it has the keyboard focus.
    TABS_TRIGGER_BORDER_FOCUS: Color = "tabs-trigger-border-focus" => |t| t.color(RING),
    /// The focus ring around a trigger.
    TABS_TRIGGER_RING: Color = "tabs-trigger-ring" => |t| t.color(RING).opacity(t.number(RING_OPACITY)),
    /// The space between a `line` list's triggers.
    TABS_LINE_GAP: Length = "tabs-line-gap" => |t| t.length(SPACING),
    /// A `line` list's line along its panel side (under a row, at the end
    /// of a column): none. The underline covers it at the selected tab.
    TABS_LINE_BORDER: Color = "tabs-line-border" => |_| TRANSPARENT,
    /// The `line` variant's underline under the selected trigger.
    TABS_LINE_INDICATOR: Color = "tabs-line-indicator" => |t| t.color(FOREGROUND),
    /// The `line` variant's underline thickness.
    TABS_LINE_INDICATOR_WIDTH: Length = "tabs-line-indicator-width" => |t| t.px(2.0),
    /// The selected trigger's fill in a vertical `line` list, which marks
    /// it by its own surface (as a sidebar's row) rather than an edge bar.
    TABS_LINE_SELECTED: Color = "tabs-line-selected" => |t| t.color(ACCENT),
    /// The selected trigger's text and icon in a vertical `line` list: a
    /// selected tab's, so a hovered tab (`foreground`) is never darker than
    /// the selected one.
    TABS_LINE_SELECTED_FOREGROUND: Color = "tabs-line-selected-foreground" => |t| t.color(TABS_TRIGGER_SELECTED_FOREGROUND),
    /// The selected tab's fill in an `enclosed` list, which joins it to the
    /// panel under it: the panel's own fill.
    TABS_ENCLOSED_SELECTED: Color = "tabs-enclosed-selected" => |t| t.color(BACKGROUND),
    /// An `enclosed` list's line along its panel side, and the selected
    /// tab's edge on its other sides.
    TABS_ENCLOSED_BORDER: Color = "tabs-enclosed-border" => |t| t.color(BORDER),
    /// A trigger's `count` beside its label (every variant but `metric`).
    TABS_COUNT_FOREGROUND: Color = "tabs-count-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A `metric` list's frame and the dividers between its tabs.
    TABS_METRIC_BORDER: Color = "tabs-metric-border" => |t| t.color(BORDER),
    /// A `metric` list's corner radius.
    TABS_METRIC_RADIUS: Length = "tabs-metric-radius" => |t| t.length(RADIUS_XL),
    /// A `metric` tab's horizontal padding.
    TABS_METRIC_PADDING_X: Length = "tabs-metric-padding-x" => |t| t.length(SPACING) * 4.0,
    /// A `metric` tab's vertical padding.
    TABS_METRIC_PADDING_Y: Length = "tabs-metric-padding-y" => |t| t.length(SPACING) * 3.0,
    /// The gap between a `metric` tab's label and its count.
    TABS_METRIC_GAP: Length = "tabs-metric-gap" => |t| t.length(SPACING),
    /// A `metric` tab's label.
    TABS_METRIC_FOREGROUND: Color = "tabs-metric-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A `metric` tab's count.
    TABS_METRIC_COUNT_FOREGROUND: Color = "tabs-metric-count-foreground" => |t| t.color(FOREGROUND),
    /// A `metric` tab's count's text size.
    TABS_METRIC_COUNT_FONT_SIZE: Length = "tabs-metric-count-font-size" => |t| t.length(TEXT_XL),
    /// A `metric` tab's fill under the pointer.
    TABS_METRIC_HOVER: Color = "tabs-metric-hover" => |t| t.color(MUTED).opacity(0.5),
    /// The selected `metric` tab's label and count: the one tab whose text
    /// takes the primary color.
    TABS_METRIC_SELECTED_FOREGROUND: Color = "tabs-metric-selected-foreground" => |t| t.color(PRIMARY),
    /// The bar under the selected `metric` tab, its whole width.
    TABS_METRIC_INDICATOR: Color = "tabs-metric-indicator" => |t| t.color(PRIMARY),
    /// That bar's height.
    TABS_METRIC_INDICATOR_WIDTH: Length = "tabs-metric-indicator-width" => |t| t.px(2.0),
    /// The space between an `outline` list's triggers.
    TABS_OUTLINE_GAP: Length = "tabs-outline-gap" => |t| t.length(SPACING) * 2.0,
    /// An `outline` trigger's corner radius: a pill, drawn at half the
    /// trigger's height.
    TABS_OUTLINE_RADIUS: Length = "tabs-outline-radius" => |t| t.px(9999.0),
    /// An extra small `outline` trigger's horizontal padding.
    TABS_OUTLINE_PADDING_X_XS: Length = "tabs-outline-padding-x-xs" => |t| t.length(SPACING) * 2.0,
    /// A small `outline` trigger's horizontal padding.
    TABS_OUTLINE_PADDING_X_SM: Length = "tabs-outline-padding-x-sm" => |t| t.length(SPACING) * 2.5,
    /// A medium `outline` trigger's horizontal padding.
    TABS_OUTLINE_PADDING_X_MD: Length = "tabs-outline-padding-x-md" => |t| t.length(SPACING) * 3.0,
    /// A large `outline` trigger's horizontal padding.
    TABS_OUTLINE_PADDING_X_LG: Length = "tabs-outline-padding-x-lg" => |t| t.length(SPACING) * 4.0,
    /// An `outline` trigger's edge, and its list's "More" button's.
    TABS_OUTLINE_BORDER: Color = "tabs-outline-border" => |t| t.color(BORDER),
    /// An unselected `outline` trigger's fill under the pointer and while
    /// held.
    TABS_OUTLINE_HOVER: Color = "tabs-outline-hover" => |t| t.color(SECONDARY),
    /// The selected `outline` trigger's edge: the list's indicator.
    TABS_OUTLINE_SELECTED_BORDER: Color = "tabs-outline-selected-border" => |t| t.color(PRIMARY),
    /// The selected `outline` trigger's text and icon.
    TABS_OUTLINE_SELECTED_FOREGROUND: Color = "tabs-outline-selected-foreground" => |t| t.color(PRIMARY),
    /// A `TabsClose`'s corner radius.
    TABS_CLOSE_RADIUS: Length = "tabs-close-radius" => |t| t.length(RADIUS_SM),
    /// A `TabsClose`'s fill under the pointer.
    TABS_CLOSE_HOVER: Color = "tabs-close-hover" => |t| t.color(BUTTON_GHOST_HOVER),
    /// What a horizontal list whose `overflow` is left out does with tabs
    /// its parent has no room for: 0 keeps them in the row, past the
    /// parent's end, for the app's scroll view (the default: shadcn/ui's);
    /// 1 moves those that do not fit to a "More" menu at the row's end
    /// (Material's and many desktop apps' tab strips; a `metric` list keeps
    /// every tab, its columns sharing the width). Read when the list is
    /// made.
    TABS_LIST_OVERFLOW: Number = "tabs-list-overflow" => |t| t.value(0.0),
}

/// What a horizontal [`TabsList`] does with the tabs its parent has no
/// room for: `tabs-list-overflow`'s values, in their numbers' order
/// (public API: never renumbered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum TabsListOverflow {
    /// They stay in the row, past its parent's end: the app puts the list
    /// in a horizontal scroll view.
    #[default]
    Visible = 0,
    /// Those that do not fit leave the row for a "More" menu at its end,
    /// which lists them; the selected tab stays in the row.
    Menu = 1,
}

nsh_core::static_reactive!(TabsListOverflow: TabsListOverflow);

host_choice!(TabsListOverflow => TABS_LIST_OVERFLOW {
    Visible = 0: "Every tab stays in the row, past its parent's end, for the app's scroll view",
    Menu = 1: "The tabs that do not fit go to a \"More\" menu at the row's end",
});

/// A tab list's look.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, PropEnum)]
pub enum TabsVariant {
    /// A segmented list: a muted track, the selected tab raised on it.
    #[default]
    Default,
    /// Tabs on no fill, the selected one underlined.
    Line,
    /// Folder tabs: tabs on a line along the panels, the selected one
    /// drawn in the panels' fill with an edge on its other sides, so it
    /// joins the panel it shows.
    Enclosed,
    /// Metric tabs: each tab a figure to compare (a label over its
    /// `count`), in equal columns of a framed row with dividers; the
    /// selected one in the primary color, a bar under its whole width.
    Metric,
    /// Outlined pills: tabs apart on no fill, each in its own pill frame;
    /// the selected one's frame and text in the primary color.
    Outline,
}

nsh_core::static_reactive!(TabsVariant: TabsVariant);

/// What a `Tabs` gives the lists, triggers and panels inside it.
#[derive(Clone, Copy)]
struct TabsContext {
    /// The selected value: the app's, else the root's own.
    value: Memo<Option<SharedString>>,
    /// The root's own value, while uncontrolled.
    own: Signal<Option<SharedString>>,
    /// The app sets `value`: a selection waits for it.
    controlled: Memo<bool>,
    orientation: Axis,
    /// A list is a radio group (`role="radiogroup"`): the panels are no
    /// tab panels.
    radio: Signal<bool>,
    /// A list is `enclosed`: it sits on the panels, with no gap.
    enclosed: Signal<bool>,
    cx: Scope<TabsEvent>,
}

impl TabsContext {
    /// Selects `value`, reporting it when it is another.
    fn select(self, value: SharedString) {
        if self.value.get_untracked().as_ref() == Some(&value) {
            return;
        }
        // While controlled, the app's `value` decides: a value it does not
        // take is not kept, so its `defaultValue` still holds if it lets go
        // of `value` later.
        if !self.controlled.get_untracked() {
            self.own.set(Some(value.clone()));
        }
        self.cx.emit(TabsEvent::Change(value));
    }
}

/// What a `TabsList` gives its triggers.
#[derive(Clone, Copy)]
struct ListContext {
    variant: Prop<TabsVariant>,
    size: Prop<Size>,
    /// The list is a radio group: its triggers are radios.
    radio: bool,
    /// The selected trigger, which the list's indicator follows.
    active: Signal<Option<ActiveTab>>,
    /// The list moves the tabs that do not fit to a "More" menu.
    overflow: Option<Overflow>,
}

/// A list's "More" menu: its triggers, measured, and those that do not fit.
#[derive(Clone, Copy)]
struct Overflow {
    /// The triggers in the list's order: the tree's, which is not the
    /// order they are made in (a tab behind a condition is made later).
    entries: Signal<Vec<Entry>>,
    /// The ids of the triggers that do not fit, which the menu lists.
    hidden: Memo<Vec<u64>>,
    /// Puts `entries` in the tree's order once a trigger comes.
    order: Stored<OrderWatch>,
}

/// A trigger as a list's "More" menu needs it.
#[derive(Clone, Copy)]
struct Entry {
    id: u64,
    value: Prop<SharedString>,
    /// What the menu shows for it.
    label: Memo<SharedString>,
    disabled: Prop<bool>,
    /// Its width the last time it was in the row.
    width: Signal<f32>,
    /// Where it starts in its parent, the last time it was in the row: the
    /// first trigger's is how far in from the list's edge its room starts.
    start: Signal<f32>,
    /// Its element, whose place in the tree orders the entries.
    node: ElementRef,
}

/// The selected trigger of a list, as its indicator needs it.
#[derive(Clone, Copy)]
struct ActiveTab {
    /// The trigger's own number: a trigger clears only its own entry.
    id: u64,
    /// The trigger's element, which the indicator follows.
    target: ElementRef,
    /// Whether the trigger is disabled: the indicator dims with it.
    disabled: Prop<bool>,
}

/// The indicator's travel to another tab: `nsh/base`'s (a 280 ms
/// response, a damping ratio of 0.85), a little springy.
fn indicator_motion() -> LayoutTransition {
    LayoutTransition::spring(Spring::new(280.0).damping_ratio(0.85))
}

/// The props of [`Tabs`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsProps {
    /// The selected tab's value (controlled): the app sets it in
    /// `onChange`. Left out, the tabs keep their own, from `defaultValue`.
    pub value: Prop<Option<SharedString>>,
    /// The first value while `value` is left out.
    pub default_value: Prop<Option<SharedString>>,
    /// The list's direction and arrow keys, and the layout: the list above
    /// the panels (`"horizontal"`) or beside them (`"vertical"`). Read when
    /// made.
    #[prop(default = Axis::Horizontal)]
    pub orientation: Prop<Axis>,
    /// The `TabsList` and the `TabsContent` panels, and anything around
    /// them.
    pub children: Prop<Children>,
}

/// The events of a [`Tabs`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsEvent {
    /// The user selected another tab (a press, or an arrow, Home or End
    /// moving the focus to it): its value, which the app makes `value`.
    #[args(value)]
    Change(SharedString),
}

/// Tabs: views of one page, one shown at a time, switched by
/// a row (or column) of tabs. It holds the selected value (the app's
/// `value`, or its own from `defaultValue`), a [`TabsList`] of
/// [`TabsTrigger`]s and the [`TabsContent`] panels, the selected one made.
#[component]
pub fn Tabs(props: TabsProps, cx: Scope<TabsEvent>) -> impl IntoElement {
    let t = theme();
    let orientation = props.orientation.get_untracked();
    let own = signal(props.default_value.get_untracked());
    let value = computed(move || props.value.get().or_else(|| own.get()));
    let enclosed = signal(false);
    provide_context(TabsContext {
        value,
        own,
        controlled: computed(move || props.value.with(Option::is_some)),
        orientation,
        radio: signal(false),
        enclosed,
        cx,
    });
    view()
        .when(orientation == Axis::Horizontal, |v| v.flex_col())
        .when(orientation == Axis::Vertical, |v| v.flex_row())
        .gap(move || {
            if enclosed.get() {
                px(0.0)
            } else {
                t.length(TABS_GAP)
            }
        })
        .child(props.children)
}

/// The props of [`TabsList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsListProps {
    /// Its look: `default` (a segmented list), `line` (underlined
    /// tabs on no fill), `enclosed` (folder tabs joined to the panel),
    /// `metric` (equal columns with a count below each label) or `outline`
    /// (framed pills, the selected one's frame in the primary color).
    #[prop(default)]
    pub variant: Prop<TabsVariant>,
    /// Its size (`xs`, `sm`, `md`, `lg`): the list's height and the
    /// triggers' text, icon and padding.
    #[prop(default)]
    pub size: Prop<Size>,
    /// What screen readers call the list ("Sections").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// The list's role for screen readers, left out a tab list.
    /// `"radiogroup"` makes it a radio group and its triggers radios (the
    /// selected one checked; the arrows select), for a list that filters
    /// or sets what is on the page rather than switching panels; the
    /// `TabsContent` panels are then no tab panels. Other roles are not
    /// taken. Read when made.
    pub role: Prop<Option<AccessibilityRole>>,
    /// What a horizontal list does with the tabs its parent has no room
    /// for: `"visible"` keeps them in the row, for the app's scroll view;
    /// `"menu"` moves those that do not fit to a "More" menu at its end.
    /// Left out, as `tabs-list-overflow` says (`"visible"` by default).
    /// Read when made; a vertical list and a `metric` list keep every tab.
    pub overflow: Prop<Option<TabsListOverflow>>,
    /// The `TabsTrigger`s, or views around them.
    pub children: Prop<Children>,
}

/// The row (or column) of a [`Tabs`]' triggers: one stop of the keyboard
/// focus, whose arrows move between the tabs and select them. A `metric`
/// row fills its parent. Other lists fit their content by default.
#[component]
pub fn TabsList(props: TabsListProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let tabs = use_context::<TabsContext>();
    let orientation = tabs.map_or(Axis::Horizontal, |c| c.orientation);
    let horizontal = orientation == Axis::Horizontal;
    let active = signal_with(None, SignalEquals::Never);
    let role = props.role.get_untracked();
    let radio = role == Some(AccessibilityRole::Radiogroup);
    if radio && let Some(c) = tabs {
        c.radio.set(true);
    }
    // The "More" menu: a horizontal list's, asked for or the host's
    // convention. The list is then no wider than its parent, and as wide
    // while tabs are in the menu, so its width less its insets is the room
    // the triggers have.
    let menu = horizontal
        && !is_terminal()
        && props
            .overflow
            .get_untracked()
            .unwrap_or_else(|| untracked(|| TabsListOverflow::of(t)))
            == TabsListOverflow::Menu;
    let room = signal(0.0f32);
    let more_width = signal(0.0f32);
    let overflow = menu.then(|| {
        let entries = signal_with(Vec::<Entry>::new(), SignalEquals::Never);
        let hidden = computed(move || {
            let variant = props.variant.get();
            // A `metric` list's tabs share its width as equal columns: none
            // is left out for want of room.
            if variant == TabsVariant::Metric {
                return Vec::new();
            }
            let gap = list_gap(t, variant).0;
            let widths: Vec<f32> = entries.with(|e| e.iter().map(|e| e.width.get()).collect());
            // Inside the list's padding and border, the app's too, taken as
            // as wide at the end as before the first trigger.
            let inset = entries.with(|e| e.first().map_or(0.0, |e| e.start.get()));
            let fit = fitting(
                room.get() - inset * 2.0,
                &widths,
                gap,
                // Until it is measured: as wide as the list is high.
                if more_width.get() > 0.0 {
                    more_width.get()
                } else {
                    t.length(list_height_token(props.size.get())).0
                },
                tabs.and_then(|c| c.value.get())
                    .and_then(|v| entries.with(|e| e.iter().position(|e| e.value.get() == v))),
            );
            entries.with(|e| {
                e.iter()
                    .enumerate()
                    .filter(|(i, _)| !fit.contains(i))
                    .map(|(_, e)| e.id)
                    .collect()
            })
        });
        // `watch_order` is public but `#[doc(hidden)]` in nsh (`nsh/base`'s
        // menus use it), and nothing documented gives the tree's order:
        // check it when the nsh the library builds against moves (tabs.md,
        // NSH gaps 9).
        let order = watch_order(
            move || entries.with_untracked(|e| e.iter().map(|e| e.node).collect()),
            move |order| {
                entries.update(|e| {
                    let mut taken: Vec<Option<Entry>> = e.drain(..).map(Some).collect();
                    e.extend(order.iter().filter_map(|&i| taken[i].take()));
                })
            },
        );
        Overflow {
            entries,
            hidden,
            order: stored(order),
        }
    });
    provide_context(ListContext {
        variant: props.variant,
        size: props.size,
        radio,
        active,
        overflow,
    });
    let overflowed = move || overflow.is_some_and(|o| !o.hidden.with(Vec::is_empty));
    let line = move || props.variant.get() == TabsVariant::Line;
    let enclosed = move || props.variant.get() == TabsVariant::Enclosed;
    let metric = move || props.variant.get() == TabsVariant::Metric;
    let outline = move || props.variant.get() == TabsVariant::Outline;
    if let Some(c) = tabs {
        effect(move || {
            let on = enclosed();
            if c.enclosed.get_untracked() != on {
                c.enclosed.set(on);
            }
        });
    }
    // The look, on whichever `nsh/base` list it is.
    macro_rules! look {
        ($root:expr) => {{
            let root = $root;
            if is_terminal() {
                // `nsh/base`'s terminal look.
                return root.child(props.children).into_element();
            }
            root.flex_shrink_0()
                // `w-fit` (and `h-fit` beside vertical panels): as long as
                // its triggers where the root stretches its children, while a row's
                // `items-center` still centers it (an `align-self` would override
                // the row's alignment). The app's class goes over it.
                // A `metric` row is as wide as its parent: equal columns.
                .app_class(move || {
                    Some(SharedString::from(match (metric(), horizontal) {
                        (true, true) => "w-full",
                        // With tabs in a "More" menu: as wide as its
                        // parent (were it as wide as what it shows, its
                        // room would shrink with each tab it moves there).
                        (false, true) if overflowed() => "w-full",
                        (true, false) => "h-fit",
                        (false, true) => "w-fit",
                        (false, false) => "w-fit h-fit",
                    }))
                })
                .when(horizontal, |v| {
                    v.flex_row()
                        .items_center()
                        .justify_center()
                        .h(move || t.length(list_height_token(props.size.get())))
                })
                .when(!horizontal, |v| v.flex_col().items_stretch())
                // A `metric` list is as tall as its tabs, which stretch.
                .style_when(
                    move || metric() && horizontal,
                    |s| s.h(Length::Auto).items_stretch().justify_start(),
                )
                // Folder tabs and pills start at the start of their row.
                .style_when(move || enclosed() || outline(), |s| s.justify_start())
                .gap(move || list_gap(t, props.variant.get()))
                .p(move || list_padding(t, props.variant.get()))
                .rounded(move || {
                    if line() || enclosed() || outline() {
                        px(0.0)
                    } else if metric() {
                        t.length(TABS_METRIC_RADIUS)
                    } else {
                        t.length(TABS_LIST_RADIUS)
                    }
                })
                // A `metric` list's frame, its tabs' fills and bar inside
                // its corners.
                .border(move || {
                    if metric() {
                        t.length(BORDER_WIDTH)
                    } else {
                        px(0.0)
                    }
                })
                .border_color(move || t.color(TABS_METRIC_BORDER))
                .style_when(metric, |s| s.overflow_hidden())
                .bg(move || {
                    if line() || enclosed() || metric() || outline() {
                        AdaptiveColor::TRANSPARENT
                    } else {
                        t.color(TABS_LIST)
                    }
                })
                // Behind the triggers: drawn before them, the segmented
                // track's edge, and the line under the indicator, which
                // covers it at the selected tab. A metric list draws its
                // own frame, and its indicator sits over the dividers by
                // its z-index.
                .child(dynamic(move || {
                    (!line() && !enclosed() && !metric() && !outline()).then(|| list_edge(t))
                }))
                .child(dynamic(move || {
                    if enclosed() {
                        Some(baseline(t, horizontal, TABS_ENCLOSED_BORDER))
                    } else if line() {
                        Some(baseline(t, horizontal, TABS_LINE_BORDER))
                    } else {
                        None
                    }
                }))
                .child(indicator(t, active, props.variant, props.size, horizontal))
                .child(props.children)
                .child(
                    overflow.map(|o| more_menu(t, o, tabs, props.variant, props.size, more_width)),
                )
                // With a "More" menu, the app's class still on the list
                // itself: no wider than its parent, its triggers keeping
                // their widths.
                .when(menu, |v| {
                    v.style_when(
                        move || !metric(),
                        |s| {
                            // From its start: the first trigger's place is
                            // the inset of its room, and while tabs are in
                            // the menu the row starts at the start.
                            s.justify_start()
                                .flex_shrink(1.0)
                                .max_w(Length::Definite(relative(1.0)))
                                .min_w(px(0.0))
                        },
                    )
                    .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
                })
                .into_element()
        }};
    }
    if radio {
        look!(base_radio_group().accessibility_label(props.accessibility_label))
    } else {
        if role.is_some_and(|r| r != AccessibilityRole::Tablist) {
            #[cfg(debug_assertions)]
            log::warn!("a `TabsList` is a tab list or a radio group: its `role` is ignored");
        }
        look!(
            base_tabs()
                .orientation(Some(orientation))
                .accessibility_label(props.accessibility_label)
        )
    }
}

/// Which triggers stay in a row `room` wide (inside the list's padding),
/// by index: as many as fit from the start, `gap` apart; when not all fit,
/// with room for the "More" button (`more` wide) after them, and the
/// selected one (`selected`) kept in place of the last ones it needs room
/// for. Triggers not yet measured (0 wide) fit.
fn fitting(room: f32, widths: &[f32], gap: f32, more: f32, selected: Option<usize>) -> Vec<usize> {
    let all = (0..widths.len()).collect();
    let total: f32 = widths.iter().sum::<f32>() + gap * widths.len().saturating_sub(1) as f32;
    // Not laid out yet, or room for all.
    if room <= 0.0 || total <= room + 0.5 {
        return all;
    }
    let budget = room - more - gap;
    let cost = |shown: &[usize], w: f32| if shown.is_empty() { w } else { gap + w };
    let mut shown: Vec<usize> = Vec::new();
    let mut used = 0.0;
    for (i, &w) in widths.iter().enumerate() {
        let add = cost(&shown, w);
        if used + add > budget {
            break;
        }
        used += add;
        shown.push(i);
    }
    if let Some(sel) = selected
        && !shown.contains(&sel)
    {
        while !shown.is_empty() && used + cost(&shown, widths[sel]) > budget {
            let last = shown.pop().unwrap_or_default();
            used -= cost(&shown, widths[last]);
        }
        shown.push(sel);
    }
    shown
}

/// The "More" button at the end of a list's row, while tabs do not fit:
/// a trigger's look, "More" and a chevron, opening a menu of those tabs
/// (the selected one checked; it is in the row, so never there). Choosing
/// one selects it, which brings it into the row.
fn more_menu(
    t: crate::theme::Theme,
    o: Overflow,
    tabs: Option<TabsContext>,
    variant: Prop<TabsVariant>,
    size: Prop<Size>,
    more_width: Signal<f32>,
) -> impl IntoElement {
    let any = computed(move || !o.hidden.with(Vec::is_empty));
    dynamic(move || {
        any.get().then(|| {
            let font_size = move || t.length(font_size_token(size.get()));
            // A trigger's height (as `TabsTrigger`'s): the list's, inside
            // its padding.
            let height = move || {
                t.length(list_height_token(size.get())) - list_padding(t, variant.get()) * 2.0
            };
            // In an `outline` list: an unselected pill, framed and filled
            // under the pointer as one.
            let outline = move || variant.get() == TabsVariant::Outline;
            let trigger = view()
                .role(AccessibilityRole::Button)
                .label(move || labels::text(Label::MoreTabs))
                .flex_row()
                .flex_none()
                .items_center()
                .gap(move || content_gap(t, size.get()))
                .h(height)
                .px(move || trigger_padding_x(t, variant.get(), size.get()))
                .rounded(move || trigger_radius(t, variant.get()).clamp(px(0.0), height() / 2.0))
                .border(move || {
                    if outline() {
                        t.length(BORDER_WIDTH)
                    } else {
                        px(0.0)
                    }
                })
                .border_color(move || t.color(TABS_OUTLINE_BORDER))
                .app_class(move || {
                    outline().then(|| {
                        let fill = t.color(TABS_OUTLINE_HOVER);
                        Classes::new()
                            .color("hover", "bg", fill)
                            .color("active", "bg", fill)
                            .build()
                    })
                })
                .text_color(move || t.color(TABS_TRIGGER_FOREGROUND))
                .hover(move |s| s.text_color(move || t.color(TABS_TRIGGER_HOVER_FOREGROUND)))
                .focus_visible(move |s| {
                    focus_ring(
                        s,
                        t,
                        move || t.color(TABS_TRIGGER_RING),
                        Some(TABS_TRIGGER_BORDER_FOCUS),
                    )
                })
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 0.0 {
                        more_width.set(b.size.width.0);
                    }
                })
                .child(
                    text(move || labels::text(Label::MoreTabs))
                        .text_size(font_size)
                        .line_height(move || line_height(font_size()))
                        .font_weight(font_weight(t, TABS_TRIGGER_FONT_WEIGHT))
                        .whitespace_nowrap(),
                )
                .child(icon_view(
                    t,
                    || IconName::ChevronDown,
                    move || t.length(icon_size_token(size.get())),
                ));
            dropdown_menu().trigger(trigger).align(Align::End).child(
                dropdown_menu_radio_group()
                    .value(move || tabs.and_then(|c| c.value.get()))
                    .on_change(move |value: &SharedString| {
                        if let Some(c) = tabs {
                            c.select(value.clone());
                        }
                    })
                    .child(dynamic(move || {
                        let hidden = o.hidden.get();
                        o.entries.with(|e| {
                            e.iter()
                                .filter(|e| hidden.contains(&e.id))
                                .map(|e| {
                                    let e = *e;
                                    dropdown_menu_radio_item()
                                        .value(move || e.value.get())
                                        .disabled(e.disabled)
                                        .child(text(move || e.label.get()))
                                        .into_element()
                                })
                                .collect::<Vec<_>>()
                        })
                    })),
            )
        })
    })
}

/// The space between a list's triggers: `line` and `outline` tabs stand
/// apart, the others touch.
fn list_gap(t: crate::theme::Theme, variant: TabsVariant) -> Points {
    match variant {
        TabsVariant::Line => t.length(TABS_LINE_GAP),
        TabsVariant::Outline => t.length(TABS_OUTLINE_GAP),
        _ => px(0.0),
    }
}

/// A trigger's corner radius, before it is drawn at no more than half its
/// height: a pill in an `outline` list, else concentric with the list's.
fn trigger_radius(t: crate::theme::Theme, variant: TabsVariant) -> Points {
    if variant == TabsVariant::Outline {
        t.length(TABS_OUTLINE_RADIUS)
    } else {
        t.length(TABS_TRIGGER_RADIUS)
    }
}

/// A trigger's horizontal padding: an `outline` pill's grows with its
/// size, its round ends taking more of it.
fn trigger_padding_x(t: crate::theme::Theme, variant: TabsVariant, size: Size) -> Points {
    if variant == TabsVariant::Outline {
        t.length(size.pick(
            TABS_OUTLINE_PADDING_X_XS,
            TABS_OUTLINE_PADDING_X_SM,
            TABS_OUTLINE_PADDING_X_MD,
            TABS_OUTLINE_PADDING_X_LG,
        ))
    } else {
        t.length(TABS_TRIGGER_PADDING_X)
    }
}

/// The space between a list's edge and its triggers: none in an
/// `enclosed` list, whose tabs stand on its line, nor in an `outline` one,
/// which draws no track for it to show and whose pills would only be
/// shorter for it.
fn list_padding(t: crate::theme::Theme, variant: TabsVariant) -> Points {
    if matches!(
        variant,
        TabsVariant::Enclosed | TabsVariant::Metric | TabsVariant::Outline
    ) {
        px(0.0)
    } else {
        t.length(TABS_LIST_PADDING)
    }
}

/// A segmented list's edge, `tabs-list-border`: a `border-width` frame
/// inside the list with its corners, over its fill and under its triggers,
/// taking no room (an inset ring). Hidden from screen readers.
fn list_edge(t: crate::theme::Theme) -> View {
    view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .rounded(move || t.length(TABS_LIST_RADIUS))
        .border(move || t.length(BORDER_WIDTH))
        .border_color(move || t.color(TABS_LIST_BORDER))
}

/// An `enclosed` or `line` list's line along its panel side (under a row,
/// at the end of a column), in `color`, hidden from screen readers.
fn baseline(t: crate::theme::Theme, horizontal: bool, color: Token<kind::Color>) -> View {
    let line = view()
        .absolute()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .bg(move || t.color(color));
    if horizontal {
        line.left(px(0.0))
            .right(px(0.0))
            .bottom(px(0.0))
            .h(move || t.length(BORDER_WIDTH))
    } else {
        line.top(px(0.0))
            .bottom(px(0.0))
            .right(px(0.0))
            .w(move || t.length(BORDER_WIDTH))
    }
}

/// The selection mark spans the whole trigger along the list's axis.
/// The native layout tracks that trigger and moves the mark with a
/// spring, or immediately with reduced motion. Only the `metric` bar
/// sits above the triggers. The other variants paint behind them.
/// No selection hides the mark. A disabled selection dims it.
fn indicator(
    t: crate::theme::Theme,
    active: Signal<Option<ActiveTab>>,
    variant: Prop<TabsVariant>,
    size: Prop<Size>,
    horizontal: bool,
) -> View {
    let line = move || variant.get() == TabsVariant::Line;
    let enclosed = move || variant.get() == TabsVariant::Enclosed;
    let metric = move || variant.get() == TabsVariant::Metric;
    let outline = move || variant.get() == TabsVariant::Outline;
    let underline = move || (line() || metric()) && horizontal;
    let raised = move || variant.get() == TabsVariant::Default;
    let padding = move || list_padding(t, variant.get());
    // The trigger's height (as `TabsTrigger`'s): the segment's corners are
    // the trigger's.
    let height = move || t.length(list_height_token(size.get())) - padding() * 2.0;
    let corner = move || trigger_radius(t, variant.get()).clamp(px(0.0), height() / 2.0);
    let indicator = view()
        .absolute()
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
        .follow(move || active.with(|a| a.as_ref().map(|a| a.target)))
        .follow_transition(move || (!reduce_motion()).then_some(indicator_motion()))
        .style_when(move || active.with(Option::is_none), |s| s.hidden());
    // Across the list: inside its padding (a segment), or on its bottom
    // edge (an underline).
    let indicator = if horizontal {
        indicator
            .top(move || {
                if underline() {
                    Length::Auto
                } else {
                    padding().into()
                }
            })
            .bottom(move || if underline() { px(0.0) } else { padding() })
            .h(move || {
                if metric() {
                    t.length(TABS_METRIC_INDICATOR_WIDTH).into()
                } else if underline() {
                    t.length(TABS_LINE_INDICATOR_WIDTH).into()
                } else {
                    Length::Auto
                }
            })
    } else {
        // A `metric` column's bar stands at its start edge.
        indicator
            .left(padding)
            .right(move || {
                if metric() {
                    Length::Auto
                } else {
                    padding().into()
                }
            })
            .style_when(metric, move |s| {
                s.w(move || t.length(TABS_METRIC_INDICATOR_WIDTH))
            })
    };
    let indicator = indicator
        // The metric bar follows the whole trigger, above its divider.
        .style_when(metric, |s| s.z_index(1))
        .rounded(move || {
            if underline() || metric() {
                px(0.0)
            } else {
                corner()
            }
        })
        .border(move || {
            if raised() || enclosed() || outline() {
                t.length(BORDER_WIDTH)
            } else {
                px(0.0)
            }
        })
        // A folder tab has no corners and no edge on its panel side, where
        // it covers the list's line.
        .style_when(enclosed, move |s| {
            if horizontal {
                s.rounded_b(px(0.0)).border_b(px(0.0))
            } else {
                s.rounded_r(px(0.0)).border_r(px(0.0))
            }
        })
        .border_color(move || {
            if raised() {
                t.color(TABS_TRIGGER_SELECTED_BORDER)
            } else if enclosed() {
                t.color(TABS_ENCLOSED_BORDER)
            } else if outline() {
                t.color(TABS_OUTLINE_SELECTED_BORDER)
            } else {
                AdaptiveColor::TRANSPARENT
            }
        })
        .bg(move || {
            if metric() {
                t.color(TABS_METRIC_INDICATOR)
            } else if underline() {
                t.color(TABS_LINE_INDICATOR)
            } else if line() {
                t.color(TABS_LINE_SELECTED)
            } else if enclosed() {
                t.color(TABS_ENCLOSED_SELECTED)
            } else if outline() {
                // A frame only: the selected pill has no fill.
                AdaptiveColor::TRANSPARENT
            } else {
                t.color(TABS_TRIGGER_SELECTED)
            }
        })
        .inline_style(move || {
            let level = if raised() {
                shadow::level(t.number(TABS_TRIGGER_SELECTED_SHADOW))
            } else {
                0
            };
            shadow::shadow(t, level)
        })
        .opacity(move || {
            if active.with(|a| a.as_ref().is_some_and(|a| a.disabled.get())) {
                t.number(OPACITY_DISABLED)
            } else {
                1.0
            }
        });
    motion::transition_all(indicator, t)
}

/// The props of [`TabsTrigger`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsTriggerProps {
    /// Its value, unique in its `Tabs`: it is selected while it is the
    /// `Tabs`' value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// An icon before the label.
    pub icon: Prop<Option<IconName>>,
    /// A count or figure for the tab ("12", "1.2k", "$3,400"): muted after
    /// the label, or in a `metric` list large under it.
    pub count: Prop<Option<SharedString>>,
    /// Tailwind classes of the count part.
    pub count_class: Prop<Option<SharedString>>,
    /// The inline style of the count part.
    #[prop(default)]
    pub count_style: Prop<TextPartStyle>,
    /// No presses, passed over by the arrows, at half opacity.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// What screen readers say, when the children have no text (an
    /// icon-only tab).
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its label as text, which a list's "More" menu shows for it when it
    /// does not fit (`overflow="menu"`): the menu cannot show the
    /// children. Left out, its `accessibilityLabel`, else its `value`.
    pub text_value: Prop<Option<SharedString>>,
    /// More about the tab, read after its name. A closable tab (with a
    /// `TabsClose`) says "Press Delete to close" when it is left out.
    pub accessibility_description: Prop<Option<SharedString>>,
    /// How far outside its bounds presses still count (none by default:
    /// the triggers of a list touch).
    #[prop(default)]
    pub hit_slop: Prop<EdgeInsets>,
    /// Tailwind classes of the label: the part each string child sits in
    /// (its text takes the label's text classes).
    pub label_class: Prop<Option<SharedString>>,
    /// The inline style of the label part.
    #[prop(default)]
    pub label_style: Prop<TextPartStyle>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
    /// Its label: a string, or anything else.
    pub children: Prop<Children>,
}

/// The events of a [`TabsTrigger`]. Selecting is the root's `onChange`.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TabsTriggerEvent {
    /// It was pressed (never while `disabled`), selected already or not:
    /// after the root's `onChange`, if the press selected it; not when the
    /// arrows reach it. Where, with which modifier keys, how many clicks
    /// and by which pointer (`null` from the keyboard).
    #[args(event)]
    Press(PressEvent),
    /// It took the keyboard focus (Tab, or an arrow in its list).
    Focus,
    /// It lost the keyboard focus.
    Blur,
    /// The user asked to close it: its `TabsClose` was pressed, the middle
    /// mouse button was released over it, or Delete or Backspace while it
    /// has the keyboard focus (with a `TabsClose` in it, and not while
    /// `disabled`). The app removes the tab, and
    /// selects another if it was the selected one.
    Close,
}

/// What a `TabsTrigger` gives what is inside it: a `TabsClose` registers
/// itself, which makes the tab closable, and reports its press.
#[derive(Clone, Copy)]
struct TriggerContext {
    /// The `TabsClose`s in it.
    closers: Signal<u32>,
    disabled: Prop<bool>,
    size: Memo<Size>,
    cx: Scope<TabsTriggerEvent>,
}

/// One tab of a [`TabsList`]: a press (or the arrows reaching it) selects
/// it. The selected one is raised on the list (`default`) or underlined
/// (`line`). Outside a `Tabs` it is never selected.
#[component]
pub fn TabsTrigger(props: TabsTriggerProps, cx: Scope<TabsTriggerEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    let tabs = use_context::<TabsContext>();
    let list = use_context::<ListContext>();
    if tabs.is_none() {
        #[cfg(debug_assertions)]
        log::warn!("a `TabsTrigger` is outside a `Tabs`: it is never selected");
    }
    let horizontal = tabs.is_none_or(|c| c.orientation == Axis::Horizontal);
    let size = move || list.map(|l| l.size.get()).unwrap_or_default();
    let variant = move || list.map(|l| l.variant.get()).unwrap_or_default();
    let line = move || variant() == TabsVariant::Line;
    let enclosed = move || variant() == TabsVariant::Enclosed;
    let metric = move || variant() == TabsVariant::Metric;
    let outline = move || variant() == TabsVariant::Outline;
    let selected =
        move || tabs.is_some_and(|c| c.value.with(|v| v.as_ref() == Some(&props.value.get())));
    let disabled = move || props.disabled.get();
    // The list's height inside its padding: the band around the selected
    // trigger is as wide above and below as at the ends, so its corners are
    // concentric with the list's.
    let height = move || t.length(list_height_token(size())) - list_padding(t, variant()) * 2.0;
    let font_size = move || t.length(font_size_token(size()));
    let icon_side = move || t.length(icon_size_token(size()));
    // A vertical `line` list marks the selected trigger with a fill (the
    // list's indicator), whose text is a selected tab's.
    let filled = move || selected() && line() && !horizontal;
    let foreground = move || {
        if metric() {
            if selected() {
                t.color(TABS_METRIC_SELECTED_FOREGROUND)
            } else {
                t.color(TABS_METRIC_FOREGROUND)
            }
        } else if filled() {
            t.color(TABS_LINE_SELECTED_FOREGROUND)
        } else if outline() && selected() {
            t.color(TABS_OUTLINE_SELECTED_FOREGROUND)
        } else if selected() {
            t.color(TABS_TRIGGER_SELECTED_FOREGROUND)
        } else {
            t.color(TABS_TRIGGER_FOREGROUND)
        }
    };
    // Under the pointer or held: an unselected enabled tab's text darkens.
    let lit = move || {
        if disabled() || selected() || metric() {
            foreground()
        } else {
            t.color(TABS_TRIGGER_HOVER_FOREGROUND)
        }
    };
    provide_icon_size(size);
    // A `TabsClose` inside makes it closable.
    let closers = signal(0u32);
    provide_context(TriggerContext {
        closers,
        disabled: props.disabled,
        size: computed(size),
        cx,
    });
    let closable = move || closers.get() > 0;

    // The list's indicator follows the selected trigger: this one while it
    // is selected.
    let target = element_ref();
    // Delete and Backspace on the focused closable tab close it, as
    // WAI-ARIA's tabs pattern says: the keyboard's way to its `TabsClose`,
    // which is no stop of Tab.
    let focused = signal(false);
    // Also kept outside the reactive graph, for the cleanup, which runs
    // after the trigger's signals are gone.
    let has_focus = Rc::new(Cell::new(false));
    target.on_focus_in({
        let has_focus = has_focus.clone();
        move || {
            has_focus.set(true);
            focused.set(true);
            // An arrow moving the focus to a tab out of a scroll view's
            // sight (a long list in a horizontal scroll view) scrolls it
            // into view, as Tab does: not every platform does it for the
            // focus `nsh/base`'s roving moves. Nearest: a tab that shows
            // already stays where it is.
            target.reveal(
                RevealOptions::default()
                    .vertical(ScrollAlignment::Nearest)
                    .horizontal(ScrollAlignment::Nearest),
            );
        }
    });
    target.on_focus_out({
        let has_focus = has_focus.clone();
        move || {
            has_focus.set(false);
            focused.set(false);
        }
    });
    effect(move || {
        if !focused.get() || !closable() || props.disabled.get() {
            return;
        }
        for key in ["backspace", "delete"] {
            on_key_with(
                key,
                KeyOptions {
                    when: When::NotEditing,
                    repeat: false,
                    for_focus: true,
                    ..Default::default()
                },
                move |_| cx.emit(TabsTriggerEvent::Close),
            );
        }
    });
    let description = move || {
        props
            .accessibility_description
            .get()
            .or_else(|| closable().then(|| labels::text(Label::CloseTabHint)))
    };
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    // In a list with a "More" menu: listed with its width, out of the row
    // (and out of the arrows' reach) while it does not fit.
    let overflow = list.and_then(|l| l.overflow);
    let width = signal(0.0f32);
    let start = signal(0.0f32);
    if let Some(o) = overflow {
        let label = computed(move || {
            props
                .text_value
                .get()
                .or_else(|| props.accessibility_label.get())
                .unwrap_or_else(|| props.value.get())
        });
        o.entries.update(|e| {
            e.push(Entry {
                id,
                value: props.value,
                label,
                disabled: props.disabled,
                width,
                start,
                node: target,
            })
        });
        o.order.with(|w| w.invalidate());
        // The list may go first (as for `active` below).
        cleanup(move || {
            if let Some(mut e) = untracked(|| o.entries.try_get()) {
                e.retain(|e| e.id != id);
                o.entries.try_set(e);
            }
        });
    }
    let hidden = move || overflow.is_some_and(|o| o.hidden.with(|h| h.contains(&id)));
    let unreachable = move || props.disabled.get() || hidden();
    if let Some(l) = list {
        let mine = move || {
            l.active
                .with_untracked(|a| a.as_ref().is_some_and(|a| a.id == id))
        };
        effect(move || {
            if selected() {
                l.active.set(Some(ActiveTab {
                    id,
                    target,
                    disabled: props.disabled,
                }));
            } else if mine() {
                l.active.set(None);
            }
        });
        // The list may go first: a strip taken down whole (its triggers
        // made by an `each` in it) disposes its state before their cleanups.
        cleanup(move || {
            if untracked(|| l.active.try_get())
                .flatten()
                .is_some_and(|a| a.id == id)
            {
                l.active.try_set(None);
            }
            // Taken away with the keyboard focus (closed by Delete, or the
            // app removing it): the focus goes on to the tab selected once
            // the update has rendered, the one the app chose in `onClose`
            // (the list's one stop), so the keyboard stays in the list and
            // Delete again closes that one.
            if has_focus.get() {
                after_render(move || {
                    if let Some(next) = l.active.try_get().flatten()
                        && next.id != id
                    {
                        next.target.focus();
                    }
                });
            }
        });
    }

    let select = move || {
        if let Some(c) = tabs
            && !props.disabled.get_untracked()
        {
            c.select(props.value.get_untracked());
        }
    };
    // A press (not the arrows) reaches `onPress`, with its data, after the
    // selection (`foundation::press`).
    let reports = Reports::new(
        move |e| cx.emit(TabsTriggerEvent::Press(e)),
        move |focused| {
            cx.emit(if focused {
                TabsTriggerEvent::Focus
            } else {
                TabsTriggerEvent::Blur
            })
        },
    );
    // The look, on whichever `nsh/base` control the trigger is.
    macro_rules! look {
        ($root:expr) => {{
            let root = reports.listen($root, move || props.disabled.get_untracked());
            if is_terminal() {
                return root
                    .children_each(props.children, |child, _| text("").child(child))
                    .child(dynamic(move || {
                        props.count.get().map(|n| text(format!(" {n}")))
                    }))
                    .into_element();
            }
            let root = root
                .element_ref(&target)
                .flex_row()
                .items_center()
                .when(horizontal, |v| v.justify_center())
                .when(!horizontal, |v| v.justify_start())
                // Only metric columns divide the row from a zero basis.
                // Folder tabs and pills keep their width. Other rows grow
                // from content because NSH has no automatic content minimum.
                .style_when(
                    move || horizontal && !metric() && !enclosed() && !outline(),
                    |s| s.flex_auto(),
                )
                .style_when(
                    move || horizontal && (enclosed() || outline()),
                    |s| s.flex_none(),
                )
                .style_when(
                    move || horizontal && metric(),
                    |s| s.flex_1().min_w(px(0.0)),
                )
                .gap(move || {
                    if metric() {
                        t.length(TABS_METRIC_GAP)
                    } else {
                        content_gap(t, size())
                    }
                })
                .h(height)
                .px(move || trigger_padding_x(t, variant(), size()))
                .rounded(move || trigger_radius(t, variant()).clamp(px(0.0), height() / 2.0))
                // The focus edge occupies part of the inset on all four
                // sides, including the last column without a divider.
                .style_when(metric, move |s| {
                    s.flex_col()
                        .items_stretch()
                        .justify_start()
                        .h(Length::Auto)
                        .px(move || {
                            (t.length(TABS_METRIC_PADDING_X) - t.length(BORDER_WIDTH)).max(px(0.0))
                        })
                        .py(move || {
                            (t.length(TABS_METRIC_PADDING_Y) - t.length(BORDER_WIDTH)).max(px(0.0))
                        })
                        .rounded(px(0.0))
                        .ring_inset()
                })
                // A folder tab's corners (and focus ring) are square on
                // its panel side.
                .style_when(enclosed, move |s| {
                    if horizontal {
                        s.rounded_b(px(0.0))
                    } else {
                        s.rounded_r(px(0.0))
                    }
                })
                // Reserve the focus border on every tab. Its trailing
                // edge doubles as a divider between metrics.
                .border(move || t.length(BORDER_WIDTH))
                .app_class(move || {
                    // An unselected pill is framed; the selected one's frame
                    // is the list's indicator behind it.
                    let mut c = if outline() && !selected() {
                        Classes::new().color("", "border", t.color(TABS_OUTLINE_BORDER))
                    } else {
                        Classes::new().push("border-transparent")
                    };
                    if outline() && !disabled() && !selected() {
                        let fill = t.color(TABS_OUTLINE_HOVER);
                        c = c.color("hover", "bg", fill).color("active", "bg", fill);
                    }
                    if metric() {
                        let side = if horizontal { "border-e" } else { "border-b" };
                        c = c.color("", side, t.color(TABS_METRIC_BORDER)).color(
                            "last",
                            side,
                            AdaptiveColor::TRANSPARENT,
                        );
                        if !disabled() && !selected() {
                            let fill = t.color(TABS_METRIC_HOVER);
                            c = c.color("hover", "bg", fill).color("active", "bg", fill);
                        }
                    }
                    Some(c.build())
                })
                .text_color(foreground)
                .text_size(font_size)
                .line_height(move || line_height(font_size()))
                .font_weight(font_weight(t, TABS_TRIGGER_FONT_WEIGHT))
                .style_when(selected, move |s| {
                    s.font_weight(font_weight(t, TABS_TRIGGER_SELECTED_FONT_WEIGHT))
                })
                .whitespace_nowrap()
                .hover(move |s| s.text_color(lit))
                // Held: the hover's text (a touch screen's only feedback
                // between the press and its release, which selects). No
                // sink: the indicator behind the selected tab would not
                // sink with it.
                .active(move |s| s.text_color(lit))
                .focus_visible(move |s| {
                    focus_ring(
                        s,
                        t,
                        move || t.color(TABS_TRIGGER_RING),
                        Some(TABS_TRIGGER_BORDER_FOCUS),
                    )
                })
                .disabled_style(move |s| s.opacity(move || t.number(OPACITY_DISABLED)))
                .style_when(hidden, |s| s.hidden())
                // In a list with a "More" menu, which is no wider than its
                // parent and as wide while tabs are in the menu: its own
                // width, neither grown nor shrunk, measured to choose what
                // fits (a `metric` list's columns share the width).
                .style_when(
                    move || {
                        overflow.is_some()
                            && list.is_some_and(|l| l.variant.get() != TabsVariant::Metric)
                    },
                    |s| s.flex_grow(0.0).flex_shrink_0(),
                )
                .on_layout(move |b: &Bounds<Points>| {
                    if b.size.width.0 > 0.0 {
                        width.set(b.size.width.0);
                        start.set(b.origin.x.0);
                    }
                });
            let root = motion::transition_all(root, t)
                .cursor(Cursor::Default)
                // The middle button closes a closable tab, as a browser's
                // and an editor's tabs do (desktops; not while disabled).
                .on_mouse_up(move |e: &MouseEvent| {
                    if e.button == Some(MouseButton::Middle)
                        && closable()
                        && !props.disabled.get_untracked()
                    {
                        cx.emit(TabsTriggerEvent::Close);
                    }
                });

            // Keep the icon and children together even in a narrow
            // metric column. A separate count never relies on wrapping.
            let label = view()
                .flex_row()
                .items_center()
                .gap(move || content_gap(t, size()))
                .child(dynamic(move || {
                    props.icon.get().map(|name| {
                        icon_view(t, move || name, icon_side)
                            .app_class(props.icon_class)
                            .inline_style(move || props.icon_style.get())
                    })
                }))
                .children_each(props.children, move |child, _| {
                    label_or_as_is(child, || {
                        text("")
                            .style_when(metric, |s| s.flex_shrink(1.0).min_w(px(0.0)).truncate())
                            .app_class(props.label_class)
                            .inline_style(move || Style::from(props.label_style.get()))
                    })
                });
            root.child(label)
                .child(dynamic(move || {
                    props.count.get().map(|count| {
                        let size = move || {
                            if metric() {
                                t.length(TABS_METRIC_COUNT_FONT_SIZE)
                            } else {
                                font_size()
                            }
                        };
                        text(count)
                            .font_weight(medium(t))
                            .style_when(metric, move |s| s.font_weight(semibold(t)))
                            .app_class(move || {
                                let color = if metric() && selected() {
                                    TABS_METRIC_SELECTED_FOREGROUND
                                } else if metric() {
                                    TABS_METRIC_COUNT_FOREGROUND
                                } else {
                                    TABS_COUNT_FOREGROUND
                                };
                                Some(
                                    Classes::new()
                                        .push("tabular-nums")
                                        .push_if(metric(), "truncate")
                                        .length("", "text", size())
                                        .length("", "leading", line_height(size()))
                                        .color("", "text", t.color(color))
                                        .then(props.count_class.get()),
                                )
                            })
                            .inline_style(move || Style::from(props.count_style.get()))
                    })
                }))
                .into_element()
        }};
    }
    if list.is_some_and(|l| l.radio) {
        // One of a set for screen readers: `nsh/base`'s radio, which asks
        // to be checked on a press and when an arrow reaches it.
        look!(
            base_radio()
                .checked(selected)
                .disabled(unreachable)
                .accessibility_label(props.accessibility_label)
                .hit_slop(props.hit_slop)
                .on_change(move |_: &bool| select())
        )
    } else {
        look!(
            base_tab()
                .selected(selected)
                .disabled(unreachable)
                .accessibility_label(props.accessibility_label)
                .accessibility_description(description)
                .hit_slop(props.hit_slop)
                .on_press(select)
        )
    }
}

/// The props of [`TabsClose`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsCloseProps {
    /// What screen readers call it ("Close", translatable), when the tab's
    /// name should be in it ("Close Report.pdf").
    pub accessibility_label: Prop<Option<SharedString>>,
    /// How far outside its bounds presses still count, closing the tab
    /// (none by default: around it, a press selects the tab). The look
    /// keeps its size.
    #[prop(default)]
    pub hit_slop: Prop<EdgeInsets>,
    /// Tailwind classes of the icon.
    pub icon_class: Prop<Option<SharedString>>,
    /// The inline style of the icon.
    #[prop(default)]
    pub icon_style: Prop<Style>,
}

/// The "×" of a closable tab, in its `TabsTrigger`: being there makes the
/// tab closable (Delete and Backspace close it too), and a press on it
/// reports the trigger's `onClose` without selecting the tab. No stop of
/// Tab (the keys close the focused tab); a button for screen readers.
#[component]
pub fn TabsClose(props: TabsCloseProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let trigger = use_context::<TriggerContext>();
    if trigger.is_none() {
        #[cfg(debug_assertions)]
        log::warn!("a `TabsClose` is outside a `TabsTrigger`: it closes nothing");
    }
    if let Some(tr) = trigger {
        tr.closers.update(|n| *n += 1);
        cleanup(move || {
            if let Some(n) = untracked(|| tr.closers.try_get()) {
                tr.closers.try_set(n.saturating_sub(1));
            }
        });
    }
    let size = move || trigger.map_or(Size::Md, |tr| tr.size.get());
    let disabled = move || trigger.is_some_and(|tr| tr.disabled.get());
    let fill = move || {
        if disabled() {
            AdaptiveColor::TRANSPARENT
        } else {
            t.color(TABS_CLOSE_HOVER)
        }
    };
    // As tall as the trigger's icon, its "×" a size smaller.
    let side = move || t.length(icon_size_token(size()));
    let glyph = move || {
        t.length(icon_size_token(size().pick(
            Size::Xs,
            Size::Xs,
            Size::Sm,
            Size::Sm,
        )))
    };
    let el = view()
        .role(AccessibilityRole::Button)
        .optional_label(move || {
            Some(
                props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| labels::text(Label::Close)),
            )
        })
        .accessibility_state(move || AccessibilityState {
            disabled: disabled(),
            ..AccessibilityState::default()
        })
        .focusable(false)
        .hit_slop(props.hit_slop)
        .on_press(move || {
            if let Some(tr) = trigger
                && !tr.disabled.get_untracked()
            {
                tr.cx.emit(TabsTriggerEvent::Close);
            }
        })
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(side)
        .rounded(move || t.length(TABS_CLOSE_RADIUS))
        .hover(move |s| s.bg(fill))
        // Held: the hover's fill (a touch screen's only feedback) and a
        // small control's sink.
        .active(move |s| press_by(s.bg(fill), t, SCALE_ACTIVE_SM, disabled))
        .cursor(Cursor::Default)
        .child(
            icon_view(t, || IconName::X, glyph)
                .app_class(props.icon_class)
                .inline_style(move || props.icon_style.get()),
        );
    motion::transition_all(el, t)
}

/// The props of [`TabsContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TabsContentProps {
    /// The value of the tab it belongs to.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// What screen readers call the panel, when its first heading does not
    /// name it.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Its content: made while its tab is selected, released otherwise.
    pub children: Prop<Children>,
}

/// The panel of one tab of a [`Tabs`]: shown, and its content made, while
/// that tab is selected. A stop of Tab after its list, its focus ring
/// inside its edge.
#[component]
pub fn TabsContent(props: TabsContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tabs = use_context::<TabsContext>();
    if tabs.is_none() {
        #[cfg(debug_assertions)]
        log::warn!("a `TabsContent` is outside a `Tabs`: it is never shown");
    }
    let selected = computed(move || {
        tabs.is_some_and(|c| c.value.with(|v| v.as_ref() == Some(&props.value.get())))
    });
    // Beside a radio group it is no tab's panel.
    let radio = move || tabs.is_some_and(|c| c.radio.get());
    let t = theme();
    view()
        // A stop of Tab after the list, as WAI-ARIA's tabs pattern has it: a
        // panel with nothing focusable in it (text, a chart) is still
        // reached, and read, from the keyboard. Its ring is the `ring` view
        // below.
        .focusable(move || !radio())
        .app_class(Some(SharedString::from(PANEL_GROUP)))
        .role(move || {
            if radio() {
                AccessibilityRole::None
            } else {
                AccessibilityRole::TabPanel
            }
        })
        .optional_label(props.accessibility_label)
        .flex_1()
        .flex_col()
        .style_when(move || !selected.get(), |s| s.hidden())
        .child(dynamic(move || selected.get().then_some(props.children)))
        .child(panel_ring(t))
}

/// The group a panel names for its ring.
const PANEL_GROUP: &str = "group/nlb-tabs-content";

/// A panel's focus ring: a view over the panel's content, inside its edge,
/// drawn while the panel has the keyboard's focus. Over the content, not a
/// ring of the panel's own: a ring outside a panel that fills what holds it
/// is clipped there (a card, a scroll view) and crosses an `enclosed` tab
/// above it, and an inset one is covered by the content (a card filling the
/// panel). With a pointer a `ring-width` band of the ring's color, on a
/// touch screen a `border-width` line of `ring` (the edge a control there
/// turns `ring`). Last of the panel's children, taking no layout, no
/// presses and nothing for screen readers.
fn panel_ring(t: crate::theme::Theme) -> View {
    let variant = "group-focus-visible/nlb-tabs-content";
    view()
        .absolute()
        .inset(px(0.0))
        .pointer_events(PointerEvents::None)
        .accessible(false)
        .accessibility_elements_hidden(true)
        .app_class(move || {
            let c = Classes::new().push("border-solid");
            Some(if pointer() {
                c.length(variant, "border", t.length(RING_WIDTH))
                    .color(
                        variant,
                        "border",
                        t.color(RING).opacity(t.number(RING_OPACITY)),
                    )
                    .build()
            } else {
                c.length(variant, "border", t.length(BORDER_WIDTH))
                    .color(variant, "border", t.color(RING))
                    .build()
            })
        })
}

/// The list height token of `size`.
pub fn list_height_token(size: Size) -> Token<kind::Length> {
    size.pick(
        TABS_LIST_HEIGHT_XS,
        TABS_LIST_HEIGHT_SM,
        TABS_LIST_HEIGHT_MD,
        TABS_LIST_HEIGHT_LG,
    )
}
