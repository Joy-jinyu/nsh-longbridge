//! `Select` in a headless engine: the trigger opens the list and a row
//! chooses, controlled and uncontrolled, what screen readers get, the
//! check on the chosen row, the highlight from the tokens (and a scope's),
//! group headers and disabled items, the popup surface, the trigger's
//! states, pointer and touch sizes (a sheet), the app's `renderItem` (a
//! row growing with it), the search field (filtering, its keys, the empty
//! state, a list of thousands) and the clear button (its place, Delete and
//! Backspace, disabled), the list's width against its titles and the
//! trigger, no focus ring while the list is open, the ids tests find
//! the trigger and the search field by, and the list in a dialog.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, css, drawn_over, light, size, start, start_on, start_styled};
use nsh_core::{MountItem, NodeId, ViewKind, platform::Os, prelude::*};
use nsh_longbridge::{
    ScopeTokens, SelectEntry, SelectEvent, SelectItem, Size, ThemeAppearance,
    components::button::BUTTON_GHOST_HOVER,
    dialog, dialog_content, dialog_title,
    foundation::{field::INPUT_BORDER_FOCUS, menu::MENU_ITEM_FOCUS},
    select,
    theme::semantic::POPOVER,
    theme_scope, tooltip,
};
use nsh_testing::Headless;

fn fruits() -> Vec<SelectItem> {
    vec![
        SelectItem::new("apple", "Apple").group("Fruits"),
        SelectItem::new("banana", "Banana").group("Fruits"),
        SelectItem::new("grapes", "Grapes")
            .group("Fruits")
            .disabled(true),
        SelectItem::new("carrot", "Carrot").group("Vegetables"),
    ]
}

/// A controlled select (on a side of its trigger), writing down what it
/// reports, and an uncontrolled one.
#[component]
fn Fruit() -> impl IntoElement {
    let fruit = signal(None::<SharedString>);
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .child(
            select()
                .items(fruits())
                .value(move || fruit.get())
                .cover(Some(false))
                .placeholder("Select a fruit")
                .accessibility_label("Fruit")
                .app_class(Some("w-[180px]".into()))
                .on_change(move |value: &Option<SharedString>| {
                    note(format!("change:{}", value.clone().unwrap_or_default()));
                    fruit.set(value.clone());
                })
                .on_open_change(move |e: &SelectEvent| {
                    if let SelectEvent::OpenChange(open, reason) = e {
                        note(format!("open:{open}:{reason:?}"));
                    }
                }),
        )
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("carrot")))
                .accessibility_label("Free"),
        )
        .child(view().test_id("away").w(px(200.0)).h(px(40.0)))
        .child(text(move || format!("log:{}", log.get().join(","))))
}

fn open(app: &mut Headless, name: &str) {
    app.press(&format!("role:combobox[{name}]")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

#[test]
fn a_row_chooses_and_closes_the_list() {
    let mut app = start::<Fruit>(true);
    assert!(app.shows("Select a fruit"));
    open(&mut app, "Fruit");
    assert!(app.screen().matches("role:option[Banana]").unwrap());
    app.press("role:option[Banana]").unwrap();
    app.wait_for("text:/log:open:true:TriggerPress,change:banana,open:false:Select/")
        .unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:option[Banana]").unwrap());
    // The trigger shows the title.
    assert!(app.shows("Banana"));
    assert!(!app.shows("Select a fruit"));
}

#[test]
fn an_uncontrolled_select_keeps_its_own_value() {
    let mut app = start::<Fruit>(true);
    assert!(app.shows("Carrot"));
    open(&mut app, "Free");
    app.press("role:option[Apple]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Apple"));
    assert!(!app.shows("Carrot"));
}

#[test]
fn screen_readers_get_the_roles_and_states() {
    let mut app = start::<Fruit>(true);
    let state = app
        .screen()
        .accessibility_state("role:combobox[Fruit]")
        .unwrap();
    assert_eq!(state.expanded, Some(false));
    assert!(state.has_popup);
    open(&mut app, "Free");
    let screen = app.screen();
    assert_eq!(
        screen
            .accessibility_state("role:combobox[Free]")
            .unwrap()
            .expanded,
        Some(true)
    );
    assert!(screen.matches("role:listbox").unwrap());
    assert!(
        screen
            .accessibility_state("role:option[Carrot]")
            .unwrap()
            .selected
    );
    assert!(
        screen
            .accessibility_state("role:option[Grapes]")
            .unwrap()
            .disabled
    );
    assert!(screen.matches("role:header[Vegetables]").unwrap());
}

/// How much of the check shows on the row `name`: the opacity of the row's
/// last svg, none when it has no room (a row not chosen gives it to the
/// title).
fn check_opacity(app: &Headless, name: &str) -> f32 {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let row = screen.id(&format!("role:option[{name}]")).unwrap();
    // The row's deepest last descendant is the check.
    let mut at = row;
    let mut found = None;
    while let Some(last) = nodes.iter().rfind(|n| n.parent == at) {
        found = Some(last);
        at = last.id;
    }
    let Some(check) = found.filter(|n| n.kind != ViewKind::Text) else {
        return 0.0;
    };
    if check.bounds.size.width <= px(0.0) {
        return 0.0;
    }
    screen
        .view_style(&format!("view:{}", check.id))
        .unwrap()
        .map_or(1.0, |s| s.opacity)
}

#[test]
fn the_chosen_row_has_the_check_at_its_end() {
    let mut app = start::<Fruit>(true);
    open(&mut app, "Free");
    assert_eq!(check_opacity(&app, "Carrot"), 1.0);
    assert_eq!(check_opacity(&app, "Apple"), 0.0);
}

#[test]
fn the_rows_and_the_trigger_take_their_sizes() {
    let mut app = start::<Fruit>(true);
    // `input-height-md`, and the app's width.
    assert_eq!(size(&app, "role:combobox[Fruit]"), (180.0, 32.0));
    open(&mut app, "Fruit");
    // `menu-item-height-md`.
    assert_eq!(size(&app, "role:option[Apple]").1, 28.0);
    assert_eq!(size(&app, "role:header[Fruits]").1, 28.0);
}

#[test]
fn the_keys_open_it_on_the_first_row_highlighted() {
    let mut app = start::<Fruit>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let style = app
        .screen()
        .view_style("role:option[Apple]")
        .unwrap()
        .unwrap();
    assert_eq!(style.background_color, light(MENU_ITEM_FOCUS));
    let other = app
        .screen()
        .view_style("role:option[Banana]")
        .unwrap()
        .unwrap();
    assert_eq!(other.background_color, None);
    app.press_key("ArrowDown").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:/change:banana/").unwrap();
}

/// The row whose fill is the highlight, among the open list's.
fn highlighted(app: &Headless) -> Option<&'static str> {
    ["Apple", "Banana", "Carrot"].into_iter().find(|name| {
        app.screen()
            .view_style(&format!("role:option[{name}]"))
            .unwrap()
            .is_some_and(|s| s.background_color == light(MENU_ITEM_FOCUS))
    })
}

/// The pointer's highlight leaves with it (onto the trigger, above the
/// list), and Return then chooses nothing; the keys' highlight stays as the pointer passes over it and
/// leaves (`nsh/base`'s since longbridge/nsh#4004).
#[test]
fn the_pointers_highlight_leaves_with_it_and_the_keys_stays() {
    let mut app = start::<Fruit>(true);
    open(&mut app, "Fruit");
    app.hover("role:option[Banana]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(highlighted(&app), Some("Banana"));
    app.hover("role:combobox[Fruit]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(
        highlighted(&app),
        None,
        "the pointer took its highlight away"
    );
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("change:"), "Return chose nothing");
    // Onto a disabled row: the highlight goes too.
    app.hover("role:option[Banana]").unwrap();
    app.hover("role:option[Grapes]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(highlighted(&app), None);
    // The keys' highlight stays as the pointer brushes over it.
    app.hover("role:combobox[Fruit]").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let keys = highlighted(&app).expect("Down highlights a row");
    app.hover(&format!("role:option[{keys}]")).unwrap();
    app.hover("role:combobox[Fruit]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(highlighted(&app), Some(keys));
    app.press_key("Enter").unwrap();
    app.wait_for(&format!("text:/change:{}/", keys.to_lowercase()))
        .unwrap();
}

#[test]
fn a_disabled_row_is_not_chosen() {
    let mut app = start::<Fruit>(true);
    open(&mut app, "Fruit");
    let _ = app.press("role:option[Grapes]");
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("change:grapes"));
}

#[test]
fn the_open_trigger_keeps_the_focus_edge() {
    let mut app = start::<Fruit>(true);
    let styles = watch_styles(&mut app);
    open(&mut app, "Fruit");
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let trigger = app.screen().id("role:combobox[Fruit]").unwrap();
    let style = styles.lock().unwrap().get(&trigger).cloned().unwrap();
    assert_eq!(Some(style.borders.colors[0].0), light(INPUT_BORDER_FOCUS));
}

/// Watches the views' styles: the latest of each.
fn watch_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>> {
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().insert(*id, (**style).clone());
            }
        }
    });
    styles
}

/// The popup (or sheet) of row `selector`: the nearest ancestor with a
/// fill.
fn popup_of(app: &Headless, selector: &str) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id(selector).unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            return parent;
        }
        at = parent;
    }
}

#[test]
fn the_surface_and_its_shadow_reach_the_popup() {
    let mut app = start::<Fruit>(true);
    let styles = watch_styles(&mut app);
    open(&mut app, "Fruit");
    let popup = popup_of(&app, "role:option[Apple]");
    let style = styles.lock().unwrap().get(&popup).cloned().unwrap();
    assert_eq!(Some(style.background_color.0), light(POPOVER));
    let shadows = style
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    assert_eq!(shadows, 2, "tier 3 has two layers: {style:?}");
    // As wide as the trigger, below it, the rows inside `menu-padding`
    // (and the edge).
    let b = bounds(&app, &format!("view:{popup}"));
    let trigger = bounds(&app, "role:combobox[Fruit]");
    assert_eq!(b.size.width, trigger.size.width);
    assert!(b.origin.y > trigger.origin.y + trigger.size.height);
    let row = bounds(&app, "role:option[Apple]");
    assert_eq!((row.origin.x - b.origin.x).0, 5.0);
    // Nothing around it clips it.
    let nodes = app.screen().layout_nodes();
    let mut at = Some(popup);
    while let Some(id) = at {
        let Some(n) = nodes.iter().find(|n| n.id == id) else {
            break;
        };
        assert!(!n.clips || id == popup, "{id:?} clips the popup");
        at = (n.parent != nsh_core::ROOT_ID).then_some(n.parent);
    }
}

/// A select with its value chosen, room above it for the rows before.
#[component]
fn Chosen() -> impl IntoElement {
    view().pt(px(300.0)).pl(px(40.0)).child(
        select()
            .items(fruits())
            .default_value(Some(SharedString::from("carrot")))
            .accessibility_label("Chosen"),
    )
}

#[test]
fn on_a_mac_the_chosen_row_opens_over_the_trigger() {
    let mut app = start::<Chosen>(true);
    open(&mut app, "Chosen");
    let trigger = bounds(&app, "role:combobox[Chosen]");
    let row = bounds(&app, "role:option[Carrot]");
    let middle = |b: nsh_core::geometry::Bounds<Points>| (b.origin.y + b.size.height / 2.0).0;
    assert!(
        (middle(row) - middle(trigger)).abs() <= 1.0,
        "{row:?} {trigger:?}"
    );
}

/// A select in a dark scope that also changes `menu-item-focus`.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(
        theme_scope()
            .appearance(ThemeAppearance::Dark)
            .tokens(ScopeTokens::new().set("menu-item-focus", "#2563eb"))
            .child(
                select()
                    .items(fruits())
                    .cover(Some(false))
                    .accessibility_label("Fruit"),
            ),
    )
}

#[test]
fn a_scope_around_the_select_reaches_its_popup_and_rows() {
    let mut app = start::<Scoped>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let screen = app.screen();
    let row = screen.view_style("role:option[Apple]").unwrap().unwrap();
    assert_eq!(row.background_color, css("#2563eb"));
    let popup = popup_of(&app, "role:option[Apple]");
    let fill = screen
        .view_style(&format!("view:{popup}"))
        .unwrap()
        .unwrap();
    let base = nsh_base::Theme::default().into_tokens();
    let dark = nsh_longbridge::theme::resolve_color_in(&base, &[], true, POPOVER).dark;
    assert_eq!(fill.background_color, Some(nsh_core::Color::from(dark).0));
}

/// A small select open from the start.
#[component]
fn Small() -> impl IntoElement {
    view().child(
        select()
            .size(Size::Xs)
            .items(fruits())
            .default_open(true)
            .accessibility_label("Small"),
    )
}

#[test]
fn touch_screens_get_a_sheet_of_taller_rows() {
    let desktop = start::<Small>(true);
    assert_eq!(size(&desktop, "role:combobox[Small]").1, 24.0);
    assert_eq!(size(&desktop, "role:option[Apple]").1, 20.0);
    let mut touch = start::<Small>(false);
    touch.run_for(Duration::from_millis(600)).unwrap();
    assert_eq!(size(&touch, "role:combobox[Small]").1, 32.0);
    assert_eq!(size(&touch, "role:option[Apple]").1, 44.0);
    let sheet = popup_of(&touch, "role:option[Apple]");
    assert_eq!(size(&touch, &format!("view:{sheet}")).0, 800.0);
}

#[test]
fn the_sheet_moves_with_its_own_motion_alone() {
    // A transition on the sheet would restart on each frame of the motion
    // that slides it and drag it behind: crawling, then jumping in place.
    let transition = |desktop| {
        let mut app = start::<Fruit>(desktop);
        let styles = watch_styles(&mut app);
        open(&mut app, "Fruit");
        app.run_for(Duration::from_millis(600)).unwrap();
        let popup = popup_of(&app, "role:option[Apple]");
        let style = styles.lock().unwrap().get(&popup).cloned().unwrap();
        style.transition.is_some()
    };
    assert!(!transition(false), "the sheet has a transition");
    // The desktop popup keeps its entrance's transitions.
    assert!(transition(true), "the popup has no transition");
}

#[test]
fn the_sheet_is_a_drawer_square_at_the_bottom() {
    // The menu's sheet look, not the popup's: top corners
    // `menu-sheet-radius` (10) and square bottom ones, a top edge alone,
    // no padding on the panel (the list has `menu-sheet-padding`), so it
    // meets the bottom of the window with no corner or line above it.
    let mut app = start::<Fruit>(false);
    let styles = watch_styles(&mut app);
    open(&mut app, "Fruit");
    app.run_for(Duration::from_millis(600)).unwrap();
    let sheet = popup_of(&app, "role:option[Apple]");
    let style = styles.lock().unwrap().get(&sheet).cloned().unwrap();
    let radius = |corner: Option<Points>| corner.unwrap_or(style.border_radius).0;
    let corners = style.corner_radius;
    assert_eq!(radius(corners.top_left), 10.0, "{style:?}");
    assert_eq!(radius(corners.top_right), 10.0, "{style:?}");
    assert_eq!(radius(corners.bottom_left), 0.0, "{style:?}");
    assert_eq!(radius(corners.bottom_right), 0.0, "{style:?}");
    let edges = style.borders.widths;
    assert_eq!(
        [edges.top.0, edges.right.0, edges.bottom.0, edges.left.0],
        [1.0, 0.0, 0.0, 0.0]
    );
    let b = bounds(&app, &format!("view:{sheet}"));
    let row = bounds(&app, "role:option[Apple]");
    assert_eq!((row.origin.x - b.origin.x).0, 8.0);
}

#[test]
fn a_list_whose_rows_fit_does_not_scroll() {
    // `menu-padding` is on the list's scroll view: its content is the
    // padding, the rows and the padding, no more, or the list scrolls by
    // the padding and shows a scroll bar.
    for desktop in [true, false] {
        let mut app = start::<Fruit>(desktop);
        let contents = Arc::new(Mutex::new(HashMap::new()));
        let seen = contents.clone();
        app.observe(move |_, batch| {
            for item in &batch.items {
                if let MountItem::ScrollContent { id, size } = item {
                    seen.lock().unwrap().insert(*id, *size);
                }
            }
        });
        open(&mut app, "Fruit");
        app.run_for(Duration::from_millis(600)).unwrap();
        let list = app.screen().id("role:listbox").unwrap();
        let content = contents.lock().unwrap().get(&list).copied().unwrap();
        let viewport = bounds(&app, "role:listbox").size;
        assert_eq!(content.height, viewport.height, "desktop: {desktop}");
    }
}

/// An invalid select, and one with the app's rows.
#[component]
fn Custom() -> impl IntoElement {
    view()
        .child(
            select()
                .items(fruits())
                .invalid(true)
                .accessibility_label("Plan"),
        )
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("apple")))
                .cover(Some(false))
                .render_item(|entry: &SelectEntry| text(format!("★ {}", entry.title)))
                .accessibility_label("Starred"),
        )
}

/// A select whose trigger says more than its rows, with a value and
/// without one.
#[component]
fn Prefixed() -> impl IntoElement {
    let prefixed = |entry: &SelectEntry| text(format!("Fruit: {}", entry.title));
    view()
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("apple")))
                .cover(Some(false))
                .render_value(prefixed)
                .accessibility_label("Chosen"),
        )
        .child(
            select()
                .items(fruits())
                .placeholder("Pick one")
                .render_value(prefixed)
                .accessibility_label("Unset"),
        )
}

/// `renderValue` draws the trigger's content for the chosen item, follows
/// the value, and leaves the rows and the placeholder alone.
#[test]
fn the_apps_value_shows_in_the_trigger() {
    let mut app = start::<Prefixed>(true);
    assert!(app.shows("Fruit: Apple"));
    assert!(app.shows("Pick one"), "the placeholder is the library's");
    assert!(!app.shows("Fruit: "));
    open(&mut app, "Chosen");
    assert!(app.shows("Banana"), "the rows keep their titles");
    app.press("role:option[Banana]").unwrap();
    app.wait_for("text:Fruit: Banana").unwrap();
    assert!(!app.shows("Fruit: Apple"));
}

#[test]
fn an_invalid_select_says_so() {
    let app = start::<Custom>(true);
    assert!(
        app.screen()
            .accessibility_state("role:combobox[Plan]")
            .unwrap()
            .invalid
    );
}

#[test]
fn the_apps_rows_keep_the_check() {
    let mut app = start::<Custom>(true);
    open(&mut app, "Starred");
    assert!(app.shows("★ Apple"));
    assert_eq!(check_opacity(&app, "Apple"), 1.0);
    assert_eq!(check_opacity(&app, "Banana"), 0.0);
}

/// A select whose `renderItem` draws a second line under one title.
#[component]
fn TwoLines() -> impl IntoElement {
    select()
        .items(fruits())
        .cover(Some(false))
        .render_item(|entry: &SelectEntry| {
            let row = view().flex_col().child(text(entry.title.clone()));
            if entry.value == "banana" {
                row.child(text("Ripe in a week").test_id("second-line"))
            } else {
                row
            }
        })
        .accessibility_label("Lines")
}

/// A row the app draws taller than a line grows with it, keeping a
/// one-line row's space above and below (4 at `md`) as its padding, and
/// pushes the next row down instead of running into it; a one-line row
/// stays `menu-item-height-md`.
#[test]
fn a_row_grows_with_taller_content() {
    let mut app = start::<TwoLines>(true);
    open(&mut app, "Lines");
    assert_eq!(size(&app, "role:option[Apple]").1, 28.0);
    let row = bounds(&app, "role:option[Banana]");
    assert_eq!(
        row.size.height.0, 48.0,
        "two lines of 20, 4 above and below"
    );
    let line = bounds(&app, "id:second-line");
    assert_eq!(
        (row.origin.y + row.size.height - (line.origin.y + line.size.height)).0,
        4.0,
        "the second line inside the row"
    );
    let next = bounds(&app, "role:option[Grapes]");
    assert!(
        next.origin.y >= row.origin.y + row.size.height,
        "the next row starts below it"
    );
    assert_eq!(next.size.height.0, 28.0);
}

/// TSX apps' declarations name the item types (`nsh/base`'s, declared by
/// this library too) and `Select`'s props.
#[test]
fn tsx_gets_the_item_types() {
    let registry = nsh_longbridge::registry();
    assert_eq!(registry.undocumented(), Vec::<String>::new());
    let ts = nsh_core::element::declarations(&registry, &[]);
    for wanted in [
        "export interface SelectItem {",
        "export interface SelectEntry {",
        "items?: (SelectItem)[];",
        "value?: string | null;",
        "renderItem?: (value: SelectEntry) => JSX.Element;",
        "renderValue?: (value: SelectEntry) => JSX.Element;",
    ] {
        assert!(ts.contains(wanted), "{wanted} in:\n{ts}");
    }
}

/// A select with a tooltip, opened from the keyboard.
#[component]
fn Tipped() -> impl IntoElement {
    view().pt(px(100.0)).pl(px(100.0)).child(
        view()
            .self_start()
            .tooltip(tooltip().delay(0.0).child("Hint"))
            .child(
                select()
                    .items(fruits())
                    .cover(Some(false))
                    .accessibility_label("Fruit"),
            ),
    )
}

/// The trigger's tooltip stays hidden while its list is open. On Windows,
/// whose keyboard focus shows a tooltip: on macOS only the pointer does, so
/// Tab would show no tooltip to keep out.
#[test]
fn a_triggers_tooltip_stays_out_of_its_open_list() {
    let mut app = start_on::<Tipped>(Os::Windows);
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Hint"), "the focused trigger's hint");
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:option[Apple]").unwrap());
    assert!(!app.shows("Hint"), "the tooltip shows over the open list");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:option[Apple]").unwrap());
}

/// A long list from a trigger at the bottom of the window.
#[component]
fn Years() -> impl IntoElement {
    let years: Vec<SelectItem> = (0..120)
        .map(|i| {
            let year = (2026 - i).to_string();
            SelectItem::new(year.clone(), year)
        })
        .collect();
    view().pt(px(540.0)).pl(px(40.0)).child(
        select()
            .items(years)
            .cover(Some(false))
            .accessibility_label("Year"),
    )
}

/// The list keeps `popover-margin` (4) from the window's edges, as a
/// popover does.
#[test]
fn the_list_keeps_the_popover_margin_from_the_edges() {
    let mut app = start::<Years>(true);
    open(&mut app, "Year");
    let popup = popup_of(&app, "role:option[2026]");
    let b = bounds(&app, &format!("view:{popup}"));
    assert_eq!(b.origin.y.0, 4.0, "{b:?}");
}

/// A select in a column that stretches its children, one in a centered row
/// beside taller content, and one given a width by its class.
#[component]
fn Layouts() -> impl IntoElement {
    view()
        .w(px(400.0))
        .child(
            select()
                .test_id("in-column")
                .items(fruits())
                .default_value(Some(SharedString::from("apple")))
                .accessibility_label("Column"),
        )
        .child(
            view()
                .test_id("row")
                .flex_row()
                .items_center()
                .child(view().w(px(120.0)).h(px(60.0)))
                .child(
                    select()
                        .test_id("in-row")
                        .items(fruits())
                        .default_value(Some(SharedString::from("apple")))
                        .accessibility_label("Row"),
                ),
        )
        .child(
            select()
                .test_id("classed")
                .items(fruits())
                .app_class(Some("w-[180px]".into()))
                .accessibility_label("Classed"),
        )
}

#[test]
fn a_stretching_column_does_not_widen_it() {
    let app = start::<Layouts>(true);
    let (w, _) = size(&app, "id:in-column");
    assert!(w < 200.0, "as wide as its value, not the column: {w}");
}

#[test]
fn a_row_centers_it_beside_taller_content() {
    let app = start::<Layouts>(true);
    let row = bounds(&app, "id:row");
    let select = bounds(&app, "id:in-row");
    let above = select.origin.y.0 - row.origin.y.0;
    let below = row.size.height.0 - above - select.size.height.0;
    assert_eq!(row.size.height.0, 60.0);
    assert_eq!(above, below, "centered in the row, not at its top");
}

#[test]
fn a_width_class_goes_over_its_own_width() {
    let app = start::<Layouts>(true);
    assert_eq!(size(&app, "id:classed").0, 180.0);
}

/// A searchable, cleanable select (controlled, nothing chosen), a plain
/// one with a value, a disabled cleanable one, writing down what they
/// report.
#[component]
fn Filter() -> impl IntoElement {
    let fruit = signal(None::<SharedString>);
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .child(
            select()
                .test_id("fruit")
                .items(fruits())
                .value(move || fruit.get())
                .searchable(true)
                .cleanable(true)
                .placeholder("Any fruit")
                .accessibility_label("Fruit")
                .app_class(Some("w-[200px]".into()))
                .on_change(move |value: &Option<SharedString>| {
                    note(format!(
                        "change:{}",
                        value.clone().unwrap_or_else(|| "null".into())
                    ));
                    fruit.set(value.clone());
                }),
        )
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("apple")))
                .accessibility_label("Plain")
                .on_change(move |value: &Option<SharedString>| {
                    note(format!(
                        "plain:{}",
                        value.clone().unwrap_or_else(|| "null".into())
                    ));
                }),
        )
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("banana")))
                .cleanable(true)
                .disabled(true)
                .accessibility_label("Locked"),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn typing_in_the_search_field_filters_the_rows_and_their_groups() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    // Its placeholder and name: the library's word.
    assert!(app.screen().matches("text:Search").unwrap());
    assert_eq!(app.screen().count("role:option").unwrap(), 4);
    app.type_text("text:Search", "an").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:option").unwrap(), 1);
    assert!(screen.matches("role:option[Banana]").unwrap());
    assert!(screen.matches("role:header[Fruits]").unwrap());
    // A group without a match goes.
    assert!(!screen.matches("role:header[Vegetables]").unwrap());
}

#[test]
fn the_search_field_has_the_keys_and_moves_the_highlight() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    // Focused on opening: a key types into it. Every title holds an `a`;
    // the first enabled match is highlighted.
    app.press_key("a").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 4);
    let first = app.screen().view_style("role:option[Apple]").unwrap();
    assert_eq!(first.unwrap().background_color, light(MENU_ITEM_FOCUS));
    // Down moves the highlight while the field keeps the focus; Return
    // chooses.
    app.press_key("ArrowDown").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:/log:change:banana/").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
}

#[test]
fn a_search_that_matches_nothing_says_so() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    app.type_text("text:Search", "zzz").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 0);
    assert!(app.shows("No items found."));
}

/// The empty words sit 12 from the search field's line and from the
/// surface's bottom edge (inside its edge), as Combobox's do.
#[test]
fn the_empty_words_sit_12_below_the_search_and_above_the_edge() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    app.type_text("text:Search", "zzz").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let words = bounds(&app, "text:No items found.");
    let popup = bounds(
        &app,
        &format!("view:{}", popup_of(&app, "text:No items found.")),
    );
    // The search field: a band 32 tall, its line along its bottom.
    let search = bounds(&app, "text:zzz");
    let bottom = popup.origin.y + popup.size.height - words.origin.y - words.size.height;
    // The popup's edge (1) under the words.
    assert_eq!(bottom.0, 12.0 + 1.0);
    assert_eq!(
        (words.origin.y - search.origin.y - search.size.height).0,
        12.0
    );
}

#[test]
fn escape_closes_the_list_and_the_next_opening_starts_empty() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    app.type_text("text:Search", "an").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
    open(&mut app, "Fruit");
    assert_eq!(app.screen().count("role:option").unwrap(), 4);
}

#[test]
fn the_search_field_is_a_band_as_tall_as_the_trigger() {
    let mut app = start::<Filter>(true);
    open(&mut app, "Fruit");
    let popup = popup_of(&app, "role:option[Apple]");
    let surface = bounds(&app, &format!("view:{popup}"));
    let field = bounds(&app, "text:Search");
    // `input-height-md`, across the surface inside its edge, at its top.
    assert_eq!(field.size.height.0, 32.0);
    assert_eq!(field.size.width.0, surface.size.width.0 - 2.0);
    assert_eq!(field.origin.y.0, surface.origin.y.0 + 1.0);
    let row = bounds(&app, "role:option[Apple]");
    assert!(row.origin.y.0 >= field.origin.y.0 + 32.0);
}

/// The searchable select's clear button.
const CLEAR: &str = "id:fruit >> role:button[Clear]";

#[test]
fn the_clear_button_shows_with_a_value_and_clears_it() {
    let mut app = start::<Filter>(true);
    assert!(!app.screen().matches(CLEAR).unwrap());
    open(&mut app, "Fruit");
    app.press("role:option[Carrot]").unwrap();
    app.wait_for("text:/log:change:carrot/").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    // A square of the trigger's height less 8 at its end, inset 4.
    let trigger = bounds(&app, "role:combobox[Fruit]");
    let clear = bounds(&app, CLEAR);
    assert_eq!((clear.size.width.0, clear.size.height.0), (24.0, 24.0));
    let end = |b: nsh_core::geometry::Bounds<Points>| (b.origin.x + b.size.width).0;
    assert_eq!(end(trigger) - end(clear), 4.0);
    assert_eq!(clear.origin.y.0 - trigger.origin.y.0, 4.0);
    // The chevron gives it its place.
    assert_eq!(last_opacity(&app, "role:combobox[Fruit]"), 0.0);
    app.press(CLEAR).unwrap();
    app.wait_for("text:/change:carrot,change:null/").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Any fruit"));
    assert!(!app.screen().matches("role:listbox").unwrap());
    assert!(!app.screen().matches(CLEAR).unwrap());
    assert_eq!(last_opacity(&app, "role:combobox[Fruit]"), 1.0);
    // The focus went to the trigger: Down opens the list.
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:listbox").unwrap());
}

/// Held, the clear button keeps the hover's fill (a touch screen's only
/// feedback) and sinks as a small control, as Combobox's buttons do.
#[test]
fn a_held_clear_button_shows_the_press() {
    for desktop in [true, false] {
        let (mut app, styles) = start_styled::<Filter>(desktop);
        open(&mut app, "Fruit");
        app.press("role:option[Carrot]").unwrap();
        app.wait_for("text:/log:change:carrot/").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        let clear = app.screen().id(CLEAR).unwrap();
        app.engine()
            .control()
            .set_states(clear, nsh_core::tailwind::state::PRESSED);
        app.run_for(Duration::from_millis(50)).unwrap();
        let held = styles.lock().unwrap().get(&clear).cloned().unwrap();
        assert_eq!(
            Some(held.background_color.0),
            light(BUTTON_GHOST_HOVER),
            "desktop {desktop}"
        );
        assert!(
            format!("{:?}", held.transform).contains("0.9"),
            "desktop {desktop}: {:?}",
            held.transform
        );
    }
}

#[test]
fn delete_and_backspace_clear_the_focused_trigger_when_cleanable() {
    let mut app = start::<Filter>(true);
    app.press_key("Tab").unwrap();
    // Typeahead on the closed trigger chooses.
    app.press_key("b").unwrap();
    app.wait_for("text:/log:change:banana/").unwrap();
    app.press_key("Backspace").unwrap();
    app.wait_for("text:/change:banana,change:null/").unwrap();
    // Nothing chosen: nothing to clear.
    app.press_key("Delete").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("log:change:banana,change:null"));
    // A select that is not cleanable ignores them.
    app.press_key("Tab").unwrap();
    app.press_key("Backspace").unwrap();
    app.press_key("Delete").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("plain:null"));
}

#[test]
fn a_disabled_selects_clear_button_is_dimmed_and_does_nothing() {
    let mut app = start::<Filter>(true);
    // Only the disabled select has a value, so one clear button.
    let screen = app.screen();
    assert_eq!(screen.count("role:button[Clear]").unwrap(), 1);
    let style = screen.view_style("role:button[Clear]").unwrap().unwrap();
    assert_eq!(style.opacity, 0.5);
    let _ = app.press("role:button[Clear]");
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Banana"));
}

/// The opacity of `selector`'s deepest last descendant (a trigger's
/// chevron).
fn last_opacity(app: &Headless, selector: &str) -> f32 {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let mut at = screen.id(selector).unwrap();
    let mut opacity = 1.0;
    loop {
        let Some(last) = nodes.iter().rfind(|n| n.parent == at) else {
            return opacity;
        };
        if let Some(style) = screen.view_style(&format!("view:{}", last.id)).unwrap() {
            opacity = style.opacity;
        }
        at = last.id;
    }
}

/// Thousands of options, searchable, one chosen in the middle, with room
/// above it.
#[component]
fn Thousands() -> impl IntoElement {
    let items: Vec<SelectItem> = (0..5000)
        .map(|i| SelectItem::new(i.to_string(), format!("Item {i}")))
        .collect();
    view().pt(px(200.0)).pl(px(40.0)).child(
        select()
            .items(items)
            .default_value(Some(SharedString::from("2500")))
            .searchable(true)
            .search_placeholder("Search items")
            .empty(text("No item matches."))
            .accessibility_label("Item"),
    )
}

#[test]
fn a_searchable_list_of_thousands_opens_below_capped_and_virtualized() {
    let mut app = start::<Thousands>(true);
    open(&mut app, "Item");
    let trigger = bounds(&app, "role:combobox[Item]");
    let popup = popup_of(&app, "role:option[Item 2500]");
    let b = bounds(&app, &format!("view:{popup}"));
    // Below the trigger on macOS too, not over it.
    assert!(
        b.origin.y > trigger.origin.y + trigger.size.height,
        "{b:?} {trigger:?}"
    );
    // The search field, the capped list (`select-list-max-height`) and the
    // edge.
    assert!(b.size.height.0 <= 32.0 + 348.0 + 2.0, "{b:?}");
    assert!(app.screen().count("role:option").unwrap() < 60);
    app.type_text("text:Search items", "4999").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    assert!(app.screen().matches("role:option[Item 4999]").unwrap());
    app.type_text("text:4999", "x").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("No item matches."));
}

/// A searchable select open from the start.
#[component]
fn SearchSheet() -> impl IntoElement {
    view().child(
        select()
            .items(fruits())
            .searchable(true)
            .default_open(true)
            .accessibility_label("Sheet"),
    )
}

#[test]
fn a_touch_screens_search_field_is_a_rows_height_and_the_list_is_not_capped() {
    let mut touch = start::<SearchSheet>(false);
    touch.run_for(Duration::from_millis(600)).unwrap();
    // `menu-item-height-md` on a touch screen.
    assert_eq!(size(&touch, "text:Search").1, 44.0);
    let sheet = popup_of(&touch, "role:option[Apple]");
    assert_eq!(size(&touch, &format!("view:{sheet}")).0, 800.0);
}

/// A searchable select with ids on its root, its trigger and its search
/// field.
#[component]
fn Ids() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).child(
        select()
            .test_id("fruit")
            .trigger_test_id("fruit-trigger")
            .search_test_id("fruit-search")
            .items(fruits())
            .searchable(true)
            .accessibility_label("Fruit")
            .app_class(Some("w-[200px]".into())),
    )
}

#[test]
fn tests_find_the_trigger_and_the_search_field_by_their_ids() {
    let mut app = start::<Ids>(true);
    let screen = app.screen();
    // The trigger's id is the combobox's; the root keeps its own.
    let trigger = screen.id("id:fruit-trigger").unwrap();
    assert_eq!(trigger, screen.id("role:combobox[Fruit]").unwrap());
    assert_ne!(trigger, screen.id("id:fruit").unwrap());
    app.press("id:fruit-trigger").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:listbox").unwrap());
    app.type_text("id:fruit-search", "an").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:option").unwrap(), 1);
    assert!(screen.matches("role:option[Banana]").unwrap());
}

/// TSX apps' declarations have the search and clear props.
#[test]
fn tsx_gets_the_search_and_clear_props() {
    let registry = nsh_longbridge::registry();
    let ts = nsh_core::element::declarations(&registry, &[]);
    for wanted in [
        "searchable?: boolean;",
        "searchPlaceholder?: string",
        "cleanable?: boolean;",
        "searchClass?: string",
    ] {
        assert!(ts.contains(wanted), "{wanted} in:\n{ts}");
    }
}

const LONG: &str = "Every hour (Enterprise plan only)";

/// A narrow select with a title longer than it, a wide one with short
/// titles, and the long title alone at a row's size, as wide as it reads.
#[component]
fn Widths() -> impl IntoElement {
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .gap(px(8.0))
        .child(
            text(LONG)
                .test_id("ruler")
                .text_size(px(14.0))
                .line_height(px(20.0))
                .whitespace_nowrap(),
        )
        .child(
            select()
                .items(vec![
                    SelectItem::new("hourly", "Hourly"),
                    SelectItem::new("enterprise", LONG),
                ])
                .accessibility_label("Narrow")
                .app_class(Some("w-[120px]".into())),
        )
        .child(
            select()
                .items(vec![SelectItem::new("a", "A"), SelectItem::new("b", "B")])
                .accessibility_label("Wide")
                .app_class(Some("w-[240px]".into())),
        )
}

/// The list grows past a narrow trigger to show its longest title whole,
/// its start edge still on the trigger's; with short titles it is as wide
/// as the trigger, never narrower.
#[test]
fn the_list_fits_its_longest_title_and_is_never_narrower_than_the_trigger() {
    let mut app = start::<Widths>(true);
    open(&mut app, "Narrow");
    let trigger = bounds(&app, "role:combobox[Narrow]");
    let popup = bounds(
        &app,
        &format!("view:{}", popup_of(&app, "role:option[Hourly]")),
    );
    assert_eq!(
        popup.origin.x, trigger.origin.x,
        "on the trigger's start edge"
    );
    assert!(popup.size.width > trigger.size.width, "{popup:?}");
    // The title is not cut: at least as wide as it reads alone.
    let title = bounds(&app, &format!("role:option[{LONG}] >> text:{LONG}"));
    let whole = bounds(&app, "id:ruler");
    assert!(
        title.size.width >= whole.size.width,
        "{title:?}, whole {whole:?}"
    );
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    open(&mut app, "Wide");
    let trigger = bounds(&app, "role:combobox[Wide]");
    let popup = bounds(&app, &format!("view:{}", popup_of(&app, "role:option[A]")));
    assert_eq!(popup.origin.x, trigger.origin.x);
    assert_eq!(popup.size.width, trigger.size.width);
}

/// Only the chosen row makes room for its check: a long title on a row
/// not chosen takes the check's room, so the list is narrower by it than
/// while that row is chosen, and its title is whole either way.
#[test]
fn only_the_chosen_row_makes_room_for_the_check() {
    let mut app = start::<Widths>(true);
    let popup_width = |app: &Headless| {
        bounds(
            app,
            &format!("view:{}", popup_of(app, "role:option[Hourly]")),
        )
        .size
        .width
    };
    let whole = bounds(&app, "id:ruler").size.width;
    let title = |app: &Headless| {
        bounds(app, &format!("role:option[{LONG}] >> text:{LONG}"))
            .size
            .width
    };
    open(&mut app, "Narrow");
    let unchosen = popup_width(&app);
    assert!(title(&app) >= whole);
    app.press(&format!("role:option[{LONG}]")).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    open(&mut app, "Narrow");
    let chosen = popup_width(&app);
    assert!(title(&app) >= whole);
    // `menu-item-end-gap` and the check's side (`md`): 8 + 16.
    assert_eq!(chosen.0 - unchosen.0, 24.0, "{unchosen:?} → {chosen:?}");
}

/// Opened from the keys, the trigger keeps the focus edge but draws no
/// ring, which would fill the 4 points to the list; closed with the focus
/// kept, the ring is back.
#[test]
fn no_focus_ring_is_drawn_while_the_list_is_open() {
    let (mut app, styles) = start_styled::<Fruit>(true);
    let ring = |s: &nsh_core::ViewStyle| {
        s.effects
            .as_ref()
            .and_then(|e| e.box_shadows.iter().find(|b| b.spread > px(0.0)))
            .map(|b| b.color.0 & 0xff)
    };
    let trigger = |app: &Headless| common::style(app, &styles, "role:combobox[Fruit]");
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let focused = trigger(&app);
    assert!(ring(&focused).is_some_and(|alpha| alpha > 0), "{focused:?}");
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:listbox").unwrap());
    let open = trigger(&app);
    assert_eq!(Some(open.borders.colors[0].0), light(INPUT_BORDER_FOCUS));
    assert_eq!(ring(&open).unwrap_or(0), 0, "{open:?}");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
    let closed = trigger(&app);
    assert!(ring(&closed).is_some_and(|alpha| alpha > 0), "{closed:?}");
}

/// A select with the field look and one in a frame something else draws.
#[component]
fn Bare() -> impl IntoElement {
    let chosen = signal(None::<SharedString>);
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            select()
                .items(fruits())
                .default_value(Some(SharedString::from("apple")))
                .accessibility_label("Framed"),
        )
        .child(
            select()
                .items(fruits())
                .variant(nsh_longbridge::InputVariant::Unstyled)
                .default_value(Some(SharedString::from("apple")))
                .accessibility_label("Bare")
                .on_change(move |value: &Option<SharedString>| chosen.set(value.clone())),
        )
        .child(text(move || {
            format!("chosen:{}", chosen.get().unwrap_or_default())
        }))
}

/// Unstyled, the trigger has no frame of its own: no edge, corners or
/// padding; it keeps the height, the role, the keys and the list.
#[test]
fn an_unstyled_select_draws_no_frame_and_keeps_its_behavior() {
    let (mut app, styles) = start_styled::<Bare>(true);
    let style = |app: &Headless, name: &str| {
        let id = app.screen().id(&format!("role:combobox[{name}]")).unwrap();
        styles.lock().unwrap().get(&id).cloned()
    };
    let framed = style(&app, "Framed").unwrap();
    assert!(framed.border_radius.0 > 0.0);
    assert!(framed.borders.widths.top.0 > 0.0);
    let bare = style(&app, "Bare");
    assert!(bare.as_ref().is_none_or(|s| s.border_radius.0 == 0.0));
    assert!(bare.as_ref().is_none_or(|s| s.borders.widths.top.0 == 0.0));
    // The same height; narrower by the padding and edges it lacks.
    assert_eq!(size(&app, "role:combobox[Bare]").1, 32.0);
    assert!(size(&app, "role:combobox[Bare]").0 + 16.0 <= size(&app, "role:combobox[Framed]").0);
    // From the keyboard: Tab past the framed one, open, choose.
    app.press_key("Tab").unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:option[Banana]").unwrap());
    app.press_key("ArrowDown").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:/chosen:banana/").unwrap();
}

/// Two of them: one as it is, one with `ring-inset` in its `triggerClass`
/// (which draws the trigger's focus ring inside its edge).
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(select().items(fruits()).accessibility_label("Outside"))
        .child(
            select()
                .items(fruits())
                .accessibility_label("Inside")
                .trigger_class(Some("ring-inset".into())),
        )
}

#[test]
fn a_ring_inset_class_draws_the_triggers_ring_within_its_edge() {
    let (mut app, styles) = start_styled::<FocusRings>(true);
    common::assert_rings_outside_then_inside(&mut app, &styles, |app, name| {
        app.screen().id(&format!("role:combobox[{name}]")).unwrap()
    });
}

/// A select in an open dialog, writing down the dialog's cancels and the
/// choices.
#[component]
fn InDialog() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    view()
        .child(
            dialog()
                .default_open(true)
                .on_cancel(move || log.update(|l| l.push("dialog-cancel".into())))
                .child(
                    dialog_content()
                        .child(dialog_title().child("Pick a fruit"))
                        .child(
                            select()
                                .items(fruits())
                                .placeholder("Select a fruit")
                                .accessibility_label("Fruit")
                                .on_change(move |value: &Option<SharedString>| {
                                    let entry =
                                        format!("change:{}", value.clone().unwrap_or_default());
                                    log.update(|l| l.push(entry));
                                }),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// In a dialog, the list is presented over it; Escape closes the list
/// only, the focus back on the trigger (Return opens it again); a row
/// chooses and the dialog stays; the next Escape closes the dialog.
#[test]
fn in_a_dialog_the_list_is_on_top_and_escape_closes_it_first() {
    let mut app = start::<InDialog>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    // The dialog gave its first control, the trigger, the focus.
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:option[Banana]").unwrap());
    assert!(
        drawn_over(&app, "role:option[Banana]", "text:Pick a fruit"),
        "the list is presented over the dialog"
    );

    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:option[Banana]").unwrap());
    assert!(app.shows("Pick a fruit"), "the dialog stays");
    assert!(app.shows("log:"), "and was not cancelled");
    assert!(!app.shows("dialog-cancel"));

    // The focus is back on the trigger: Return opens the list again.
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press("role:option[Banana]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("log:change:banana"));
    assert!(app.shows("Pick a fruit"));

    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.shows("Pick a fruit"),
        "the next Escape closes the dialog"
    );
    assert!(app.shows("log:change:banana,dialog-cancel"));
}

/// Every drawing's ops, by node, as text.
fn watch_drawings(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, String>>> {
    let drawings = Arc::new(Mutex::new(HashMap::new()));
    let seen = drawings.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Canvas { id, drawing } = item {
                seen.lock()
                    .unwrap()
                    .insert(*id, format!("{:?}", drawing.ops));
            }
        }
    });
    drawings
}

/// A closed select in a scope with the host's select tokens.
#[component]
fn HostSelect() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("select-trigger-icon", 1)
                    .set("select-cover", 2),
            )
            .child(
                select()
                    .items(fruits())
                    .default_value(Some(SharedString::from("carrot")))
                    .accessibility_label("Chosen"),
            ),
    )
}

/// `select-trigger-icon` 1 draws the trigger's chevrons up and down
/// (lucide's `chevrons-up-down`, from 7,15 and 7,9); `select-cover` 2 opens
/// a macOS list below the trigger rather than over it.
#[test]
fn a_selects_trigger_icon_and_list_follow_the_hosts_tokens() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<HostSelect>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let drawings = watch_drawings(&mut app);
    app.first_render().unwrap();
    let drawn = drawings
        .lock()
        .unwrap()
        .values()
        .cloned()
        .collect::<Vec<_>>();
    assert!(
        drawn
            .iter()
            .any(|ops| ops.contains("MoveTo(Const(7.0), Const(15.0))")
                && ops.contains("MoveTo(Const(7.0), Const(9.0))"))
    );
    assert!(
        !drawn
            .iter()
            .any(|ops| ops.contains("MoveTo(Const(6.0), Const(9.0))"))
    );
    open(&mut app, "Chosen");
    let trigger = bounds(&app, "role:combobox[Chosen]");
    let row = bounds(&app, "role:option[Apple]");
    assert!(
        row.origin.y >= trigger.origin.y + trigger.size.height,
        "below"
    );
}

/// A select whose value is chosen, in a scope putting checks at the start.
#[component]
fn CheckFirst() -> impl IntoElement {
    view().pt(px(300.0)).pl(px(40.0)).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("menu-item-check-side", 1))
            .child(
                select()
                    .items(fruits())
                    .default_value(Some(SharedString::from("carrot")))
                    .accessibility_label("Chosen"),
            ),
    )
}

/// `menu-item-check-side` 1: the chosen row's check before its title.
#[test]
fn check_side_1_puts_a_rows_check_before_its_title() {
    let mut app = start::<CheckFirst>(true);
    open(&mut app, "Chosen");
    let row = bounds(&app, "role:option[Carrot]");
    let title = bounds(&app, "role:option[Carrot] >> text:Carrot");
    // The check (16) and the gap (8) before the title.
    assert_eq!(
        title.origin.x.0 - row.origin.x.0,
        8.0 + 16.0 + 8.0,
        "{row:?} {title:?}"
    );
}

/// `menu-item-check-side` 1: every row keeps the check's room before its
/// title, so the titles of chosen and other rows line up.
#[test]
fn check_side_1_lines_up_the_titles_of_chosen_and_other_rows() {
    let mut app = start::<CheckFirst>(true);
    open(&mut app, "Chosen");
    let chosen = bounds(&app, "role:option[Carrot] >> text:Carrot");
    let other = bounds(&app, "role:option[Apple] >> text:Apple");
    assert_eq!(chosen.origin.x, other.origin.x, "{chosen:?} {other:?}");
}

/// Selects in scopes setting `select-cover`, each with Carrot chosen: 1
/// (over the trigger) left to the token, 2 (on a side) with `cover`
/// true, and 1 with `searchable`.
#[component]
fn CoverChoices() -> impl IntoElement {
    let one = |cover: u8, label: &'static str| {
        theme_scope()
            .tokens(ScopeTokens::new().set("select-cover", cover))
            .child(
                select()
                    .items(fruits())
                    .default_value(Some(SharedString::from("carrot")))
                    .accessibility_label(label),
            )
    };
    view()
        .pt(px(200.0))
        .pl(px(40.0))
        .gap(px(40.0))
        .items_start()
        .child(one(1, "Token"))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("select-cover", 2))
                .child(
                    select()
                        .items(fruits())
                        .default_value(Some(SharedString::from("carrot")))
                        .cover(Some(true))
                        .accessibility_label("Prop"),
                ),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("select-cover", 1))
                .child(
                    select()
                        .items(fruits())
                        .default_value(Some(SharedString::from("carrot")))
                        .searchable(true)
                        .accessibility_label("Search"),
                ),
        )
}

/// Whether the open list's chosen row (Carrot) lies over the trigger
/// `name`.
fn covers(app: &Headless, name: &str) -> bool {
    let trigger = bounds(app, &format!("role:combobox[{name}]"));
    let row = bounds(app, "role:option[Carrot]");
    row.origin.y < trigger.origin.y + trigger.size.height
        && row.origin.y + row.size.height > trigger.origin.y
}

/// On Windows, whose lists open on a side of their trigger:
/// `select-cover` 1 puts the chosen row over the trigger; `cover` given
/// wins over the token; a searchable list opens on a side whatever the
/// token, its field first.
#[test]
fn select_cover_the_cover_prop_and_searchable_choose_where_the_list_opens() {
    let mut app = start_on::<CoverChoices>(Os::Windows);
    for (name, over) in [("Token", true), ("Prop", true), ("Search", false)] {
        open(&mut app, name);
        assert_eq!(covers(&app, name), over, "{name}");
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
    }
}

/// A select open from the start under `tokens`.
fn opened(tokens: ScopeTokens) -> impl IntoElement {
    view().child(
        theme_scope().tokens(tokens).child(
            select()
                .items(fruits())
                .default_value(Some("apple".into()))
                .default_open(true)
                .cover(Some(false))
                .accessibility_label("Fruit"),
        ),
    )
}

#[component]
fn RowsAsTheyAre() -> impl IntoElement {
    opened(ScopeTokens::new())
}

/// A phone app's rows: medium titles, a 20 check, a line under each row.
#[component]
fn RowsOfAPhone() -> impl IntoElement {
    opened(
        ScopeTokens::new()
            .set("menu-item-font-weight", 500)
            .set("menu-item-check-size-md", 20)
            .set("menu-item-separator", "#ff0000"),
    )
}

/// The size of the check on row `name` and the lines drawn in it: the
/// views of no children filled with `color`.
fn check_and_lines(app: &Headless, name: &str, color: Option<u32>) -> ((f32, f32), usize) {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let row = screen.id(&format!("role:option[{name}]")).unwrap();
    let mut inside = vec![row];
    let mut i = 0;
    while i < inside.len() {
        let at = inside[i];
        inside.extend(nodes.iter().filter(|n| n.parent == at).map(|n| n.id));
        i += 1;
    }
    let check = nodes
        .iter()
        .filter(|n| inside.contains(&n.id) && !matches!(n.kind, ViewKind::View | ViewKind::Text))
        .find(|n| n.bounds.size.width > px(0.0))
        .map_or((0.0, 0.0), |n| {
            (n.bounds.size.width.0, n.bounds.size.height.0)
        });
    let lines = inside
        .iter()
        .filter(|id| {
            screen
                .view_style(&format!("view:{id}"))
                .unwrap()
                .is_some_and(|s| s.background_color == color)
        })
        .count();
    (check, lines)
}

/// The row tokens' defaults keep the rows as they were: regular titles,
/// the check `icon-size-md` (16), no line between the rows.
#[test]
fn the_row_tokens_keep_the_rows_as_they_were() {
    let app = start::<RowsAsTheyAre>(true);
    let weight = app
        .screen()
        .span_style("role:option[Apple] >> text:Apple")
        .unwrap()
        .font_weight;
    assert_eq!(weight, 400);
    let (check, lines) = check_and_lines(&app, "Apple", css("#ff0000"));
    assert_eq!(check, (16.0, 16.0));
    assert_eq!(lines, 0);
}

/// A theme's row tokens: the titles' weight, the check's size and a line
/// under every row but the last, from the title's start to the row's end,
/// on its bottom edge.
#[test]
fn the_row_tokens_set_the_weight_the_check_and_a_line_between_rows() {
    let app = start::<RowsOfAPhone>(true);
    let weight = app
        .screen()
        .span_style("role:option[Apple] >> text:Apple")
        .unwrap()
        .font_weight;
    assert_eq!(weight, 500);
    let red = css("#ff0000");
    let (check, lines) = check_and_lines(&app, "Apple", red);
    assert_eq!(check, (20.0, 20.0));
    assert_eq!(lines, 1);
    assert_eq!(check_and_lines(&app, "Carrot", red).1, 0, "the last row");
    let screen = app.screen();
    let row = bounds(&app, "role:option[Banana]");
    let title = bounds(&app, "role:option[Banana] >> text:Banana");
    let line = screen
        .layout_nodes()
        .into_iter()
        .filter(|n| {
            screen
                .view_style(&format!("view:{}", n.id))
                .unwrap()
                .is_some_and(|s| s.background_color == red)
        })
        .map(|n| n.bounds)
        .find(|b| b.origin.y >= row.origin.y && b.origin.y < row.origin.y + row.size.height)
        .unwrap();
    assert_eq!(line.origin.x, title.origin.x, "{line:?} {title:?}");
    assert_eq!(
        line.origin.x + line.size.width,
        row.origin.x + row.size.width
    );
    assert_eq!(
        line.origin.y + line.size.height,
        row.origin.y + row.size.height
    );
    assert_eq!(line.size.height.0, 1.0);
}

#[component]
fn AlwaysASheet() -> impl IntoElement {
    opened(ScopeTokens::new().set("menu-list-presentation", 2))
}

#[component]
fn AlwaysAPopup() -> impl IntoElement {
    opened(ScopeTokens::new().set("menu-list-presentation", 1))
}

/// The space between the list's surface and its first row: `menu-padding`
/// (4) in a popup, `menu-sheet-padding` (8) in a sheet, inside the edge.
fn first_row_inset(app: &Headless) -> f32 {
    let popup = popup_of(app, "role:option[Apple]");
    let surface = bounds(app, &format!("view:{popup}"));
    let header = bounds(app, "role:header[Fruits]");
    (header.origin.y - surface.origin.y).0
}

/// `menu-list-presentation` picks the look of the list whatever the device: 0
/// (the default) a popup on a desktop and a sheet on a touch screen, 1
/// always the popup's, 2 always the sheet's.
#[test]
fn list_presentation_picks_the_lists_look() {
    let desktop = start::<RowsAsTheyAre>(true);
    let mut touch = start::<RowsAsTheyAre>(false);
    touch.run_for(Duration::from_millis(600)).unwrap();
    let popup = first_row_inset(&desktop);
    let sheet = first_row_inset(&touch);
    assert_eq!(sheet - popup, 4.0, "popup {popup}, sheet {sheet}");
    assert_eq!(first_row_inset(&start::<AlwaysASheet>(true)), sheet);
    let mut touch_popup = start::<AlwaysAPopup>(false);
    touch_popup.run_for(Duration::from_millis(600)).unwrap();
    assert_eq!(first_row_inset(&touch_popup), popup);
}

/// The chosen row's check: the node in row `name` that is neither a view
/// nor a text, laid out.
fn check_of(app: &Headless, name: &str) -> NodeId {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let row = screen.id(&format!("role:option[{name}]")).unwrap();
    let mut inside = vec![row];
    let mut i = 0;
    while i < inside.len() {
        let at = inside[i];
        inside.extend(nodes.iter().filter(|n| n.parent == at).map(|n| n.id));
        i += 1;
    }
    nodes
        .iter()
        .find(|n| {
            inside.contains(&n.id)
                && !matches!(n.kind, ViewKind::View | ViewKind::Text)
                && n.bounds.size.width > px(0.0)
        })
        .unwrap()
        .id
}

#[component]
fn PrimaryCheck() -> impl IntoElement {
    opened(ScopeTokens::new().set("menu-item-check-foreground", "#ff0000"))
}

/// The check of a chosen row at rest strokes in
/// `menu-item-check-foreground`: `popover-foreground`, the row's text, by
/// default; a theme's color in its place. The highlight is moved off the
/// chosen row first (it opens highlighted).
#[test]
fn the_check_takes_its_color_from_menu_item_check_foreground() {
    use nsh_longbridge::theme::semantic::POPOVER_FOREGROUND;
    let at_rest = |(mut app, strokes): (Headless, common::Strokes)| {
        app.press_key("ArrowDown").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();
        let check = format!("view:{}", check_of(&app, "Apple"));
        common::stroke(&app, &strokes, &check)
    };
    assert_eq!(
        at_rest(common::start_dark::<RowsAsTheyAre>()),
        common::dark(POPOVER_FOREGROUND)
    );
    assert_eq!(
        Some(at_rest(common::start_dark::<PrimaryCheck>()).0),
        css("#ff0000")
    );
}

#[component]
fn LitCheck() -> impl IntoElement {
    opened(
        ScopeTokens::new()
            .set("menu-item-check-foreground", "#ff0000")
            .set("menu-item-check-focus-foreground", "#00ff00"),
    )
}

/// On the highlighted row (`nsh/base` projects focus on it, as the chosen
/// row is when the list opens), the check strokes in
/// `menu-item-check-focus-foreground`, as the row's title takes the
/// highlight's color.
#[test]
fn the_highlighted_rows_check_takes_menu_item_check_focus_foreground() {
    let (app, strokes) = common::start_dark::<LitCheck>();
    let check = format!("view:{}", check_of(&app, "Apple"));
    assert_eq!(
        Some(common::stroke(&app, &strokes, &check).0),
        css("#00ff00")
    );
}

/// `menu-list-presentation` reaches `nsh/base`'s `presentation`, not only
/// the look: 2 shows the list as a sheet across a desktop's window, 1 as a
/// popup on a touch screen.
#[test]
fn list_presentation_reaches_nsh_bases_presentation() {
    let app = start::<AlwaysASheet>(true);
    let sheet = popup_of(&app, "role:option[Apple]");
    assert_eq!(size(&app, &format!("view:{sheet}")).0, 800.0);
    let mut app = start::<AlwaysAPopup>(false);
    app.run_for(Duration::from_millis(600)).unwrap();
    let popup = popup_of(&app, "role:option[Apple]");
    assert!(size(&app, &format!("view:{popup}")).0 < 800.0);
}
