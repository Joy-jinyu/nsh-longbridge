//! `Tabs` in a headless engine: presses and the arrow keys selecting tabs
//! and reporting values, controlled and uncontrolled, the selected panel
//! alone made, disabled tabs, what screen readers get, pointer and touch
//! sizes, the variants' looks (the selected segment concentric in the
//! list, a `line` tab underlined in a row and filled in a column, `outline`
//! pills framed, the selected one in the primary color), the
//! indicator travelling to the selected tab, a scope's tokens reaching
//! them, a trigger's own presses and focus, the focus kept in the list as
//! the focused tab closes, a refused value not kept, a held "×" and a held
//! tab, the middle button closing, the indicator placed at once where it
//! first shows, a tab the arrows reach scrolled into view, and a panel as
//! a stop of Tab with its ring.

mod common;

use std::time::Duration;

use common::{bounds, css, fill, length, light, radius, size, start, start_styled};
use nsh_core::{
    Checked, EventKind, EventPayload, MountItem, MouseButton, MouseEvent, NodeId,
    geometry::{Axis, Bounds, point},
    prelude::*,
    tailwind::state,
};
use nsh_longbridge::{
    IconName, PressEvent, ScopeTokens, Size, TabsListOverflow, TabsVariant,
    components::tabs::{
        TABS_CLOSE_HOVER, TABS_COUNT_FOREGROUND, TABS_ENCLOSED_BORDER, TABS_ENCLOSED_SELECTED,
        TABS_LINE_BORDER, TABS_LINE_GAP, TABS_LINE_INDICATOR, TABS_LINE_INDICATOR_WIDTH,
        TABS_LINE_SELECTED, TABS_LIST, TABS_LIST_BORDER, TABS_LIST_PADDING, TABS_LIST_RADIUS,
        TABS_METRIC_BORDER, TABS_METRIC_COUNT_FOREGROUND, TABS_METRIC_FOREGROUND,
        TABS_METRIC_INDICATOR, TABS_METRIC_SELECTED_FOREGROUND, TABS_OUTLINE_BORDER,
        TABS_OUTLINE_GAP, TABS_OUTLINE_HOVER, TABS_OUTLINE_PADDING_X_MD,
        TABS_OUTLINE_SELECTED_BORDER, TABS_OUTLINE_SELECTED_FOREGROUND, TABS_TRIGGER_FOREGROUND,
        TABS_TRIGGER_HOVER_FOREGROUND, TABS_TRIGGER_SELECTED,
    },
    icon, tabs, tabs_close, tabs_content, tabs_list, tabs_trigger, theme_scope,
};
use nsh_testing::Headless;

/// Controlled tabs (the last one disabled) with a change counter, and
/// uncontrolled ones.
#[component]
fn Settings() -> impl IntoElement {
    let tab = signal(SharedString::from("account"));
    let changes = signal(0u32);
    view()
        .items_start()
        .child(
            tabs()
                .value(move || Some(tab.get()))
                .on_change(move |value: &SharedString| {
                    changes.update(|n| *n += 1);
                    tab.set(value.clone());
                })
                .child(
                    tabs_list()
                        .accessibility_label("Settings")
                        .child(tabs_trigger().value("account").child("Account"))
                        .child(tabs_trigger().value("password").child("Password"))
                        .child(
                            tabs_trigger()
                                .value("billing")
                                .disabled(true)
                                .child("Billing"),
                        ),
                )
                .child(tabs_content().value("account").child("Account panel"))
                .child(tabs_content().value("password").child("Password panel"))
                .child(tabs_content().value("billing").child("Billing panel")),
        )
        .child(
            tabs()
                .default_value(Some(SharedString::from("one")))
                .child(
                    tabs_list()
                        .accessibility_label("Free")
                        .child(tabs_trigger().value("one").child("One"))
                        .child(tabs_trigger().value("two").child("Two")),
                )
                .child(tabs_content().value("one").child("First panel"))
                .child(tabs_content().value("two").child("Second panel")),
        )
        .child(text(move || {
            format!("tab:{} changes:{}", tab.get(), changes.get())
        }))
}

#[test]
fn a_press_selects_a_tab_and_reports_it_once() {
    let mut app = start::<Settings>(true);
    assert!(app.shows("Account panel"));
    assert!(!app.shows("Password panel"));
    app.press("role:tab[Password]").unwrap();
    app.wait_for("text:tab:password changes:1").unwrap();
    app.wait_for("text:Password panel").unwrap();
    assert!(!app.shows("Account panel"));
    // The selected tab reports nothing.
    app.press("role:tab[Password]").unwrap();
    app.press("role:tab[Account]").unwrap();
    app.wait_for("text:tab:account changes:2").unwrap();
}

#[test]
fn uncontrolled_tabs_keep_their_own_value() {
    let mut app = start::<Settings>(true);
    assert!(app.shows("First panel"));
    app.press("role:tab[Two]").unwrap();
    app.wait_for("text:Second panel").unwrap();
    assert!(!app.shows("First panel"));
    assert!(
        app.screen()
            .accessibility_state("role:tab[Two]")
            .unwrap()
            .selected
    );
}

#[test]
fn the_arrows_select_skipping_disabled_tabs() {
    let mut app = start::<Settings>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:tab:password changes:1").unwrap();
    // Past the disabled tab, around the end.
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:tab:account changes:2").unwrap();
    app.press_key("End").unwrap();
    app.wait_for("text:tab:password changes:3").unwrap();
}

#[test]
fn a_disabled_tab_does_not_select_and_is_dimmed() {
    let mut app = start::<Settings>(true);
    assert!(!app.screen().enabled("role:tab[Billing]").unwrap());
    let _ = app.press("role:tab[Billing]");
    app.press("role:tab[Password]").unwrap();
    app.wait_for("text:tab:password changes:1").unwrap();
    let style = app
        .screen()
        .view_style("role:tab[Billing]")
        .unwrap()
        .unwrap();
    assert_eq!(style.opacity, 0.5);
}

#[test]
fn screen_readers_get_the_roles_and_states() {
    let app = start::<Settings>(true);
    let screen = app.screen();
    assert!(screen.matches("role:tablist[Settings]").unwrap());
    assert_eq!(
        screen
            .accessibility_orientation("role:tablist[Settings]")
            .unwrap(),
        Some(Axis::Horizontal)
    );
    assert!(
        screen
            .accessibility_state("role:tab[Account]")
            .unwrap()
            .selected
    );
    assert!(
        !screen
            .accessibility_state("role:tab[Password]")
            .unwrap()
            .selected
    );
    assert!(
        screen
            .accessibility_state("role:tab[Billing]")
            .unwrap()
            .disabled
    );
    // One panel each for the two `Tabs`, the others hidden.
    assert_eq!(screen.count("role:tabpanel").unwrap(), 2);
}

/// A medium list and an extra small one, each with one tab.
#[component]
fn Sizes() -> impl IntoElement {
    let list = |size: Size, name: &'static str| {
        tabs().default_value(Some(SharedString::from(name))).child(
            tabs_list()
                .size(size)
                .accessibility_label(name)
                .child(tabs_trigger().value(name).child(name)),
        )
    };
    view()
        .items_start()
        .child(list(Size::Md, "Medium"))
        .child(list(Size::Xs, "Small"))
}

#[test]
fn touch_screens_get_taller_lists() {
    let desktop = start::<Sizes>(true);
    assert_eq!(size(&desktop, "role:tablist[Medium]").1, 32.0);
    assert_eq!(size(&desktop, "role:tab[Medium]").1, 28.0);
    assert_eq!(size(&desktop, "role:tablist[Small]").1, 24.0);
    assert_eq!(size(&desktop, "role:tab[Small]").1, 20.0);
    let touch = start::<Sizes>(false);
    assert_eq!(size(&touch, "role:tablist[Medium]").1, 40.0);
    assert_eq!(size(&touch, "role:tab[Medium]").1, 36.0);
    assert_eq!(size(&touch, "role:tablist[Small]").1, 32.0);
}

/// The two variants, and a vertical list.
#[component]
fn Variants() -> impl IntoElement {
    let list = |variant: TabsVariant, label: &'static str, a: &'static str, b: &'static str| {
        tabs().default_value(Some(SharedString::from(a))).child(
            tabs_list()
                .variant(variant)
                .accessibility_label(label)
                .child(tabs_trigger().value(a).child(a))
                .child(tabs_trigger().value(b).child(b)),
        )
    };
    view()
        .items_start()
        .child(list(TabsVariant::Default, "Segmented", "Alpha", "Beta"))
        .child(list(TabsVariant::Line, "Line", "Gamma", "Delta"))
        .child(
            tabs()
                .orientation(Axis::Vertical)
                .default_value(Some(SharedString::from("general")))
                .child(
                    tabs_list()
                        .accessibility_label("Preferences")
                        .child(tabs_trigger().value("general").child("General"))
                        .child(tabs_trigger().value("appearance").child("Appearance")),
                )
                .child(tabs_content().value("general").child("General panel")),
        )
}

/// The indicator of the tab list `selector` names: its shown child with a
/// fill (the triggers have none), and its frame.
fn indicator(app: &Headless, selector: &str) -> Option<(NodeId, Bounds<Points>)> {
    let screen = app.screen();
    let list = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == list && !n.hidden)
        .find(|n| {
            // A view made in this frame may have no style yet.
            screen
                .view_style(&format!("view:{}", n.id))
                .ok()
                .flatten()
                .is_some_and(|style| style.background_color.is_some() && style.opacity > 0.0)
        })
        .map(|n| (n.id, n.bounds))
}

/// The fill of the indicator of the tab list `selector` names.
fn indicator_fill(app: &Headless, selector: &str) -> Option<u32> {
    let (id, _) = indicator(app, selector).expect("an indicator");
    fill(app, &format!("view:{id}"))
}

/// The selected tab is raised by the list's indicator behind it, spanning
/// it; the triggers themselves have no fill.
#[test]
fn the_segmented_list_raises_the_selected_tab() {
    let app = start::<Variants>(true);
    assert_eq!(fill(&app, "role:tablist[Segmented]"), light(TABS_LIST));
    assert_eq!(
        indicator_fill(&app, "role:tablist[Segmented]"),
        light(TABS_TRIGGER_SELECTED)
    );
    let (_, segment) = indicator(&app, "role:tablist[Segmented]").unwrap();
    assert_eq!(segment, bounds(&app, "role:tab[Alpha]"));
    assert_eq!(fill(&app, "role:tab[Alpha]"), None);
    assert_eq!(fill(&app, "role:tab[Beta]"), None);
}

/// Another tab selected, the indicator travels to it and settles on it.
#[test]
fn the_indicator_travels_to_the_selected_tab() {
    let mut app = start::<Variants>(true);
    app.press("role:tab[Beta]").unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    let (_, segment) = indicator(&app, "role:tablist[Segmented]").unwrap();
    assert_eq!(segment, bounds(&app, "role:tab[Beta]"));
    app.press("role:tab[Delta]").unwrap();
    app.run_for(Duration::from_millis(1000)).unwrap();
    let (_, line) = indicator(&app, "role:tablist[Line]").unwrap();
    let delta = bounds(&app, "role:tab[Delta]");
    assert_eq!(
        (line.origin.x, line.size.width),
        (delta.origin.x, delta.size.width)
    );
}

/// The selected segment sits `tabs-list-padding` (2) inside the list on
/// every side, its corners `tabs-list-radius` less that (8 in 10).
#[test]
fn the_selected_segment_is_concentric_in_the_list() {
    let (app, styles) = start_styled::<Sizes>(true);
    let padding = length(TABS_LIST_PADDING);
    assert_eq!(padding, 2.0);
    for name in ["Medium", "Small"] {
        let list = bounds(&app, &format!("role:tablist[{name}]"));
        let tab = bounds(&app, &format!("role:tab[{name}]"));
        let insets = (
            (tab.origin.x - list.origin.x).0,
            (tab.origin.y - list.origin.y).0,
            (list.origin.x + list.size.width - tab.origin.x - tab.size.width).0,
            (list.origin.y + list.size.height - tab.origin.y - tab.size.height).0,
        );
        assert_eq!(insets, (padding, padding, padding, padding), "{name}");
        // The segment drawn behind the tab spans it.
        let (segment, frame) = indicator(&app, &format!("role:tablist[{name}]")).unwrap();
        assert_eq!(frame, tab, "{name}");
        let corners = radius(&app, &styles, &format!("view:{segment}"));
        assert_eq!(corners, length(TABS_LIST_RADIUS) - padding, "{name}");
        assert_eq!(corners, 8.0, "{name}");
    }
}

/// A `line` list in a row and one in a column.
#[component]
fn Lines() -> impl IntoElement {
    let list = |name: &'static str, a: &'static str, b: &'static str| {
        tabs_list()
            .variant(TabsVariant::Line)
            .accessibility_label(name)
            .child(tabs_trigger().value(a).child(a))
            .child(tabs_trigger().value(b).child(b))
    };
    view()
        .items_start()
        .child(
            tabs()
                .default_value(Some(SharedString::from("Overview")))
                .child(list("Row", "Overview", "Activity")),
        )
        .child(
            tabs()
                .orientation(Axis::Vertical)
                .default_value(Some(SharedString::from("General")))
                .child(list("Column", "General", "Security"))
                .child(tabs_content().value("General").child("General panel")),
        )
}

/// In a row the selected `line` tab is underlined on no fill, the
/// underline as long as the tab and on the list's bottom edge; in a column
/// the selected tab is filled with `tabs-line-selected`.
#[test]
fn a_line_tab_is_underlined_in_a_row_and_filled_in_a_column() {
    let mut app = start::<Lines>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:tab[Overview]"), None);
    assert_eq!(
        indicator_fill(&app, "role:tablist[Row]"),
        light(TABS_LINE_INDICATOR)
    );
    let (_, underline) = indicator(&app, "role:tablist[Row]").unwrap();
    let overview = bounds(&app, "role:tab[Overview]");
    let row = bounds(&app, "role:tablist[Row]");
    assert_eq!(
        (underline.origin.x, underline.size.width),
        (overview.origin.x, overview.size.width)
    );
    assert_eq!(underline.size.height.0, length(TABS_LINE_INDICATOR_WIDTH));
    assert_eq!(
        underline.origin.y + underline.size.height,
        row.origin.y + row.size.height
    );
    assert_eq!(
        indicator_fill(&app, "role:tablist[Column]"),
        light(TABS_LINE_SELECTED)
    );
    let (_, filled) = indicator(&app, "role:tablist[Column]").unwrap();
    assert_eq!(filled, bounds(&app, "role:tab[General]"));
    assert_eq!(fill(&app, "role:tab[General]"), None);
    assert_eq!(fill(&app, "role:tab[Security]"), None);
}

/// Labels of different lengths in a list as wide as its triggers.
#[component]
fn Ranges() -> impl IntoElement {
    view().items_start().child(
        tabs()
            .default_value(Some(SharedString::from("week")))
            .child(
                tabs_list()
                    .accessibility_label("Range")
                    .child(tabs_trigger().value("day").child("Day"))
                    .child(tabs_trigger().value("week").child("Week"))
                    .child(tabs_trigger().value("month").child("Month"))
                    .child(tabs_trigger().value("year").child("Year")),
            ),
    )
}

/// Every label, a long one too, keeps `tabs-trigger-padding-x` (and the
/// edge) on both sides: the triggers grow from their content.
#[test]
fn every_label_keeps_the_trigger_padding() {
    let app = start::<Ranges>(true);
    for name in ["Day", "Week", "Month", "Year"] {
        let tab = bounds(&app, &format!("role:tab[{name}]"));
        let label = bounds(&app, &format!("text:{name}"));
        let start = (label.origin.x - tab.origin.x).0;
        let end = (tab.origin.x + tab.size.width - label.origin.x - label.size.width).0;
        assert_eq!((start, end), (9.0, 9.0), "{name}");
    }
}

#[test]
fn the_line_list_has_no_fills() {
    let app = start::<Variants>(true);
    assert_eq!(fill(&app, "role:tablist[Line]"), None);
    assert_eq!(fill(&app, "role:tab[Gamma]"), None);
}

#[test]
fn a_vertical_list_is_a_column_of_full_width_tabs() {
    let app = start::<Variants>(true);
    assert_eq!(
        app.screen()
            .accessibility_orientation("role:tablist[Preferences]")
            .unwrap(),
        Some(Axis::Vertical)
    );
    let general = common::bounds(&app, "role:tab[General]");
    let appearance = common::bounds(&app, "role:tab[Appearance]");
    assert_eq!(general.origin.x, appearance.origin.x);
    assert_eq!(general.size.width, appearance.size.width);
    assert!(appearance.origin.y > general.origin.y);
    assert_eq!(general.size.height.0, 28.0);
    // The panel is beside the list.
    let panel = common::bounds(&app, "text:General panel");
    assert!(panel.origin.x > general.origin.x + general.size.width);
}

/// The same tabs outside and inside a scope that changes `tabs-list` and
/// `background`.
#[component]
fn Scoped() -> impl IntoElement {
    let list = |name: &'static str| {
        tabs().default_value(Some(SharedString::from(name))).child(
            tabs_list()
                .accessibility_label(name)
                .child(tabs_trigger().value(name).child(name)),
        )
    };
    view().child(list("Outside")).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("tabs-list", "#2563eb")
                    .set("background", "#16a34a"),
            )
            .child(list("Inside")),
    )
}

#[test]
fn a_scope_reaches_the_list_and_the_selected_tab() {
    let app = start::<Scoped>(true);
    assert_eq!(fill(&app, "role:tablist[Inside]"), css("#2563eb"));
    assert_ne!(fill(&app, "role:tablist[Outside]"), css("#2563eb"));
    // `tabs-trigger-selected` derives from `background`.
    assert_eq!(indicator_fill(&app, "role:tablist[Inside]"), css("#16a34a"));
    assert_ne!(
        indicator_fill(&app, "role:tablist[Outside]"),
        css("#16a34a")
    );
}

/// A list that filters, as a radio group: three triggers, the last
/// disabled, and a change counter.
#[component]
fn Filter() -> impl IntoElement {
    let changes = signal(Vec::<String>::new());
    view()
        .items_start()
        .child(
            tabs()
                .default_value(Some(SharedString::from("all")))
                .on_change(move |value: &SharedString| {
                    changes.update(|c| c.push(value.to_string()))
                })
                .child(
                    tabs_list()
                        .role(Some(AccessibilityRole::Radiogroup))
                        .accessibility_label("Status")
                        .child(tabs_trigger().value("all").child("All"))
                        .child(tabs_trigger().value("open").child("Open"))
                        .child(
                            tabs_trigger()
                                .value("closed")
                                .disabled(true)
                                .child("Closed"),
                        ),
                ),
        )
        .child(text(move || format!("changes:{}", changes.get().join(","))))
}

#[test]
fn the_radiogroup_role_makes_the_list_a_radio_group() {
    let mut app = start::<Filter>(true);
    let checked = |app: &Headless, name: &str| {
        app.screen()
            .accessibility_state(&format!("role:radio[{name}]"))
            .unwrap()
            .checked
    };
    assert!(app.screen().matches("role:radiogroup[Status]").unwrap());
    assert!(!app.screen().matches("role:tablist[Status]").unwrap());
    assert_eq!(checked(&app, "All"), Some(Checked::True));
    assert_eq!(checked(&app, "Open"), Some(Checked::False));
    // The segmented look is the tabs': the list's fill, the raised segment
    // on the selected trigger.
    assert_eq!(fill(&app, "role:radiogroup[Status]"), light(TABS_LIST));
    assert_eq!(
        indicator_fill(&app, "role:radiogroup[Status]"),
        light(TABS_TRIGGER_SELECTED)
    );
    app.press("role:radio[Open]").unwrap();
    app.wait_for("text:changes:open").unwrap();
    assert_eq!(checked(&app, "Open"), Some(Checked::True));
    assert_eq!(checked(&app, "All"), Some(Checked::False));
    // The selected one pressed again, and a disabled one: nothing.
    app.press("role:radio[Open]").unwrap();
    let _ = app.press("role:radio[Closed]");
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("changes:open"));
    assert!(!app.shows("changes:open,"));
}

#[test]
fn the_arrows_select_in_a_radio_list() {
    let mut app = start::<Filter>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:changes:open").unwrap();
}

/// A list in a column that stretches its children, a list in a centered
/// toolbar row beside taller content, and a vertical list beside a tall
/// panel.
#[component]
fn Layouts() -> impl IntoElement {
    view()
        .w(px(500.0))
        .child(
            tabs().default_value(Some(SharedString::from("day"))).child(
                tabs_list()
                    .test_id("in-column")
                    .child(tabs_trigger().value("day").child("Day"))
                    .child(tabs_trigger().value("week").child("Week")),
            ),
        )
        .child(
            tabs().default_value(Some(SharedString::from("day"))).child(
                view()
                    .test_id("row")
                    .flex_row()
                    .items_center()
                    .child(
                        tabs_list()
                            .test_id("in-row")
                            .child(tabs_trigger().value("day").child("Day"))
                            .child(tabs_trigger().value("week").child("Week")),
                    )
                    .child(view().w(px(120.0)).h(px(60.0))),
            ),
        )
        .child(
            tabs()
                .orientation(Axis::Vertical)
                .default_value(Some(SharedString::from("general")))
                .child(
                    tabs_list()
                        .test_id("vertical")
                        .child(tabs_trigger().value("general").child("General"))
                        .child(tabs_trigger().value("security").child("Security")),
                )
                .child(
                    tabs_content()
                        .value("general")
                        .child(view().w(px(200.0)).h(px(240.0))),
                ),
        )
}

#[test]
fn a_stretching_column_does_not_widen_the_list() {
    let app = start::<Layouts>(true);
    let (w, _) = size(&app, "id:in-column");
    assert!(w < 200.0, "as wide as its triggers, not the column: {w}");
}

#[test]
fn a_row_centers_the_list_beside_taller_content() {
    let app = start::<Layouts>(true);
    let row = bounds(&app, "id:row");
    let list = bounds(&app, "id:in-row");
    let above = list.origin.y.0 - row.origin.y.0;
    let below = row.size.height.0 - above - list.size.height.0;
    assert_eq!(row.size.height.0, 60.0);
    assert_eq!(above, below, "centered in the row, not at its top");
}

#[test]
fn a_vertical_list_is_as_tall_as_its_triggers_not_the_panel() {
    let app = start::<Layouts>(true);
    let (w, h) = size(&app, "id:vertical");
    assert!(h < 120.0, "as tall as its two triggers: {h}");
    assert!(w < 200.0, "as wide as its triggers: {w}");
}

/// Tabs whose first trigger reports its presses, their data and its
/// focus.
#[component]
fn Reporting() -> impl IntoElement {
    let presses = signal(0u32);
    let seen = signal(String::from("none"));
    let focus = signal(String::from("idle"));
    view()
        .items_start()
        .child(
            tabs()
                .default_value(Some(SharedString::from("two")))
                .child(
                    tabs_list()
                        .accessibility_label("Views")
                        .child(
                            tabs_trigger()
                                .value("one")
                                .on_press(move |e: &PressEvent| {
                                    presses.update(|n| *n += 1);
                                    seen.set(format!("{:?}:{}", e.pointer_type, e.click_count))
                                })
                                .on_focus(move || focus.set("focused".into()))
                                .on_blur(move || focus.set("blurred".into()))
                                .child("One"),
                        )
                        .child(tabs_trigger().value("two").child("Two")),
                )
                .child(tabs_content().value("one").child("First panel"))
                .child(tabs_content().value("two").child("Second panel")),
        )
        .child(text(move || {
            format!(
                "presses:{} seen:{} focus:{}",
                presses.get(),
                seen.get(),
                focus.get()
            )
        }))
}

#[test]
fn a_trigger_reports_its_presses_with_their_data_and_its_focus() {
    let mut app = start::<Reporting>(true);
    app.press("role:tab[One]").unwrap();
    app.wait_for("text:presses:1 seen:Some(Mouse):1 focus:idle")
        .unwrap();
    assert!(app.shows("First panel"));
    // Pressed again while selected: reported again, a double click.
    app.press("role:tab[One]").unwrap();
    app.wait_for("text:presses:2 seen:Some(Mouse):2 focus:idle")
        .unwrap();
    app.press_key("Tab").unwrap();
    app.wait_for("text:presses:2 seen:Some(Mouse):2 focus:focused")
        .unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:presses:2 seen:Some(Mouse):2 focus:blurred")
        .unwrap();
    // The arrows reaching it select it without a press.
    app.press_key("ArrowLeft").unwrap();
    app.wait_for("text:presses:2 seen:Some(Mouse):2 focus:focused")
        .unwrap();
    assert!(app.shows("First panel"));
    // The keyboard presses it without a pointer.
    app.press_key("Enter").unwrap();
    app.wait_for("text:presses:3 seen:None:0 focus:focused")
        .unwrap();
}

/// A tab whose trigger has an icon element and a label.
#[component]
fn WithIcon() -> impl IntoElement {
    view().items_start().child(
        tabs().default_value("files").child(
            tabs_list().accessibility_label("Sections").child(
                tabs_trigger()
                    .value("files")
                    .child(icon().test_id("glyph").name(IconName::Archive))
                    .child("Files"),
            ),
        ),
    )
}

#[test]
fn an_icon_child_sits_beside_the_label_not_in_it() {
    let app = start::<WithIcon>(true);
    common::assert_beside_words(&app, "id:glyph", "Files");
    common::assert_strut_fits_words(&app, "Files");
}

/// Folder tabs over their panel: three tabs, two closable (one disabled),
/// closing a tab removing it and counting the closes.
#[component]
fn Folder() -> impl IntoElement {
    let tab = signal(SharedString::from("report"));
    let open = signal(vec!["report", "notes", "pinned", "locked"]);
    let closes = signal(Vec::<&'static str>::new());
    let trigger = move |value: &'static str, name: &'static str| {
        let closable = value != "pinned";
        let t = tabs_trigger()
            .value(value)
            .disabled(value == "locked")
            .on_close(move || {
                closes.update(|c| c.push(value));
                open.update(|o| o.retain(|v| *v != value));
            })
            .child(name);
        if closable {
            t.child(tabs_close().accessibility_label(format!("Close {name}")))
        } else {
            t
        }
    };
    view()
        .w(px(600.0))
        .items_stretch()
        .child(
            tabs()
                .value(move || Some(tab.get()))
                .on_change(move |value: &SharedString| tab.set(value.clone()))
                .child(
                    tabs_list()
                        .variant(TabsVariant::Enclosed)
                        .accessibility_label("Files")
                        .app_class(Some("w-full".into()))
                        .child(dynamic(move || {
                            open.get()
                                .into_iter()
                                .map(|v| {
                                    let name = match v {
                                        "report" => "Report",
                                        "notes" => "Notes",
                                        "pinned" => "Pinned",
                                        _ => "Locked",
                                    };
                                    trigger(v, name).into_element()
                                })
                                .collect::<Vec<_>>()
                        })),
                )
                .child(
                    tabs_content()
                        .value("report")
                        .child(view().test_id("report-panel").h(px(40.0))),
                )
                .child(tabs_content().value("notes").child("Notes panel")),
        )
        .child(text(move || {
            format!("tab:{} closed:{}", tab.get(), closes.get().join(","))
        }))
}

/// The list's shown children with a fill: its line and the indicator.
fn filled_children(app: &Headless, selector: &str) -> Vec<(NodeId, Bounds<Points>)> {
    let screen = app.screen();
    let list = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == list && !n.hidden)
        .filter(|n| {
            let style = screen
                .view_style(&format!("view:{}", n.id))
                .unwrap()
                .unwrap();
            style.background_color.is_some() && style.opacity > 0.0
        })
        .map(|n| (n.id, n.bounds))
        .collect()
}

#[test]
fn an_enclosed_list_joins_the_selected_tab_to_its_panel() {
    let (app, styles) = start_styled::<Folder>(true);
    let list = bounds(&app, "role:tablist[Files]");
    assert_eq!(fill(&app, "role:tablist[Files]"), None, "no track");
    let filled = filled_children(&app, "role:tablist[Files]");
    assert_eq!(filled.len(), 2, "the line and the indicator: {filled:?}");
    let (line_id, line) = filled[0];
    let (tab_id, folder) = filled[1];
    // The line along the panel side, the whole list long.
    assert_eq!(
        fill(&app, &format!("view:{line_id}")),
        light(TABS_ENCLOSED_BORDER)
    );
    assert_eq!(line.size.height.0, 1.0);
    assert_eq!(line.size.width, list.size.width);
    assert_eq!(
        line.origin.y + line.size.height,
        list.origin.y + list.size.height
    );
    // The selected tab in the panel's fill, over the line, down to it.
    assert_eq!(
        fill(&app, &format!("view:{tab_id}")),
        light(TABS_ENCLOSED_SELECTED)
    );
    let report = bounds(&app, "role:tab[Report]");
    assert_eq!(folder.origin.x, report.origin.x);
    assert_eq!(folder.size.width, report.size.width);
    assert_eq!(
        folder.origin.y + folder.size.height,
        list.origin.y + list.size.height
    );
    // An edge on its other sides, rounded away from the panel.
    let style = common::style(&app, &styles, &format!("view:{tab_id}"));
    let widths = style.borders.widths;
    assert_eq!(
        (widths.top.0, widths.right.0, widths.bottom.0, widths.left.0),
        (1.0, 1.0, 0.0, 1.0)
    );
    assert_eq!(Some(style.borders.colors[0].0), light(TABS_ENCLOSED_BORDER));
    assert_eq!(style.border_radius.0, 8.0);
    assert_eq!(style.corner_radius.bottom_left, Some(px(0.0)));
    assert_eq!(style.corner_radius.bottom_right, Some(px(0.0)));
    // Tabs from the start, at their own widths, as tall as the list; the
    // panel right under it.
    assert_eq!(report.origin.x, list.origin.x);
    assert!(report.size.width.0 < 200.0, "{report:?}");
    assert_eq!(report.size.height, list.size.height);
    let panel = bounds(&app, "id:report-panel");
    assert_eq!(panel.origin.y, list.origin.y + list.size.height);
}

#[test]
fn a_tabs_close_closes_its_tab_without_selecting_it() {
    let mut app = start::<Folder>(true);
    app.press("role:button[Close Notes]").unwrap();
    app.wait_for("text:tab:report closed:notes").unwrap();
    assert_eq!(app.screen().count("role:tab[Notes]").unwrap(), 0);
    // A disabled tab's closes nothing.
    let _ = app.press("role:button[Close Locked]");
    app.run_for(Duration::from_millis(100)).unwrap();
    app.wait_for("text:tab:report closed:notes").unwrap();
}

#[test]
fn delete_and_backspace_close_the_focused_closable_tab() {
    let mut app = start::<Folder>(true);
    // Tab reaches the selected tab, not its "×".
    app.press_key("Tab").unwrap();
    app.press_key("Delete").unwrap();
    app.wait_for("text:tab:report closed:report").unwrap();
    // A tab with no `TabsClose` is not closable.
    let mut app = start::<Folder>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:tab:notes closed:").unwrap();
    app.press_key("Backspace").unwrap();
    app.wait_for("text:tab:notes closed:notes").unwrap();
    app.press_key("Tab").unwrap();
    let _ = app;
    let mut app = start::<Folder>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.press_key("ArrowRight").unwrap();
    app.wait_for("text:tab:pinned closed:").unwrap();
    app.press_key("Delete").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app.wait_for("text:tab:pinned closed:").unwrap();
}

#[test]
fn a_closable_tab_says_how_to_close_it() {
    let app = start::<Folder>(true);
    let screen = app.screen();
    assert_eq!(
        screen
            .accessibility_description("role:tab[Report]")
            .unwrap()
            .as_deref(),
        Some("Press Delete to close")
    );
    assert_eq!(
        screen
            .accessibility_description("role:tab[Pinned]")
            .unwrap(),
        None
    );
    // Its "×" is a button for screen readers, named by the app.
    assert!(screen.matches("role:button[Close Report]").unwrap());
}

/// A strip of closable tabs made by an `each` straight in the list, taken
/// down whole by a `when` (a panel the user hides).
#[component]
fn HiddenStrip() -> impl IntoElement {
    let shown = signal(true);
    let open = signal(vec!["report", "notes"]);
    let tab = signal(SharedString::from("report"));
    view()
        .items_start()
        .child(
            view()
                .test_id("hide")
                .on_press(move || shown.set(false))
                .child("Hide"),
        )
        .child(
            when(
                move || shown.get(),
                move || {
                    tabs()
                        .value(move || Some(tab.get()))
                        .on_change(move |value: &SharedString| tab.set(value.clone()))
                        .child(tabs_list().accessibility_label("Files").child(each(
                            move || open.get(),
                            |v: &&'static str| *v,
                            move |v, _| {
                                let v = v.get_untracked();
                                tabs_trigger()
                                    .value(v)
                                    .on_close(move || open.update(|o| o.retain(|x| *x != v)))
                                    .child(v)
                                    .child(tabs_close())
                            },
                        )))
                },
            )
            .otherwise(|| text("hidden")),
        )
}

#[test]
fn taking_a_closable_strip_down_whole_leaves_no_panic() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // The engine catches a component's panic and carries on, so only the
    // panic hook can see one.
    static DISPOSED: AtomicUsize = AtomicUsize::new(0);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.to_string().contains("after its owner was disposed") {
            DISPOSED.fetch_add(1, Ordering::SeqCst);
        }
        previous(info);
    }));
    let mut app = start::<HiddenStrip>(true);
    assert_eq!(app.screen().count("role:tab").unwrap(), 2);
    app.press("id:hide").unwrap();
    app.wait_for("text:hidden").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:tab").unwrap(), 0);
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

/// Two closable tabs: one "×" with the press area that reaches 24 with a
/// pointer, one without.
#[component]
fn WideClose() -> impl IntoElement {
    let closed = signal(Vec::<&'static str>::new());
    let trigger = move |value: &'static str, slop: f32| {
        tabs_trigger()
            .value(value)
            .on_close(move || closed.update(|c| c.push(value)))
            .child(value)
            .child(
                tabs_close()
                    .accessibility_label(format!("Close {value}"))
                    .hit_slop(EdgeInsets::all(px(slop))),
            )
    };
    view()
        .items_start()
        .child(
            tabs().default_value(Some("wide".into())).child(
                tabs_list()
                    .accessibility_label("Files")
                    .child(trigger("wide", 4.0))
                    .child(trigger("plain", 0.0)),
            ),
        )
        .child(text(move || format!("closed:{}", closed.get().join(","))))
}

#[test]
fn a_tabs_close_takes_presses_around_it_without_growing() {
    use std::{
        collections::HashMap,
        sync::{Arc, Mutex},
    };
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<WideClose>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    // The press area the host last got for each view.
    let slops = Arc::new(Mutex::new(HashMap::<NodeId, EdgeInsets>::new()));
    let seen = slops.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewProps { id, props } = item {
                seen.lock().unwrap().insert(*id, props.hit_slop);
            }
        }
    });
    app.first_render().unwrap();
    let slop = |app: &Headless, selector: &str| {
        let id = app.screen().id(selector).unwrap();
        slops.lock().unwrap().get(&id).copied().unwrap_or_default()
    };
    assert_eq!(
        slop(&app, "role:button[Close wide]"),
        EdgeInsets::all(px(4.0))
    );
    assert_eq!(
        slop(&app, "role:button[Close plain]"),
        EdgeInsets::default()
    );
    // 24 to press, 16 to see: the look keeps its size.
    assert_eq!(size(&app, "role:button[Close wide]"), (16.0, 16.0));
    assert_eq!(
        size(&app, "role:button[Close wide]"),
        size(&app, "role:button[Close plain]")
    );
    app.press("role:button[Close wide]").unwrap();
    app.wait_for("text:closed:wide").unwrap();
}

/// Closable tabs whose app, on a close, selects the next tab, else the one
/// before (the habit of tab strips), and notes which tab takes the focus.
#[component]
fn Closing() -> impl IntoElement {
    let open = signal(vec!["a", "b", "c"]);
    let tab = signal(SharedString::from("b"));
    let closed = signal(Vec::<&'static str>::new());
    let focus = signal("none");
    tabs()
        .value(move || Some(tab.get()))
        .on_change(move |value: &SharedString| tab.set(value.clone()))
        .child(tabs_list().accessibility_label("Files").child(each(
            move || open.get(),
            |v: &&'static str| *v,
            move |v, _| {
                let v = v.get_untracked();
                tabs_trigger()
                    .value(v)
                    .on_focus(move || focus.set(v))
                    .on_close(move || {
                        let list = open.get_untracked();
                        let at = list.iter().position(|x| *x == v).unwrap_or(0);
                        if tab.get_untracked() == v {
                            let next = list
                                .get(at + 1)
                                .or_else(|| at.checked_sub(1).map(|i| &list[i]));
                            if let Some(next) = next {
                                tab.set(SharedString::from(*next));
                            }
                        }
                        closed.update(|c| c.push(v));
                        open.update(|o| o.retain(|x| *x != v));
                    })
                    .child(v)
                    .child(tabs_close())
            },
        )))
        .child(text(move || {
            format!(
                "tab:{} closed:{} focus:{}",
                tab.get(),
                closed.get().join(","),
                focus.get()
            )
        }))
}

/// Delete on the focused tab closes it and the keyboard stays in the
/// list, on the tab the app selected: the next one, else the one before;
/// so Delete again closes that one.
#[test]
fn closing_the_focused_tab_keeps_the_focus_in_the_list() {
    let mut app = start::<Closing>(true);
    app.press_key("Tab").unwrap();
    app.wait_for("text:tab:b closed: focus:b").unwrap();
    app.press_key("Delete").unwrap();
    app.wait_for("text:tab:c closed:b focus:c").unwrap();
    // The last tab: the one before takes the selection and the focus.
    app.press_key("Delete").unwrap();
    app.wait_for("text:tab:a closed:b,c focus:a").unwrap();
    app.press_key("Backspace").unwrap();
    app.wait_for("text:tab:a closed:b,c,a focus:a").unwrap();
    assert_eq!(app.screen().count("role:tab").unwrap(), 0);
}

/// Controlled tabs whose app takes no change, and lets go of `value` on a
/// press of "Let go".
#[component]
fn Rejecting() -> impl IntoElement {
    let value = signal(Some(SharedString::from("one")));
    view()
        .items_start()
        .child(
            view()
                .test_id("let-go")
                .on_press(move || value.set(None))
                .child("Let go"),
        )
        .child(
            tabs()
                .value(move || value.get())
                .default_value(Some(SharedString::from("one")))
                .child(
                    tabs_list()
                        .accessibility_label("Rejecting")
                        .child(tabs_trigger().value("one").child("One"))
                        .child(tabs_trigger().value("two").child("Two")),
                )
                .child(tabs_content().value("one").child("Panel one"))
                .child(tabs_content().value("two").child("Panel two")),
        )
}

/// A value the app did not take while controlled is not kept: once the
/// app lets go of `value`, `defaultValue` holds, not the refused tab.
#[test]
fn a_refused_value_is_not_kept_for_later() {
    let mut app = start::<Rejecting>(true);
    app.press("role:tab[Two]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Panel one"));
    app.press("id:let-go").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Panel one"), "defaultValue holds");
    assert!(!app.shows("Panel two"));
}

/// A held "×" (the pressed state the platform reports) shows it: the hover's fill (a touch screen has no hover) and
/// a small control's sink.
#[test]
fn a_held_close_shows_the_press() {
    let (mut app, styles) = start_styled::<Folder>(false);
    let close = "role:button[Close Notes]";
    assert_eq!(fill(&app, close), None);
    let id = app.screen().id(close).unwrap();
    app.engine().control().set_states(id, state::PRESSED);
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(fill(&app, close), light(TABS_CLOSE_HOVER));
    let held = common::style(&app, &styles, close);
    assert!(
        format!("{:?}", held.transform).contains("0.9"),
        "sinks: {:?}",
        held.transform
    );
}

/// Tabs made later (as in a dialog opening), their value let go of and
/// taken again.
#[component]
fn Appearing() -> impl IntoElement {
    let shown = signal(false);
    let value = signal(Some(SharedString::from("two")));
    let button =
        |id: &'static str, f: Box<dyn Fn()>| view().test_id(id).w(px(40.0)).h(px(20.0)).on_press(f);
    view()
        .items_start()
        .child(button("show", Box::new(move || shown.set(true))))
        .child(button("none", Box::new(move || value.set(None))))
        .child(button(
            "pick-one",
            Box::new(move || value.set(Some("one".into()))),
        ))
        .child(button(
            "pick-three",
            Box::new(move || value.set(Some("three".into()))),
        ))
        .child(dynamic(move || {
            shown.get().then(|| {
                tabs().value(move || value.get()).child(
                    tabs_list()
                        .accessibility_label("Late")
                        .child(tabs_trigger().value("one").child("One"))
                        .child(tabs_trigger().value("two").child("Two"))
                        .child(tabs_trigger().value("three").child("Three")),
                )
            })
        }))
}

/// The indicator is on its tab from the frame it shows in: tabs made
/// later (as in a dialog opening), or a value taken again after none,
/// place it at once rather than sliding it from the list's corner or from
/// the tab selected before; only a move from one tab to another travels.
/// The frames are the same in the end either way, so what is checked is
/// whether a commit sent the indicator's frame with a layout animation.
#[test]
fn the_indicator_shows_on_its_tab_at_once() {
    let mut app = start::<Appearing>(true);
    let animated = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
    let seen = animated.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::LayoutAnimation(a) = item
                && a.update.is_some()
            {
                seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
        }
    });
    let count = || animated.load(std::sync::atomic::Ordering::Relaxed);
    app.press("id:show").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let (_, segment) = indicator(&app, "role:tablist[Late]").unwrap();
    assert_eq!(segment, bounds(&app, "role:tab[Two]"));
    assert_eq!(count(), 0, "made later: placed at once");
    app.press("id:none").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(indicator(&app, "role:tablist[Late]").is_none(), "hidden");
    app.press("id:pick-three").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let (_, segment) = indicator(&app, "role:tablist[Late]").unwrap();
    assert_eq!(segment, bounds(&app, "role:tab[Three]"));
    assert_eq!(count(), 0, "taken again: placed at once");
    app.press("id:pick-one").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(count(), 1, "from one tab to another: travels");
}

/// Many tabs in a narrow horizontal scroll view.
#[component]
fn Scrolling() -> impl IntoElement {
    let tab = signal(SharedString::from("t0"));
    view().items_start().child(
        scroll().horizontal().test_id("strip").w(px(200.0)).child(
            tabs()
                .value(move || Some(tab.get()))
                .on_change(move |v: &SharedString| tab.set(v.clone()))
                .child(tabs_list().accessibility_label("Many").child(dynamic(|| {
                    (0..12)
                        .map(|i| {
                            tabs_trigger()
                                .value(format!("t{i}"))
                                .child(format!("Tab {i}"))
                                .into_element()
                        })
                        .collect::<Vec<_>>()
                }))),
        ),
    )
}

/// The arrows moving the focus to a tab out of a scroll view's sight
/// scroll it into view: the trigger asks the scroll views around it to
/// reveal it (nearest, so a tab in sight stays), which not every platform
/// does for a focus moved by `nsh/base`'s roving (the headless engine and
/// the web do not).
#[test]
fn an_arrow_to_a_tab_out_of_sight_scrolls_it_into_view() {
    let mut app = start::<Scrolling>(true);
    app.press_key("Tab").unwrap();
    for _ in 0..8 {
        app.press_key("ArrowRight").unwrap();
    }
    app.run_for(Duration::from_millis(1000)).unwrap();
    let tab = app.screen().layout("role:tab[Tab 8]").unwrap().unwrap();
    assert!(
        !tab.clipped,
        "{:?} in {:?}",
        tab.bounds,
        bounds(&app, "id:strip")
    );
}

/// A held tab (the pressed state the platform reports) shows it before
/// the release selects it: the hover's text, a touch screen's only
/// feedback. The selected tab keeps its own.
#[test]
fn a_held_tab_shows_the_press() {
    let mut app = start::<Settings>(false);
    let text = |app: &Headless, words: &str| {
        app.screen()
            .span_style(&format!("text:{words}"))
            .unwrap()
            .color
            .0
    };
    let rest = text(&app, "Password");
    let id = app.screen().id("role:tab[Password]").unwrap();
    app.engine().control().set_states(id, state::PRESSED);
    app.run_for(Duration::from_millis(300)).unwrap();
    let held = text(&app, "Password");
    assert_ne!(held, rest, "darkens");
    assert_eq!(Some(held), light(TABS_TRIGGER_HOVER_FOREGROUND));
    let selected = text(&app, "One");
    let id = app.screen().id("role:tab[One]").unwrap();
    app.engine().control().set_states(id, state::PRESSED);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(text(&app, "One"), selected);
}

/// The middle button released over a closable tab closes it, as a
/// browser's tabs do; not a tab with no `TabsClose`, nor a disabled one.
#[test]
fn the_middle_button_closes_a_closable_tab() {
    let mut app = start::<Folder>(true);
    let middle = |app: &mut Headless, selector: &str| {
        let id = app.screen().id(selector).unwrap();
        let at = bounds(app, selector).center();
        app.engine().control().dispatch_event(
            id,
            EventKind::MouseUp,
            EventPayload::Mouse(MouseEvent::released(
                point(px(4.0), px(4.0)),
                at,
                Default::default(),
                MouseButton::Middle,
            )),
        );
        app.run_for(Duration::from_millis(100)).unwrap();
    };
    middle(&mut app, "role:tab[Pinned]");
    middle(&mut app, "role:tab[Locked]");
    app.wait_for("text:tab:report closed:").unwrap();
    middle(&mut app, "role:tab[Notes]");
    app.wait_for("text:tab:report closed:notes").unwrap();
    assert_eq!(app.screen().count("role:tab[Notes]").unwrap(), 0);
}

/// A panel is a stop of Tab after the list, so a panel with nothing
/// focusable in it is reached; with the keyboard's focus a `ring-width`
/// band of the ring's color is drawn inside its edge, over its content
/// (its last child), gone once the focus moves on. A radio list's panels
/// are no tab panels, and no stops.
#[test]
fn a_panel_is_a_stop_of_tab_with_a_ring_inside() {
    let (mut app, styles) = start_styled::<Variants>(true);
    let panel = app.screen().id("role:tabpanel").unwrap();
    let ring_view = app
        .screen()
        .layout_nodes()
        .into_iter()
        .rfind(|n| n.parent == panel)
        .unwrap();
    assert_eq!(ring_view.bounds, bounds(&app, "role:tabpanel"), "over it");
    let id = ring_view.id;
    let band = |styles: &common::Styles| {
        let style = styles.lock().unwrap().get(&id).cloned().unwrap_or_default();
        (style.borders.widths.top.0, style.borders.colors[0].0)
    };
    // The three lists, then the panel.
    for _ in 0..3 {
        common::tab(&mut app);
    }
    assert_eq!(band(&styles).0, 0.0);
    common::tab(&mut app);
    let (width, color) = band(&styles);
    assert_eq!(width, 3.0, "a ring-width band");
    assert!(color & 0xff != 0, "in a color that shows");
    common::tab(&mut app);
    assert_eq!(band(&styles).0, 0.0);

    // Beside a radio list: no tab panel, no stop.
    let (mut app, styles) = start_styled::<RadioPanel>(true);
    assert_eq!(app.screen().count("role:tabpanel").unwrap(), 0);
    let results = common::parent_of(&app, "id:results");
    let ring_view = app
        .screen()
        .layout_nodes()
        .into_iter()
        .rfind(|n| n.parent == results)
        .unwrap();
    common::tab(&mut app);
    common::tab(&mut app);
    let width = styles
        .lock()
        .unwrap()
        .get(&ring_view.id)
        .map_or(0.0, |s| s.borders.widths.top.0);
    assert_eq!(width, 0.0);
}

/// A radio list with a panel under it.
#[component]
fn RadioPanel() -> impl IntoElement {
    tabs()
        .default_value(Some(SharedString::from("all")))
        .child(
            tabs_list()
                .role(Some(AccessibilityRole::Radiogroup))
                .accessibility_label("Show")
                .child(tabs_trigger().value("all").child("All"))
                .child(tabs_trigger().value("open").child("Open")),
        )
        .child(
            tabs_content()
                .value("all")
                .child(view().test_id("results").h(px(20.0))),
        )
}

/// A segmented list and a `line` row inside a scope that gives the track
/// an edge, the line row a baseline and its triggers a wider gap.
#[component]
fn Edged() -> impl IntoElement {
    let list = |name: &'static str, variant: TabsVariant, a: &'static str, b: &'static str| {
        tabs().default_value(Some(SharedString::from(a))).child(
            tabs_list()
                .variant(variant)
                .accessibility_label(name)
                .child(tabs_trigger().value(a).child(a))
                .child(tabs_trigger().value(b).child(b)),
        )
    };
    view().items_start().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("tabs-list-border", "#2563eb")
                    .set("tabs-line-border", "#16a34a")
                    .set("tabs-line-gap", "24px"),
            )
            .child(list("Segments", TabsVariant::Default, "All", "Open"))
            .child(list("Pages", TabsVariant::Line, "Overview", "Activity")),
    )
}

/// The views inside list `selector` that draw an edge, with their bounds.
fn edged_children(
    app: &Headless,
    styles: &common::Styles,
    selector: &str,
) -> Vec<(nsh_core::ViewStyle, Bounds<Points>)> {
    let screen = app.screen();
    let list = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == list && !n.hidden)
        .map(|n| {
            (
                common::style(app, styles, &format!("view:{}", n.id)),
                n.bounds,
            )
        })
        .filter(|(s, _)| s.borders.widths.top.0 > 0.0)
        .collect()
}

/// `tabs-list-border` frames the segmented track inside its bounds, with
/// its corners and taking no room; `tabs-line-border` lines a `line` row's
/// bottom edge the list long, the underline over it; `tabs-line-gap`
/// spaces a `line` list's triggers. By default none of them shows.
#[test]
fn the_list_edge_the_line_baseline_and_the_line_gap_follow_their_tokens() {
    let (mut app, styles) = start_styled::<Edged>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let track = bounds(&app, "role:tablist[Segments]");
    // The triggers' own edges are transparent at rest.
    let edges: Vec<_> = edged_children(&app, &styles, "role:tablist[Segments]")
        .into_iter()
        .filter(|(s, _)| s.borders.colors[0].0 & 0xff != 0)
        .collect();
    assert_eq!(edges.len(), 1, "{edges:?}");
    let (edge, frame) = &edges[0];
    assert_eq!(*frame, track);
    assert_eq!(Some(edge.borders.colors[0].0), css("#2563eb"));
    assert_eq!(edge.border_radius.0, length(TABS_LIST_RADIUS));
    // The triggers keep the track's padding inside it.
    let all = bounds(&app, "role:tab[All]");
    assert_eq!((all.origin.x - track.origin.x).0, length(TABS_LIST_PADDING));

    let row = bounds(&app, "role:tablist[Pages]");
    let filled = filled_children(&app, "role:tablist[Pages]");
    let line = filled
        .iter()
        .find(|(id, _)| fill(&app, &format!("view:{id}")) == css("#16a34a"))
        .map(|(_, b)| *b)
        .expect("a baseline");
    assert_eq!(line.size.width, row.size.width);
    assert_eq!(line.size.height.0, 1.0);
    assert_eq!(
        line.origin.y + line.size.height,
        row.origin.y + row.size.height
    );
    let overview = bounds(&app, "role:tab[Overview]");
    let activity = bounds(&app, "role:tab[Activity]");
    assert_eq!(
        (activity.origin.x - overview.origin.x - overview.size.width).0,
        24.0
    );
}

#[test]
fn by_default_a_list_draws_no_edge_and_no_baseline() {
    assert_eq!(light(TABS_LIST_BORDER), None, "transparent");
    assert_eq!(light(TABS_LINE_BORDER), None, "transparent");
    let (app, styles) = start_styled::<Variants>(true);
    for (edge, _) in edged_children(&app, &styles, "role:tablist[Segmented]") {
        assert_eq!(edge.borders.colors[0].0 & 0xff, 0, "an unseen edge");
    }
    let overview = bounds(&app, "role:tab[Gamma]");
    let activity = bounds(&app, "role:tab[Delta]");
    assert_eq!(
        (activity.origin.x - overview.origin.x - overview.size.width).0,
        length(TABS_LINE_GAP)
    );
}

/// A `metric` row of three tabs with counts, 400 wide, the second
/// selected; and a `line` row whose tab has a count beside its label.
#[component]
fn Metrics() -> impl IntoElement {
    view()
        .w(px(400.0))
        .gap(px(16.0))
        .child(
            tabs()
                .default_value(Some(SharedString::from("pending")))
                .child(
                    tabs_list()
                        .test_id("metric")
                        .variant(TabsVariant::Metric)
                        .child(
                            tabs_trigger()
                                .test_id("all")
                                .value("all")
                                .count(Some(SharedString::from("128")))
                                .child("All"),
                        )
                        .child(
                            tabs_trigger()
                                .test_id("pending")
                                .value("pending")
                                .count(Some(SharedString::from("42")))
                                .child("Pending"),
                        )
                        .child(
                            tabs_trigger()
                                .test_id("done")
                                .value("done")
                                .count(Some(SharedString::from("98")))
                                .child("Done"),
                        ),
                ),
        )
        .child(
            tabs()
                .default_value(Some(SharedString::from("open")))
                .child(
                    tabs_list().variant(TabsVariant::Line).child(
                        tabs_trigger()
                            .test_id("open")
                            .value("open")
                            .count(Some(SharedString::from("7")))
                            .child("Open"),
                    ),
                ),
        )
}

#[test]
fn a_metric_list_spans_its_parent_in_equal_columns_with_a_label_over_its_count() {
    let mut app = start::<Metrics>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    let list = bounds(&app, "id:metric");
    assert_eq!(list.size.width.0, 400.0);
    let widths: Vec<f32> = ["all", "pending", "done"]
        .iter()
        .map(|id| size(&app, &format!("id:{id}")).0)
        .collect();
    assert!(
        widths.iter().all(|w| (w - 398.0 / 3.0).abs() <= 1.0),
        "{widths:?}"
    );
    // Padding 12 above and below, the label's line (20), the gap (4), the
    // count's line (`text-xl`: 28). The focus edge is inside the padding.
    let tab = size(&app, "id:pending").1;
    assert_eq!(tab, 12.0 * 2.0 + 20.0 + 4.0 + 28.0);
    assert_eq!(list.size.height.0, tab + 2.0);
    let label = bounds(&app, "text:Pending");
    let count = bounds(&app, "text:42");
    assert!(
        count.origin.y.0 >= label.origin.y.0 + 20.0,
        "the count is under the label"
    );
    assert_eq!(count.origin.x.0, label.origin.x.0, "both from the start");
}

#[test]
fn metric_dividers_are_the_trailing_edges_of_all_but_the_last_tab() {
    let (mut app, styles) = start_styled::<Metrics>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    for id in ["id:all", "id:pending", "id:done"] {
        let border = common::style(&app, &styles, id).borders;
        assert_eq!(border.widths.right, px(1.0));
        if id == "id:done" {
            assert!(!border.is_visible(), "{id}: {border:?}");
        } else {
            assert_eq!(Some(border.colors[1].0), light(TABS_METRIC_BORDER), "{id}");
            assert!(border.colors[3].is_transparent());
        }
    }
    let color = |words: &str| {
        Some(
            app.screen()
                .span_style(&format!("text:{words}"))
                .unwrap()
                .color
                .0,
        )
    };
    assert_eq!(color("Pending"), light(TABS_METRIC_SELECTED_FOREGROUND));
    assert_eq!(color("42"), light(TABS_METRIC_SELECTED_FOREGROUND));
    assert_eq!(color("All"), light(TABS_METRIC_FOREGROUND));
    assert_eq!(color("128"), light(TABS_METRIC_COUNT_FOREGROUND));
}

#[test]
fn a_count_sits_muted_beside_the_label_in_other_variants() {
    let app = start::<Metrics>(true);
    let label = bounds(&app, "text:Open");
    let count = bounds(&app, "text:7");
    assert!(count.origin.x.0 > label.origin.x.0 + label.size.width.0);
    assert_eq!(count.origin.y.0, label.origin.y.0);
    let color = app.screen().span_style("text:7").unwrap().color.0;
    assert_eq!(Some(color), light(TABS_COUNT_FOREGROUND));
}

/// Exercise the gallery's mapped TSX children, with the list centered
/// away from the origin. Compare the text and bar to the frame itself.
#[test]
fn the_metric_gallery_fills_the_frame_and_the_bar_follows_each_column() {
    let mut app = common::start_tsx("tests/tsx/tabs_metric.tsx", true);
    let list = bounds(&app, "id:metric");
    assert_eq!(list.size.width, px(560.0));
    let mut x = list.origin.x + px(1.0);
    for (id, label, count) in [
        ("id:pending", "Pending", "128"),
        ("id:today", "Resolved today", "56"),
        ("id:overdue", "Overdue", "3"),
    ] {
        app.press(id).unwrap();
        app.run_for(Duration::from_millis(600)).unwrap();
        let tab = bounds(&app, id);
        assert_eq!(tab.origin.x, x, "{id}");
        assert_eq!(tab.size.width, px(186.0), "{id}");
        let label = bounds(&app, &format!("text:{label}"));
        let count = bounds(&app, &format!("text:{count}"));
        for part in [label, count] {
            assert_eq!(part.origin.x, x + px(16.0), "{id}");
            assert!(part.origin.x + part.size.width <= x + tab.size.width - px(16.0));
        }
        assert_eq!(label.origin.y, tab.origin.y + px(12.0));
        assert_eq!(count.origin.y, label.origin.y + label.size.height + px(4.0));
        let (_, bar) = indicator(&app, "id:metric").unwrap();
        assert_eq!(
            indicator_fill(&app, "id:metric"),
            light(TABS_METRIC_INDICATOR)
        );
        assert_eq!(bar.origin.x, x, "{id}");
        assert_eq!(bar.size.width, tab.size.width, "{id}");
        assert_eq!(bar.size.height, px(2.0));
        assert_eq!(
            bar.origin.y + bar.size.height,
            list.origin.y + list.size.height - px(1.0)
        );
        x += tab.size.width;
    }
    assert_eq!(x, list.origin.x + list.size.width - px(1.0));
}

#[component]
fn NarrowMetrics() -> impl IntoElement {
    view().w(px(245.0)).child(
        tabs().default_value(Some("today".into())).child(
            tabs_list()
                .variant(TabsVariant::Metric)
                .test_id("metrics")
                .child(
                    tabs_trigger()
                        .value("today")
                        .test_id("today")
                        .count(Some("123456789012345".into()))
                        .count_class(Some("text-[#e11d48]".into()))
                        .child("Resolved today"),
                )
                .child(
                    tabs_trigger()
                        .value("all")
                        .test_id("all")
                        .count(Some("3".into()))
                        .child("All"),
                ),
        ),
    )
}

#[test]
fn long_metric_text_stays_in_its_column_and_the_count_class_wins() {
    let app = start::<NarrowMetrics>(true);
    let tab = bounds(&app, "id:today");
    let next = bounds(&app, "id:all");
    assert_eq!(tab.origin.x + tab.size.width, next.origin.x);
    assert!((tab.size.width.0 - next.size.width.0).abs() <= 1.0);
    assert_eq!(
        next.origin.x + next.size.width,
        bounds(&app, "id:metrics").origin.x + px(244.0)
    );
    for id in ["text:Resolved today", "text:123456789012345"] {
        let part = bounds(&app, id);
        assert_eq!(part.origin.x, tab.origin.x + px(16.0));
        assert!(
            part.origin.x + part.size.width <= next.origin.x - px(16.0),
            "{part:?}"
        );
    }
    let count = app.screen().span_style("text:123456789012345").unwrap();
    assert_eq!(Some(count.color.0), css("#e11d48"));
}

#[component]
fn VerticalMetrics() -> impl IntoElement {
    tabs()
        .orientation(Axis::Vertical)
        .default_value(Some("done".into()))
        .child(
            tabs_list()
                .test_id("metrics")
                .variant(TabsVariant::Metric)
                .child(
                    tabs_trigger()
                        .test_id("open")
                        .value("open")
                        .count(Some("18".into()))
                        .child("Open"),
                )
                .child(
                    tabs_trigger()
                        .test_id("done")
                        .value("done")
                        .count(Some("4".into()))
                        .child("Done"),
                ),
        )
}

#[test]
fn a_vertical_metric_divides_rows_and_marks_the_selected_rows_full_height() {
    let (mut app, styles) = start_styled::<VerticalMetrics>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    let first = common::style(&app, &styles, "id:open").borders;
    assert_eq!(Some(first.colors[2].0), light(TABS_METRIC_BORDER));
    assert!(first.colors[1].is_transparent());
    assert!(!common::style(&app, &styles, "id:done").borders.is_visible());
    let row = bounds(&app, "id:done");
    let (_, bar) = indicator(&app, "id:metrics").unwrap();
    assert_eq!(bar.origin, row.origin);
    assert_eq!(bar.size.height, row.size.height);
    assert_eq!(bar.size.width, px(2.0));
    assert_eq!(bounds(&app, "text:4").origin.x, row.origin.x + px(16.0));
}

const SECTIONS: [&str; 8] = [
    "Overview",
    "Analytics",
    "Reports",
    "Notifications",
    "Settings",
    "Billing",
    "Members",
    "Integrations",
];

/// Eight tabs in a 320 point column: with a "More" menu (by the prop, or
/// the host's `tabs-list-overflow` with the prop left out), and kept in
/// the row by the prop over the host's.
#[component]
fn Overflowing() -> impl IntoElement {
    let tab = signal(SharedString::from("overview"));
    let strip = move |overflow: Option<TabsListOverflow>, label: &'static str| {
        let mut list = tabs_list().accessibility_label(label);
        if let Some(o) = overflow {
            list = list.overflow(o);
        }
        for name in SECTIONS {
            list = list.child(
                tabs_trigger()
                    .value(name.to_lowercase())
                    .text_value(name)
                    .child(name),
            );
        }
        list
    };
    view()
        .w(px(320.0))
        .child(
            tabs()
                .value(move || Some(tab.get()))
                .on_change(move |value: &SharedString| tab.set(value.clone()))
                .child(strip(Some(TabsListOverflow::Menu), "Sections")),
        )
        .child(text(move || format!("tab:{}", tab.get())))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("tabs-list-overflow", "1"))
                .child(tabs().default_value("overview").child(strip(None, "Host")))
                .child(
                    tabs()
                        .default_value("overview")
                        .child(strip(Some(TabsListOverflow::Visible), "Kept")),
                ),
        )
}

#[test]
fn tabs_that_do_not_fit_go_to_a_more_menu() {
    let mut app = start::<Overflowing>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    // The prop's list and the host's have a "More" button; the one
    // keeping its tabs does not, and shows all eight.
    assert_eq!(app.screen().count("role:button[More]").unwrap(), 2);
    assert_eq!(app.screen().count("label:Kept >> role:tab").unwrap(), 8);
    let shown = app.screen().count("label:Sections >> role:tab").unwrap();
    assert!((1..8).contains(&shown), "{shown} tabs in the row");
    // The row and its button stay inside the 320 points.
    let list = bounds(&app, "label:Sections");
    let more = bounds(&app, "role:button[More] >> nth=0");
    assert!(
        more.origin.x.0 + more.size.width.0 <= 320.0,
        "{list:?} {more:?}"
    );
    // The menu lists the others; choosing one selects it, which brings it
    // into the row.
    app.press("role:button[More] >> nth=0").unwrap();
    app.wait_for("role:menuitemradio[Integrations]").unwrap();
    assert!(
        !app.screen()
            .matches("role:menuitemradio[Overview]")
            .unwrap()
    );
    app.press("role:menuitemradio[Integrations]").unwrap();
    app.wait_for("text:tab:integrations").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("label:Sections >> role:tab[Integrations]")
        .unwrap();
    assert!(
        app.screen()
            .accessibility_state("label:Sections >> role:tab[Integrations]")
            .unwrap()
            .selected
    );
}

#[test]
fn the_arrows_pass_over_tabs_in_the_menu() {
    let mut app = start::<Overflowing>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    let shown = app.screen().count("label:Sections >> role:tab").unwrap();
    // The first stop of Tab is the first list's selected tab.
    app.press_key("Tab").unwrap();
    for _ in 0..shown {
        app.press_key("ArrowRight").unwrap();
    }
    // Round the row's tabs back to the first, never to one in the menu.
    app.wait_for("text:tab:overview").unwrap();
}

/// A 320 point column holding a list with a "More" menu, `class` on it
/// and the given `variant`, of `names`.
fn classed_menu(
    label: &'static str,
    class: &'static str,
    variant: TabsVariant,
    names: &'static [&'static str],
) -> impl IntoElement {
    let mut list = tabs_list()
        .accessibility_label(label)
        .variant(variant)
        .overflow(TabsListOverflow::Menu)
        .app_class(Some(class.into()));
    for name in names {
        list = list.child(
            tabs_trigger()
                .value(name.to_lowercase())
                .text_value(*name)
                .child(*name),
        );
    }
    view()
        .w(px(320.0))
        .child(tabs().default_value("overview").child(list))
}

#[component]
fn PaddedMenu() -> impl IntoElement {
    classed_menu("Padded", "px-4", TabsVariant::Default, &SECTIONS)
}

#[component]
fn WideMenu() -> impl IntoElement {
    classed_menu("Wide", "w-full", TabsVariant::Default, &SECTIONS[..2])
}

#[component]
fn MetricMenu() -> impl IntoElement {
    classed_menu("Metric", "", TabsVariant::Metric, &SECTIONS)
}

/// With a "More" menu, the app's `class` is the list's own, as without
/// one: `w-full` widens the list, and the room for the tabs is inside its
/// `px-4`.
#[test]
fn a_menu_lists_class_is_on_the_list_and_its_padding_bounds_the_tabs() {
    let app = start::<WideMenu>(true);
    let list = bounds(&app, "label:Wide");
    assert_eq!(list.size.width.0, 320.0, "{list:?}");
    let mut app = start::<PaddedMenu>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    let list = bounds(&app, "label:Padded");
    let more = bounds(&app, "role:button[More]");
    assert!(
        more.origin.x.0 + more.size.width.0 <= list.origin.x.0 + 320.0 - 16.0 + 0.5,
        "{list:?} {more:?}"
    );
}

/// A `metric` list's tabs share its width as equal columns, so none is
/// left out for want of room: it keeps every tab and has no "More" menu.
#[test]
fn a_metric_list_keeps_every_tab_without_a_menu() {
    let mut app = start::<MetricMenu>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(app.screen().count("role:button[More]").unwrap(), 0);
    assert_eq!(app.screen().count("label:Metric >> role:tab").unwrap(), 8);
}

/// A list with a "More" menu whose second tab comes later, when the button
/// is pressed: made after the others, it is still second.
#[component]
fn LateTab() -> impl IntoElement {
    let shown = signal(false);
    let tab = |name: &'static str| {
        tabs_trigger()
            .value(name.to_lowercase())
            .text_value(name)
            .child(name)
    };
    let mut list = tabs_list()
        .accessibility_label("Late")
        .overflow(TabsListOverflow::Menu)
        .child(tab(SECTIONS[0]))
        .child(dynamic(move || shown.get().then(|| tab("Inserted"))));
    for name in &SECTIONS[1..] {
        list = list.child(tab(name));
    }
    view()
        .w(px(320.0))
        .child(tabs().default_value("overview").child(list))
        .child(
            nsh_longbridge::button()
                .on_press(move |_: &PressEvent| shown.set(true))
                .child("Insert"),
        )
}

/// The tabs leave the row from its end, in the order the row shows them,
/// whatever order they were made in: a tab made later in the second place
/// stays in the row while the last ones go to the menu.
#[test]
fn a_tab_made_later_keeps_its_place_in_the_row() {
    let mut app = start::<LateTab>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    app.press("role:button[Insert]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let screen = app.screen();
    assert!(screen.matches("label:Late >> role:tab[Inserted]").unwrap());
    assert!(screen.matches("label:Late >> role:tab[Overview]").unwrap());
    assert!(
        !screen
            .matches("label:Late >> role:tab[Integrations]")
            .unwrap()
    );
}

/// Tabs at the default weights, and in a scope that sets a trigger's and
/// the selected trigger's weights apart.
#[component]
fn Weights() -> impl IntoElement {
    let list = |a: &'static str, b: &'static str| {
        tabs().default_value(Some(SharedString::from("a"))).child(
            tabs_list()
                .accessibility_label(a)
                .child(tabs_trigger().value("a").child(a))
                .child(tabs_trigger().value("b").child(b)),
        )
    };
    view().items_start().child(list("Alpha", "Beta")).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("tabs-trigger-font-weight", "400")
                    .set("tabs-trigger-selected-font-weight", "600"),
            )
            .child(list("Gamma", "Delta")),
    )
}

fn weight(app: &Headless, words: &str) -> u16 {
    app.screen()
        .span_style(&format!("text:{words}"))
        .unwrap()
        .font_weight
}

#[test]
fn a_trigger_and_the_selected_one_take_their_weight_tokens() {
    let mut app = start::<Weights>(true);
    // As before the tokens: `font-weight-medium` selected or not.
    assert_eq!((weight(&app, "Alpha"), weight(&app, "Beta")), (500, 500));
    assert_eq!((weight(&app, "Gamma"), weight(&app, "Delta")), (600, 400));
    // The selected weight follows the selection.
    app.press("role:tab[Delta]").unwrap();
    assert_eq!((weight(&app, "Gamma"), weight(&app, "Delta")), (400, 600));
}

/// An `outline` row of three pills, the second selected and the third
/// disabled.
#[component]
fn Outlines() -> impl IntoElement {
    view().items_start().child(
        tabs().default_value("week").child(
            tabs_list()
                .variant(TabsVariant::Outline)
                .accessibility_label("Pills")
                .child(tabs_trigger().value("day").child("Day"))
                .child(tabs_trigger().value("week").child("Week"))
                .child(tabs_trigger().value("month").disabled(true).child("Month")),
        ),
    )
}

/// The shown child of list `selector` drawing an edge in `color` (the
/// selected pill's frame), with its id and bounds.
fn framed_child(
    app: &Headless,
    styles: &common::Styles,
    selector: &str,
    color: Option<u32>,
) -> Option<(NodeId, Bounds<Points>)> {
    let screen = app.screen();
    let list = screen.id(selector).unwrap();
    let styles = styles.lock().unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == list && !n.hidden)
        .find(|n| {
            styles.get(&n.id).is_some_and(|s| {
                s.borders.widths.top.0 > 0.0 && Some(s.borders.colors[0].0) == color
            })
        })
        .map(|n| (n.id, n.bounds))
}

/// An `outline` list has no track and no padding, its pills as tall as it;
/// each unselected tab is a pill framed in `tabs-outline-border`,
/// `tabs-outline-gap` apart, with `tabs-outline-padding-x-md` inside its
/// edge; the selected one's frame
/// is the indicator in `tabs-outline-selected-border`, with no fill, and
/// its text `tabs-outline-selected-foreground`.
#[test]
fn an_outline_list_frames_each_pill_and_the_selected_one_in_primary() {
    let (mut app, styles) = start_styled::<Outlines>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:tablist[Pills]"), None, "no track");
    let day = bounds(&app, "role:tab[Day]");
    let week = bounds(&app, "role:tab[Week]");
    let list = bounds(&app, "role:tablist[Pills]");
    assert_eq!(
        day.size.height, list.size.height,
        "no padding around a pill"
    );
    assert_eq!(day.origin.y, list.origin.y);
    for name in ["Day", "Month"] {
        let s = common::style(&app, &styles, &format!("role:tab[{name}]"));
        assert_eq!(s.borders.widths.top, px(1.0), "{name}");
        assert_eq!(
            Some(s.borders.colors[0].0),
            light(TABS_OUTLINE_BORDER),
            "{name}"
        );
        assert_eq!(s.border_radius.0, day.size.height.0 / 2.0, "a pill");
        assert_eq!(fill(&app, &format!("role:tab[{name}]")), None, "{name}");
    }
    let own = common::style(&app, &styles, "role:tab[Week]");
    assert!(!own.borders.is_visible(), "{own:?}");
    let (frame_id, frame) = framed_child(
        &app,
        &styles,
        "role:tablist[Pills]",
        light(TABS_OUTLINE_SELECTED_BORDER),
    )
    .expect("the selected frame");
    assert_eq!(frame, week);
    assert_eq!(fill(&app, &format!("view:{frame_id}")), None, "no fill");
    assert_eq!(
        radius(&app, &styles, &format!("view:{frame_id}")),
        week.size.height.0 / 2.0
    );
    let color = |words: &str| {
        Some(
            app.screen()
                .span_style(&format!("text:{words}"))
                .unwrap()
                .color
                .0,
        )
    };
    assert_eq!(color("Week"), light(TABS_OUTLINE_SELECTED_FOREGROUND));
    assert_eq!(color("Day"), light(TABS_TRIGGER_FOREGROUND));
    assert_eq!(
        (week.origin.x - day.origin.x - day.size.width).0,
        length(TABS_OUTLINE_GAP)
    );
    let label = bounds(&app, "text:Day");
    assert_eq!(
        (label.origin.x - day.origin.x).0,
        length(TABS_OUTLINE_PADDING_X_MD) + 1.0,
        "the padding inside the edge"
    );
}

/// Held, an unselected enabled pill fills with `tabs-outline-hover`; the
/// selected one and a disabled one stay unfilled.
#[test]
fn a_held_outline_tab_fills() {
    let mut app = start::<Outlines>(true);
    for name in ["Day", "Week", "Month"] {
        let id = app.screen().id(&format!("role:tab[{name}]")).unwrap();
        app.engine().control().set_states(id, state::PRESSED);
    }
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:tab[Day]"), light(TABS_OUTLINE_HOVER));
    assert_eq!(fill(&app, "role:tab[Week]"), None);
    assert_eq!(fill(&app, "role:tab[Month]"), None);
}

#[component]
fn OutlineMenu() -> impl IntoElement {
    classed_menu("Pills", "", TabsVariant::Outline, &SECTIONS)
}

/// An `outline` list with a "More" menu keeps the pills that fit, the
/// gaps between them counted; its "More" button is an unselected pill; a
/// tab chosen in the menu is selected and comes into the row, framed.
#[test]
fn an_outline_list_puts_the_pills_that_do_not_fit_in_a_more_menu() {
    let (mut app, styles) = start_styled::<OutlineMenu>(true);
    app.run_for(Duration::from_millis(50)).unwrap();
    let shown = app.screen().count("label:Pills >> role:tab").unwrap();
    assert!((1..8).contains(&shown), "{shown} tabs in the row");
    let more = bounds(&app, "role:button[More]");
    assert!(more.origin.x.0 + more.size.width.0 <= 320.0, "{more:?}");
    let first = bounds(&app, "role:tab[Overview]");
    let second = bounds(&app, "role:tab[Analytics]");
    assert_eq!(
        (second.origin.x - first.origin.x - first.size.width).0,
        length(TABS_OUTLINE_GAP)
    );
    let button = common::style(&app, &styles, "role:button[More]");
    assert_eq!(button.borders.widths.top, px(1.0));
    assert_eq!(Some(button.borders.colors[0].0), light(TABS_OUTLINE_BORDER));
    assert_eq!(button.border_radius.0, more.size.height.0 / 2.0);
    app.press("role:button[More]").unwrap();
    app.wait_for("role:menuitemradio[Integrations]").unwrap();
    app.press("role:menuitemradio[Integrations]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("label:Pills >> role:tab[Integrations]")
        .unwrap();
    assert!(
        app.screen()
            .accessibility_state("label:Pills >> role:tab[Integrations]")
            .unwrap()
            .selected
    );
    let (_, frame) = framed_child(
        &app,
        &styles,
        "role:tablist[Pills]",
        light(TABS_OUTLINE_SELECTED_BORDER),
    )
    .expect("the selected frame");
    assert_eq!(frame, bounds(&app, "role:tab[Integrations]"));
}

/// An `outline` list as a radio group with a "More" menu, 320 points
/// wide: eight pills, each named in the menu by its `textValue`.
#[component]
fn RadioPills() -> impl IntoElement {
    let mut list = tabs_list()
        .variant(TabsVariant::Outline)
        .role(Some(AccessibilityRole::Radiogroup))
        .overflow(TabsListOverflow::Menu)
        .accessibility_label("Filters");
    for name in SECTIONS {
        list = list.child(
            tabs_trigger()
                .value(name.to_lowercase())
                .text_value(format!("Go to {name}"))
                .child(name),
        );
    }
    view()
        .w(px(320.0))
        .child(tabs().default_value("overview").child(list))
}

/// In a radio group the outline look is the same: the checked pill is
/// framed in `tabs-outline-selected-border` with its text in
/// `tabs-outline-selected-foreground`, the others in
/// `tabs-outline-border`; the "More" menu lists the rest by `textValue`,
/// and the one chosen there is checked, in the row and framed.
#[test]
fn an_outline_radio_group_frames_the_checked_pill_and_lists_the_rest_by_text_value() {
    let (mut app, styles) = start_styled::<RadioPills>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let list = "role:radiogroup[Filters]";
    let checked = |app: &Headless, name: &str| {
        app.screen()
            .accessibility_state(&format!("role:radio[{name}]"))
            .unwrap()
            .checked
    };
    assert_eq!(checked(&app, "Overview"), Some(Checked::True));
    let (_, frame) = framed_child(&app, &styles, list, light(TABS_OUTLINE_SELECTED_BORDER))
        .expect("the checked frame");
    assert_eq!(frame, bounds(&app, "role:radio[Overview]"));
    let color = app.screen().span_style("text:Overview").unwrap().color.0;
    assert_eq!(Some(color), light(TABS_OUTLINE_SELECTED_FOREGROUND));
    let other = common::style(&app, &styles, "role:radio[Analytics]");
    assert_eq!(other.borders.widths.top, px(1.0));
    assert_eq!(Some(other.borders.colors[0].0), light(TABS_OUTLINE_BORDER));
    let shown = app
        .screen()
        .count(&format!("{list} >> role:radio"))
        .unwrap();
    assert!((1..8).contains(&shown), "{shown} pills in the row");
    app.press("role:button[More]").unwrap();
    app.wait_for("role:menuitemradio[Go to Integrations]")
        .unwrap();
    app.press("role:menuitemradio[Go to Integrations]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("role:radio[Integrations]").unwrap();
    assert_eq!(checked(&app, "Integrations"), Some(Checked::True));
    let (_, frame) = framed_child(&app, &styles, list, light(TABS_OUTLINE_SELECTED_BORDER))
        .expect("the checked frame");
    assert_eq!(frame, bounds(&app, "role:radio[Integrations]"));
}
