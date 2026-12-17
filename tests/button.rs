//! `Button` in a headless engine: presses and their data, the
//! focus coming and going, the disabled, loading, selected and expanded
//! states, what screen readers get, pointer and touch sizes and the press
//! area, the gap between an icon and its label at each size, a scope's
//! tokens reaching its look, and its children: a string in the `label`
//! part, an element (an icon) as it is, beside it.

mod common;

use common::{assert_beside_words, assert_strut_fits_words};
use nsh_core::{Color, NodeId, Size as Viewport, platform::Os, prelude::*, tailwind::state};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ButtonVariant, IconName, PressEvent, ScopeTokens, Size, button, icon, table, table_body,
    table_cell, table_row, theme_scope,
};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    if desktop {
        config.environment.os = Os::MacOs;
    } else {
        config.environment.os = Os::Ios;
    }
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// A plain button, a disabled one, a loading one and an icon-only one
/// loading without a label, each counting its presses.
#[component]
fn Buttons() -> impl IntoElement {
    let presses = signal(0u32);
    let disabled = signal(0u32);
    let loading = signal(0u32);
    view()
        .child(
            button()
                .on_press(move |_: &_| presses.update(|n| *n += 1))
                .child("Save"),
        )
        .child(
            button()
                .disabled(true)
                .on_press(move |_: &_| disabled.update(|n| *n += 1))
                .child("Disabled"),
        )
        .child(
            button()
                .loading(true)
                .on_press(move |_: &_| loading.update(|n| *n += 1))
                .child("Saving"),
        )
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .icon_only(true)
                .icon(IconName::Plus)
                .loading(true),
        )
        .child(text(move || {
            format!(
                "presses:{} disabled:{} loading:{}",
                presses.get(),
                disabled.get(),
                loading.get()
            )
        }))
}

#[test]
fn a_press_reaches_on_press() {
    let mut app = start::<Buttons>(true);
    app.press("text:Save").unwrap();
    app.wait_for("text:presses:1 disabled:0 loading:0").unwrap();
}

#[test]
fn disabled_and_loading_buttons_do_not_press() {
    let mut app = start::<Buttons>(true);
    assert!(!app.screen().enabled("role:button[Disabled]").unwrap());
    let _ = app.press("text:Disabled");
    let _ = app.press("text:Saving");
    app.press("text:Save").unwrap();
    app.wait_for("text:presses:1 disabled:0 loading:0").unwrap();
}

#[test]
fn screen_readers_get_the_role_and_states() {
    let app = start::<Buttons>(true);
    let screen = app.screen();
    assert!(screen.matches("role:button[Save]").unwrap());
    assert!(
        screen
            .accessibility_state("role:button[Disabled]")
            .unwrap()
            .disabled
    );
    let saving = screen.accessibility_state("role:button[Saving]").unwrap();
    assert!(saving.busy && !saving.disabled);
    // An icon-only button loading without a label is named by `labels`.
    assert!(
        screen
            .accessibility_state("role:button[Loading]")
            .unwrap()
            .busy
    );
}

/// A medium button and an extra small one.
#[component]
fn Sizes() -> impl IntoElement {
    view()
        .items_start()
        .child(button().child("Medium"))
        .child(button().size(Size::Xs).child("Small"))
}

fn height(app: &Headless, selector: &str) -> f32 {
    app.screen()
        .layout(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .bounds
        .size
        .height
        .0
}

#[test]
fn touch_screens_get_taller_buttons() {
    let desktop = start::<Sizes>(true);
    assert_eq!(height(&desktop, "role:button[Medium]"), 32.0);
    assert_eq!(height(&desktop, "role:button[Small]"), 24.0);
    let touch = start::<Sizes>(false);
    assert_eq!(height(&touch, "role:button[Medium]"), 40.0);
    assert_eq!(height(&touch, "role:button[Small]"), 32.0);
}

/// A button with an icon and a label at each size.
#[component]
fn IconSizes() -> impl IntoElement {
    let one = |size: Size, name: &'static str| {
        button()
            .size(size)
            .icon(IconName::Plus)
            .accessibility_label(name)
            .child("New file")
    };
    view()
        .items_start()
        .child(one(Size::Xs, "xs"))
        .child(one(Size::Sm, "sm"))
        .child(one(Size::Md, "md"))
        .child(one(Size::Lg, "lg"))
}

/// The views directly in the one `selector` names, in order.
fn parts(app: &Headless, selector: &str) -> Vec<NodeId> {
    let screen = app.screen();
    let of = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .iter()
        .filter(|n| n.parent == of)
        .map(|n| n.id)
        .collect()
}

#[test]
fn the_icon_label_gap_is_4_at_xs_and_sm_and_8_at_md_and_lg() {
    let app = start::<IconSizes>(true);
    for (size, gap) in [("xs", 4.0), ("sm", 4.0), ("md", 8.0), ("lg", 8.0)] {
        let parts = parts(&app, &format!("role:button[{size}]"));
        assert_eq!(parts.len(), 2, "{size}: the icon and the label");
        let edge = |node: NodeId| {
            let b = app
                .screen()
                .layout(&format!("view:{node}"))
                .unwrap()
                .unwrap()
                .bounds;
            (b.origin.x.0, b.origin.x.0 + b.size.width.0)
        };
        let (icon, label) = (edge(parts[0]), edge(parts[1]));
        assert_eq!(label.0 - icon.1, gap, "{size}");
    }
}

/// The same button outside and inside a scope that changes `primary`.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(button().child("Outside")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("primary", "#2563eb"))
            .child(button().child("Inside")),
    )
}

fn fill(app: &Headless, selector: &str) -> Option<u32> {
    app.screen()
        .view_style(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .background_color
}

#[test]
fn a_scope_primary_reaches_the_default_fill() {
    let app = start::<Scoped>(true);
    let blue = Some(Color::parse("#2563eb").unwrap().0);
    assert_eq!(fill(&app, "role:button[Inside]"), blue);
    assert_ne!(fill(&app, "role:button[Outside]"), blue);
}

/// The controls that sink, at the default sink, in a scope whose
/// `scale-active` is 1 (a design system whose controls do not move when
/// pressed), and in scopes past `scale-active-sm`'s range.
#[component]
fn Sinks() -> impl IntoElement {
    let controls = |suffix: &'static str| {
        let tab = format!("Tab{suffix}");
        view()
            .child(
                nsh_longbridge::select()
                    .test_id(if suffix.is_empty() {
                        "select"
                    } else {
                        "select-still"
                    })
                    .items(vec![nsh_longbridge::SelectItem::new("a", "A")])
                    .default_value(Some(SharedString::from("a")))
                    .cleanable(true)
                    .accessibility_label(format!("Select{suffix}")),
            )
            .child(button().child(format!("Sinks{suffix}")))
            .child(
                nsh_longbridge::toggle()
                    .accessibility_label(format!("Toggle{suffix}"))
                    .child("T"),
            )
            .child(
                nsh_longbridge::pagination()
                    .page(1)
                    .total_pages(3)
                    .accessibility_label(format!("Pages{suffix}")),
            )
            .child(nsh_longbridge::checkbox().accessibility_label(format!("Small{suffix}")))
            .child(
                nsh_longbridge::radio_group()
                    .accessibility_label(format!("Radios{suffix}"))
                    .child(
                        nsh_longbridge::radio_group_item()
                            .value("a")
                            .child(format!("Radio{suffix}")),
                    ),
            )
            .child(
                nsh_longbridge::tabs().default_value("a").child(
                    nsh_longbridge::tabs_list().child(
                        nsh_longbridge::tabs_trigger()
                            .value("a")
                            .on_close(|| {})
                            .child(tab.clone())
                            .child(
                                nsh_longbridge::tabs_close()
                                    .accessibility_label(format!("Close {tab}")),
                            ),
                    ),
                ),
            )
    };
    view()
        .child(controls(""))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("scale-active", 1))
                .child(controls(" still")),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("scale-active", 0.85))
                .child(button().child("Deep"))
                .child(nsh_longbridge::checkbox().accessibility_label("Small deep")),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("scale-active", 1.05))
                .child(button().child("Grows"))
                .child(nsh_longbridge::checkbox().accessibility_label("Small grows")),
        )
}

/// An open dialog in a scope whose `scale-active` is 1: its "×" does not
/// sink either.
#[component]
fn DialogStill() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("scale-active", 1))
        .child(
            nsh_longbridge::dialog().default_open(true).child(
                nsh_longbridge::dialog_content().child(
                    nsh_longbridge::dialog_header()
                        .child(nsh_longbridge::dialog_title().child("Still")),
                ),
            ),
        )
}

/// The scale `selector`'s node (or its first descendant that has one) is
/// given while it is held.
fn held_scale(app: &mut Headless, styles: &common::Styles, selector: &str) -> f32 {
    let root = app.screen().id(selector).unwrap();
    app.engine().control().set_states(root, state::PRESSED);
    app.wait(std::time::Duration::from_millis(16)).unwrap();
    let scale = |id: NodeId| {
        styles.lock().unwrap().get(&id).and_then(|style| {
            style
                .transform
                .ops()
                .iter()
                .find(|op| op.kind == nsh_core::TransformKind::Scale)
                .map(|op| op.value)
        })
    };
    let nodes = app.screen().layout_nodes();
    let inside = |mut at: NodeId| loop {
        if at == root {
            return true;
        }
        match nodes.iter().find(|n| n.id == at) {
            Some(n) if n.parent != at => at = n.parent,
            _ => return false,
        }
    };
    let found = scale(root).or_else(|| {
        nodes
            .iter()
            .filter(|n| inside(n.id))
            .find_map(|n| scale(n.id))
    });
    app.engine().control().set_states(root, 0);
    app.wait(std::time::Duration::from_millis(16)).unwrap();
    found.unwrap_or(1.0)
}

#[test]
fn the_press_sink_is_the_scale_active_token() {
    let (mut app, styles) = common::start_styled::<Sinks>(true);
    let mut held = |selector: &str| held_scale(&mut app, &styles, selector);
    let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
    for suffix in ["", " still"] {
        let (big, small) = if suffix.is_empty() {
            (0.97, 0.9)
        } else {
            (1.0, 1.0)
        };
        // `scale-active`: a button, a toggle, a page (Pagination's, from a
        // class); 1 turns them all off.
        for selector in [
            format!("role:button[Sinks{suffix}]"),
            format!("role:button[Toggle{suffix}]"),
            format!("role:navigation[Pages{suffix}] >> role:button[2]"),
        ] {
            assert!(near(held(&selector), big), "{selector}: {big}");
        }
        // `scale-active-sm`, derived from it: a checkbox, a radio, a tab's
        // close button, a select's clear button (from a class).
        for selector in [
            format!("role:checkbox[Small{suffix}]"),
            format!("role:radio[Radio{suffix}]"),
            format!("role:button[Close Tab{suffix}]"),
            format!(
                "id:select{} >> role:button[Clear]",
                suffix.replace(' ', "-")
            ),
        ] {
            assert!(near(held(&selector), small), "{selector}: {small}");
        }
    }
    // Past its range the small controls' sink is kept between 0.8 and 1.
    assert!(near(held("role:button[Deep]"), 0.85));
    assert!(near(held("role:checkbox[Small deep]"), 0.8));
    assert!(near(held("role:button[Grows]"), 1.05));
    assert!(near(held("role:checkbox[Small grows]"), 1.0));

    // A dialog's "×" follows it too.
    let (mut app, styles) = common::start_styled::<DialogStill>(true);
    app.run_for(std::time::Duration::from_millis(400)).unwrap();
    assert_eq!(held_scale(&mut app, &styles, "role:button[Close]"), 1.0);
}

/// A table row: a name, and a button in a cell of its own width.
#[component]
fn InATable() -> impl IntoElement {
    view().w(px(400.0)).child(
        table().accessibility_label("Members").child(
            table_body().child(
                table_row().child(table_cell().child("Ada")).child(
                    table_cell()
                        .test_id("cell")
                        .app_class(Some("flex-none".into()))
                        .child(button().size(Size::Sm).child("Remove")),
                ),
            ),
        ),
    )
}

/// A button in a `TableCell` is centered on the row (in the cell's text it
/// stood on the baseline, 2.5 high), the cell's padding kept on both sides.
#[test]
fn a_button_in_a_table_cell_is_centered_on_the_row() {
    let app = start::<InATable>(true);
    let at = |selector: &str| app.screen().layout(selector).unwrap().unwrap().bounds;
    let cell = at("id:cell");
    let root = at("role:button[Remove]");
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(root) - middle(cell)).abs() <= 0.5,
        "centered: {root:?} in {cell:?}"
    );
    let start_pad = root.origin.x.0 - cell.origin.x.0;
    let end_pad = cell.origin.x.0 + cell.size.width.0 - (root.origin.x.0 + root.size.width.0);
    assert!(start_pad > 0.0, "start padding kept");
    assert_eq!(start_pad, end_pad, "end padding kept");
}

/// A button reporting its presses' data, a loading one, and the focus
/// coming and going.
#[component]
fn Reporting() -> impl IntoElement {
    let seen = signal(String::from("none"));
    let focus = signal(String::from("idle"));
    let loading = signal(0u32);
    view()
        .child(
            button()
                .on_press(move |e: &PressEvent| {
                    seen.set(format!(
                        "{:?}:{}:{}:{},{}",
                        e.pointer_type,
                        e.click_count,
                        e.modifiers.shift,
                        e.position.x.0,
                        e.position.y.0
                    ))
                })
                .on_focus(move || focus.set("focused".into()))
                .on_blur(move || focus.set("blurred".into()))
                .child("Open"),
        )
        .child(
            button()
                .loading(true)
                .on_press(move |_: &_| loading.update(|n| *n += 1))
                .child("Busy"),
        )
        .child(button().child("Other"))
        .child(text(move || {
            format!(
                "seen:{} focus:{} loading:{}",
                seen.get(),
                focus.get(),
                loading.get()
            )
        }))
}

#[test]
fn a_press_carries_its_event() {
    let mut app = start::<Reporting>(true);
    app.press_at("role:button[Open]", point(px(5.0), px(6.0)))
        .unwrap();
    app.wait_for("text:seen:Some(Mouse):1:false:5,6 focus:idle loading:0")
        .unwrap();
    // A second press at once is a double click.
    app.press_at("role:button[Open]", point(px(5.0), px(6.0)))
        .unwrap();
    app.wait_for("text:seen:Some(Mouse):2:false:5,6 focus:idle loading:0")
        .unwrap();
    // A loading button reports none.
    let _ = app.press("text:Busy");
    app.press("text:Other").unwrap();
    app.wait_for("text:seen:Some(Mouse):2:false:5,6 focus:idle loading:0")
        .unwrap();
}

#[test]
fn a_press_carries_the_modifier_keys() {
    let mut app = start::<Reporting>(true);
    app.hold_keys("shift", true).unwrap();
    app.press_at("role:button[Open]", point(px(5.0), px(6.0)))
        .unwrap();
    app.wait_for("text:seen:Some(Mouse):1:true:5,6 focus:idle loading:0")
        .unwrap();
}

#[test]
fn the_keyboard_presses_without_a_pointer_and_the_focus_is_reported() {
    let mut app = start::<Reporting>(true);
    app.press_key("Tab").unwrap();
    app.wait_for("text:seen:none focus:focused loading:0")
        .unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:seen:None:0:false:0,0 focus:focused loading:0")
        .unwrap();
    app.press_key("Tab").unwrap();
    app.wait_for("text:seen:None:0:false:0,0 focus:blurred loading:0")
        .unwrap();
}

#[test]
fn a_press_on_a_touch_screen_is_a_touch() {
    let mut app = start::<Reporting>(false);
    app.press_at("role:button[Open]", point(px(5.0), px(6.0)))
        .unwrap();
    app.wait_for("text:seen:Some(Touch):1:false:5,6 focus:idle loading:0")
        .unwrap();
}

/// Ghost buttons: at rest, selected, expanded, and a link by role.
#[component]
fn Lit() -> impl IntoElement {
    let ghost = || button().variant(ButtonVariant::Ghost);
    view()
        .items_start()
        .child(ghost().child("Rest"))
        .child(ghost().selected(true).child("Selected"))
        .child(ghost().expanded(true).child("Expanded"))
        .child(ghost().role(Some(AccessibilityRole::Link)).child("Website"))
}

#[test]
fn selected_and_expanded_buttons_are_lit_and_selected_is_announced() {
    let app = start::<Lit>(true);
    assert_eq!(fill(&app, "role:button[Rest]"), None);
    let lit = fill(&app, "role:button[Selected]");
    assert!(lit.is_some(), "a selected ghost button has the hover fill");
    assert_eq!(fill(&app, "role:button[Expanded]"), lit);
    let screen = app.screen();
    assert!(
        screen
            .accessibility_state("role:button[Selected]")
            .unwrap()
            .selected
    );
    assert!(
        !screen
            .accessibility_state("role:button[Rest]")
            .unwrap()
            .selected
    );
    assert!(screen.matches("role:link[Website]").unwrap());
}

/// A button whose content is an icon element and its label, and an
/// icon-only one given an element child.
#[component]
fn Content() -> impl IntoElement {
    view()
        .items_start()
        .child(
            button()
                .child(icon().test_id("glyph").name(IconName::Plus))
                .child("New file"),
        )
        .child(
            button()
                .icon_only(true)
                .icon(IconName::Plus)
                .accessibility_label("Add")
                .child(icon().test_id("unshown").name(IconName::Trash2)),
        )
}

#[test]
fn an_element_child_sits_beside_the_label_not_in_it() {
    let app = start::<Content>(true);
    // The icon is the button's, beside the label text, not an attachment
    // on the label's line.
    assert_beside_words(&app, "id:glyph", "New file");
    // The label's line is its words' own: the platforms cut none of them.
    assert_strut_fits_words(&app, "New file");
    // Centered on the button, as the label is.
    let button = common::bounds(&app, "role:button[New file]");
    let glyph = common::bounds(&app, "id:glyph");
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!((middle(glyph) - middle(button)).abs() <= 0.5);
    // The icon, the gap, the label: as with `icon`.
    let parts = parts(&app, "role:button[New file]");
    assert_eq!(parts.len(), 2, "the icon and the label");
    // An icon-only button with `icon` shows no children, elements
    // included.
    assert_eq!(app.screen().count("id:unshown").unwrap(), 0);
}

/// Icon-only buttons without `icon`: one whose icon is an element child
/// (an icon of the app's own set) beside a string child, a loading one,
/// and a text button of the same size beside them.
#[component]
fn OwnIcons() -> impl IntoElement {
    view()
        .flex_row()
        .items_start()
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .icon_only(true)
                .accessibility_label("Mark all as read")
                .child(icon().test_id("own").name(IconName::Check))
                .child("Unshown words"),
        )
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .size(Size::Sm)
                .icon_only(true)
                .loading(true)
                .accessibility_label("Syncing")
                .child(icon().test_id("waiting").name(IconName::Check)),
        )
        .child(button().size(Size::Sm).child("Text"))
}

#[test]
fn an_icon_only_button_without_icon_shows_its_element_child_as_the_icon() {
    let app = start::<OwnIcons>(true);
    // The element is the icon, centered in a square as tall as a text
    // button of the size; the string child is not drawn.
    let square = common::bounds(&app, "role:button[Mark all as read]");
    let text = common::bounds(&app, "role:button[Text]");
    assert!(
        (square.size.width.0 - square.size.height.0).abs() <= 0.5,
        "{square:?}"
    );
    assert!((square.size.height.0 - text.size.height.0).abs() <= 0.5);
    let own = common::bounds(&app, "id:own");
    let middle = |b: nsh_core::geometry::Bounds<Points>| {
        (
            b.origin.x.0 + b.size.width.0 / 2.0,
            b.origin.y.0 + b.size.height.0 / 2.0,
        )
    };
    let (ox, oy) = middle(own);
    let (sx, sy) = middle(square);
    assert!(
        (ox - sx).abs() <= 0.5 && (oy - sy).abs() <= 0.5,
        "{own:?} in {square:?}"
    );
    assert_eq!(app.screen().count("text:Unshown words").unwrap(), 0);
    // Loading, the spinner takes the element's place.
    assert_eq!(app.screen().count("id:waiting").unwrap(), 0);
}

#[test]
fn from_tsx_a_string_child_is_the_label_and_an_element_sits_beside_it() {
    let app = common::start_tsx("tests/tsx/button.tsx", true);
    assert_beside_words(&app, "id:glyph", "Save");
    assert_strut_fits_words(&app, "Save");
}

/// A button opening a menu the app shows itself, one lit by `expanded`
/// alone, and one in a menu's trigger slot.
#[component]
fn Openers() -> impl IntoElement {
    let open = signal(false);
    view()
        .items_start()
        .child(
            button()
                .has_popup(true)
                .expanded(move || open.get())
                .on_press(move |_: &PressEvent| open.update(|o| *o = !*o))
                .child("Sort"),
        )
        .child(button().expanded(true).child("Lit"))
        .child(
            nsh_longbridge::dropdown_menu()
                .trigger(button().has_popup(true).child("Menu"))
                .child(nsh_longbridge::dropdown_menu_item().child("Item")),
        )
}

#[test]
fn has_popup_announces_expanded_and_a_trigger_slot_announces_its_own() {
    let mut app = common::start::<Openers>(true);
    let state = |app: &Headless, name: &str| {
        app.screen()
            .accessibility_state(&format!("role:button[{name}]"))
            .unwrap()
    };
    let sort = state(&app, "Sort");
    assert!(sort.has_popup, "it opens a popup");
    assert_eq!(sort.expanded, Some(false));
    app.press("role:button[Sort]").unwrap();
    assert_eq!(state(&app, "Sort").expanded, Some(true));
    app.press("role:button[Sort]").unwrap();
    assert_eq!(state(&app, "Sort").expanded, Some(false));
    // `expanded` alone is the look: not announced as expanded or not.
    let lit = state(&app, "Lit");
    assert_eq!(lit.expanded, None);
    assert!(!lit.has_popup);
    // In a trigger slot the menu announces it, once: one element says it
    // opens a popup, and it follows the menu.
    let menu = |app: &Headless| state(app, "Menu");
    assert!(menu(&app).has_popup);
    assert_eq!(menu(&app).expanded, Some(false));
    app.press("role:button[Menu]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(menu(&app).expanded, Some(true));
}

/// A button in each overlay's trigger slot, wrapped in a view of the
/// app's (a badge over it) rather than given as the slot's element.
#[component]
fn WrappedOpeners() -> impl IntoElement {
    let wrapped = |name: &'static str, id: &'static str| {
        view()
            .test_id(id)
            .relative()
            .child(button().child(name))
            .child(view().absolute().top(px(0.0)).right(px(0.0)).size(px(6.0)))
    };
    view()
        .items_start()
        .child(
            nsh_longbridge::dropdown_menu()
                .trigger(wrapped("Menu", "wrap-Menu"))
                .child(nsh_longbridge::dropdown_menu_item().child("Item")),
        )
        .child(
            nsh_longbridge::popover()
                .trigger(wrapped("Popover", "wrap-Popover"))
                .child(text("Panel")),
        )
        .child(
            nsh_longbridge::dialog()
                .trigger(wrapped("Dialog", "wrap-Dialog"))
                .child(nsh_longbridge::dialog_content().child(text("Body"))),
        )
        .child(
            nsh_longbridge::date_picker()
                .accessibility_label("Due")
                .trigger(wrapped("Date", "wrap-Date")),
        )
}

#[test]
fn a_button_wrapped_in_a_trigger_slot_announces_its_popup() {
    for name in ["Menu", "Popover", "Dialog", "Date"] {
        let mut app = common::start::<WrappedOpeners>(true);
        let state = |app: &Headless| {
            app.screen()
                .accessibility_state(&format!("role:button[{name}]"))
                .unwrap()
        };
        // The button is announced as opening a popup, collapsed: the
        // slot's state is on the view around it, which is not read.
        assert!(state(&app).has_popup, "{name} opens a popup");
        assert_eq!(state(&app).expanded, Some(false), "{name}");
        let wrapper = app
            .screen()
            .accessibility(Some(&format!("id:wrap-{name}")))
            .unwrap()
            .unwrap();
        assert_eq!(wrapper.role, None, "{name}'s wrapper has no role");
        app.press(&format!("role:button[{name}]")).unwrap();
        app.run_for(std::time::Duration::from_millis(300)).unwrap();
        assert_eq!(state(&app).expanded, Some(true), "{name} opened");
        app.press_key("escape").unwrap();
        app.run_for(std::time::Duration::from_millis(400)).unwrap();
        assert_eq!(state(&app).expanded, Some(false), "{name} closed");
    }
}

/// A ghost button that shows a section in place, flipping it on each
/// press, and a ghost button at rest to compare.
#[component]
fn Disclosure() -> impl IntoElement {
    let open = signal(false);
    view()
        .items_start()
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .expandable(true)
                .expanded(move || open.get())
                .on_press(move |_: &PressEvent| open.update(|o| *o = !*o))
                .child("Details"),
        )
        .child(button().variant(ButtonVariant::Ghost).child("Rest"))
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .expanded(true)
                .child("Lit"),
        )
        .child(view().test_id("away").size(px(40.0)))
}

#[test]
fn an_expandable_button_announces_expanded_without_a_popup_and_stays_unlit() {
    let mut app = common::start::<Disclosure>(true);
    let state = |app: &Headless| {
        app.screen()
            .accessibility_state("role:button[Details]")
            .unwrap()
    };
    // Collapsed is announced too, and it opens no popup.
    assert_eq!(state(&app).expanded, Some(false));
    assert!(!state(&app).has_popup);
    app.press("role:button[Details]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(state(&app).expanded, Some(true));
    // Expanded, it keeps its rest look: the content it shows says so.
    app.hover("id:away").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(
        fill(&app, "role:button[Details]"),
        fill(&app, "role:button[Rest]")
    );
    let lit = fill(&app, "role:button[Lit]");
    assert!(lit.is_some());
    // Under the pointer, it lights as any button does.
    app.hover("role:button[Details]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:button[Details]"), lit);
    app.press("role:button[Details]").unwrap();
    assert_eq!(state(&app).expanded, Some(false));
}

/// Two of them: one as it is, one with `ring-inset` in its class (which
/// draws its focus ring inside its edge).
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(button().variant(ButtonVariant::Outline).child("Outside"))
        .child(
            button()
                .variant(ButtonVariant::Outline)
                .app_class(Some("ring-inset".into()))
                .child("Inside"),
        )
}

#[test]
fn a_ring_inset_class_draws_the_ring_within_the_edge() {
    let (mut app, styles) = common::start_styled::<FocusRings>(true);
    common::assert_rings_outside_then_inside(&mut app, &styles, |app, name| {
        app.screen().id(&format!("role:button[{name}]")).unwrap()
    });
}

/// A button whose `variant` the app switches between `ghost` and `link`
/// (`Switch` flips it), made as a ghost.
#[component]
fn Switching() -> impl IntoElement {
    let link = signal(false);
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .p(px(20.0))
        .child(
            button()
                .variant(move || {
                    if link.get() {
                        ButtonVariant::Link
                    } else {
                        ButtonVariant::Ghost
                    }
                })
                .accessibility_label("Docs")
                .child("Docs"),
        )
        .child(
            button()
                .on_press(move |_: &_| link.update(|l| *l = !*l))
                .child("Switch"),
        )
}

fn underlined(app: &Headless, selector: &str) -> bool {
    app.screen()
        .span_style(selector)
        .unwrap()
        .decoration
        .underline
}

fn cursor(app: &Headless, styles: &common::Styles, selector: &str) -> Cursor {
    common::style(app, styles, selector).cursor
}

/// A `link` underlines under the pointer and shows the pointing hand; the
/// other variants neither. Both follow a `variant` changed after the
/// button is made.
#[test]
fn the_links_underline_and_cursor_follow_the_variant() {
    let (mut app, styles) = common::start_styled::<Switching>(true);
    assert_eq!(cursor(&app, &styles, "role:button[Docs]"), Cursor::Default);
    app.hover("role:button[Docs]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert!(!underlined(&app, "text:Docs"));

    app.press("text:Switch").unwrap();
    app.hover("role:button[Docs]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(cursor(&app, &styles, "role:button[Docs]"), Cursor::Pointer);
    assert!(
        underlined(&app, "text:Docs"),
        "a link underlines under the pointer"
    );

    app.press("text:Switch").unwrap();
    app.hover("role:button[Docs]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(cursor(&app, &styles, "role:button[Docs]"), Cursor::Default);
    assert!(!underlined(&app, "text:Docs"));
}

/// A ghost button and a link in a disabled `nsh/base` `Toolbar`: the
/// toolbar disables them, whatever their own `disabled`.
#[component]
fn InADisabledToolbar() -> impl IntoElement {
    view()
        .p(px(20.0))
        .child(
            nsh_base::toolbar().accessibility_label("Edit").child(
                button()
                    .variant(ButtonVariant::Ghost)
                    .accessibility_label("Redo")
                    .child("Redo"),
            ),
        )
        .child(
            nsh_base::toolbar()
                .disabled(true)
                .accessibility_label("Format")
                .child(
                    button()
                        .variant(ButtonVariant::Ghost)
                        .accessibility_label("Undo")
                        .child("Undo"),
                )
                .child(
                    button()
                        .variant(ButtonVariant::Link)
                        .accessibility_label("Help")
                        .child("Help"),
                ),
        )
}

/// Disabled by its toolbar, a button shows no hover: no fill, no
/// underline, as one disabled by its own prop (NSH matches no `hover:` or
/// `active:` style on a disabled view, whoever disabled it).
#[test]
fn a_button_disabled_by_its_toolbar_shows_no_hover() {
    let mut app = common::start::<InADisabledToolbar>(true);
    // Enabled, it does (the pointer reaches a toolbar's items).
    app.hover("role:button[Redo]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert!(
        app.screen()
            .view_style("role:button[Redo]")
            .unwrap()
            .unwrap()
            .background_color
            .is_some()
    );
    assert!(
        app.screen()
            .accessibility_state("role:button[Undo]")
            .unwrap()
            .disabled
    );
    let rest = app
        .screen()
        .view_style("role:button[Undo]")
        .unwrap()
        .unwrap()
        .background_color;
    app.hover("role:button[Undo]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    let hovered = app
        .screen()
        .view_style("role:button[Undo]")
        .unwrap()
        .unwrap()
        .background_color;
    eprintln!(
        "DBG rest={rest:?} hovered={hovered:?} states={:?}",
        app.screen()
            .view_style("role:button[Undo]")
            .unwrap()
            .unwrap()
    );
    assert_eq!(hovered, rest, "no hover fill");
    app.hover("role:button[Help]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert!(!underlined(&app, "text:Help"), "no underline");
}

/// A link in a scope that turns the hand and the underline off
/// (`link-cursor: 0`, `link-hover-underline: 0`) while `off` holds.
#[component]
fn HostLink() -> impl IntoElement {
    let off = signal(false);
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .p(px(20.0))
        .child(
            nsh_longbridge::theme_scope()
                .tokens(move || {
                    let flag = if off.get() { "0" } else { "1" };
                    nsh_longbridge::ScopeTokens::new()
                        .set("link-cursor", flag)
                        .set("link-hover-underline", flag)
                })
                .child(
                    button()
                        .variant(ButtonVariant::Link)
                        .accessibility_label("Docs")
                        .child("Docs"),
                ),
        )
        .child(
            button()
                .on_press(move |_: &_| off.update(|o| *o = !*o))
                .child("Host"),
        )
}

/// `link-cursor` 0 keeps the arrow on a `link`, `link-hover-underline` 0
/// leaves it without an underline under the pointer; both follow a change
/// of the tokens after the button is made.
#[test]
fn a_links_cursor_and_underline_follow_the_hosts_tokens() {
    let (mut app, styles) = common::start_styled::<HostLink>(true);
    app.hover("role:button[Docs]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(cursor(&app, &styles, "role:button[Docs]"), Cursor::Pointer);
    assert!(underlined(&app, "text:Docs"));

    app.press("text:Host").unwrap();
    app.hover("role:button[Docs]").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(cursor(&app, &styles, "role:button[Docs]"), Cursor::Default);
    assert!(!underlined(&app, "text:Docs"), "no underline");
}

/// Disabled buttons at the default look, and in a scope that gives them
/// the disabled colors with no dimming and another weight: one of each
/// variant, a selected one, an enabled one beside them, and a ghost and
/// an outline button a disabled `Toolbar` disables.
#[component]
fn DisabledLooks() -> impl IntoElement {
    let row = |prefix: &'static str| {
        let mut v = view().flex_row().flex_wrap().gap(px(8.0));
        for (variant, name) in [
            (ButtonVariant::Default, "Default"),
            (ButtonVariant::Secondary, "Secondary"),
            (ButtonVariant::Outline, "Outline"),
            (ButtonVariant::Ghost, "Ghost"),
            (ButtonVariant::Destructive, "Destructive"),
            (ButtonVariant::Link, "Link"),
        ] {
            v = v.child(
                button()
                    .variant(variant)
                    .disabled(true)
                    .test_id(&format!("{prefix}{name}"))
                    .child(format!("{prefix}{name}")),
            );
        }
        v.child(
            button()
                .test_id(&format!("{prefix}Enabled"))
                .child(format!("{prefix}Enabled")),
        )
    };
    view().gap(px(8.0)).child(row("")).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("button-presentation-disabled", "1")
                    .set("button-opacity-disabled", "1")
                    .set("button-disabled", "#e5e5e5")
                    .set("button-border-disabled", "#ff0000")
                    .set("button-foreground-disabled", "#737373")
                    .set("button-font-weight", "600"),
            )
            .child(row("Flat "))
            .child(
                button()
                    .disabled(true)
                    .selected(true)
                    .test_id("Flat Selected")
                    .child("Flat Selected"),
            )
            .child(
                nsh_base::toolbar()
                    .disabled(true)
                    .accessibility_label("Format")
                    .child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .test_id("Flat Toolbar")
                            .child("Flat Toolbar"),
                    )
                    .child(
                        button()
                            .variant(ButtonVariant::Outline)
                            .test_id("Flat Toolbar Outline")
                            .child("Flat Toolbar Outline"),
                    ),
            ),
    )
}

/// What a button's root shows: its opacity, fill, top edge's width and
/// color.
struct Root {
    opacity: f32,
    background_color: Option<u32>,
    border_width: f32,
    border_color: u32,
}

fn view_style(app: &Headless, label: &str) -> Root {
    let s = app
        .screen()
        .view_style(&format!("id:{label}"))
        .unwrap()
        .unwrap_or_else(|| panic!("no {label}"));
    Root {
        opacity: s.opacity,
        background_color: s.background_color,
        border_width: s.border_widths[0].0,
        border_color: s.border_colors[0],
    }
}

fn ink(app: &Headless, label: &str) -> (Option<u32>, u16) {
    let s = app
        .screen()
        .span_style(&format!("id:{label} >> text:{label}"))
        .unwrap();
    (Some(s.color.0), s.font_weight)
}

/// By default a disabled button is its variant's look at
/// `button-opacity-disabled` (`opacity-disabled`), its label at
/// `button-font-weight` (`font-weight-medium`), as before the tokens.
#[test]
fn a_disabled_button_is_dimmed_in_its_variants_colors_by_default() {
    use nsh_longbridge::components::button::{
        BUTTON_DEFAULT, BUTTON_DEFAULT_FOREGROUND, BUTTON_OUTLINE, BUTTON_OUTLINE_BORDER,
        BUTTON_SECONDARY,
    };
    let app = start::<DisabledLooks>(true);
    for name in [
        "Default",
        "Secondary",
        "Outline",
        "Ghost",
        "Destructive",
        "Link",
    ] {
        assert_eq!(view_style(&app, name).opacity, 0.5, "{name}");
    }
    assert_eq!(view_style(&app, "Enabled").opacity, 1.0);
    assert_eq!(
        view_style(&app, "Default").background_color,
        common::light(BUTTON_DEFAULT)
    );
    assert_eq!(
        view_style(&app, "Secondary").background_color,
        common::light(BUTTON_SECONDARY)
    );
    let outline = view_style(&app, "Outline");
    assert_eq!(outline.background_color, common::light(BUTTON_OUTLINE));
    assert_eq!(
        Some(outline.border_color),
        common::light(BUTTON_OUTLINE_BORDER)
    );
    assert_eq!(view_style(&app, "Ghost").background_color, None);
    assert_eq!(
        ink(&app, "Default"),
        (common::light(BUTTON_DEFAULT_FOREGROUND), 500)
    );
}

/// With `button-presentation-disabled` 1 every variant takes the disabled
/// colors (a ghost or link button no fill, the outline one the disabled
/// edge), without dimming at `button-opacity-disabled` 1; one disabled by
/// its `Toolbar` too; an enabled one keeps its look.
#[test]
fn the_disabled_tokens_give_every_variant_one_disabled_look() {
    use nsh_longbridge::components::button::{BUTTON_DEFAULT, BUTTON_DEFAULT_FOREGROUND};
    let app = start::<DisabledLooks>(true);
    let grey = common::css("#e5e5e5");
    let muted = common::css("#737373");
    for name in [
        "Default",
        "Secondary",
        "Outline",
        "Destructive",
        "Selected",
        "Toolbar Outline",
    ] {
        let s = view_style(&app, &format!("Flat {name}"));
        assert_eq!(s.opacity, 1.0, "{name}");
        assert_eq!(s.background_color, grey, "{name}");
        assert_eq!(ink(&app, &format!("Flat {name}")), (muted, 600), "{name}");
    }
    for name in ["Ghost", "Link", "Toolbar"] {
        let s = view_style(&app, &format!("Flat {name}"));
        assert_eq!(s.opacity, 1.0, "{name}");
        assert_eq!(s.background_color, None, "{name}");
        assert_eq!(ink(&app, &format!("Flat {name}")).0, muted, "{name}");
    }
    for name in ["Flat Outline", "Flat Toolbar Outline"] {
        let outline = view_style(&app, name);
        assert_eq!(Some(outline.border_color), common::css("#ff0000"), "{name}");
        assert!(outline.border_width > 0.0, "{name}");
    }
    assert_eq!(view_style(&app, "Flat Default").border_width, 0.0);
    let enabled = view_style(&app, "Flat Enabled");
    assert_eq!(enabled.background_color, common::light(BUTTON_DEFAULT));
    assert_eq!(
        ink(&app, "Flat Enabled"),
        (common::light(BUTTON_DEFAULT_FOREGROUND), 600)
    );
}
