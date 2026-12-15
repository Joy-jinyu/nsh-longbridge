//! `ContextMenu` in a headless engine: the secondary button opens it where
//! the pointer is with no item focused, a press does not, an item reports
//! and closes it, the app opens it below its trigger on its first item, a
//! disabled one stays shut, the menu's surface, rows and size reach it, a
//! scope around it too, a checkbox item's check sits at the row's end,
//! and a held finger opens a sheet on a phone. As it closes, the app can
//! give the focus elsewhere (`onCloseAutoFocus`): to a list whose rows take
//! no focus, or from an item that removes the row; a press outside keeps
//! the focus where it pressed, and the trigger gets it back otherwise.

mod common;

use std::time::Duration;

use common::{light, start, start_on, start_styled};
use nsh_core::{ContextMenuEvent, NodeId, platform::Os, prelude::*};
use nsh_longbridge::{
    ContextMenuEvents, MenuItemVariant, ScopeTokens, Size, ThemeAppearance, button, context_menu,
    dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_separator,
    foundation::menu::MENU_ITEM_FOCUS, theme::semantic::POPOVER, theme_scope,
};
use nsh_testing::Headless;

/// A file's row with a context menu, writing down what it reports.
#[component]
fn File() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    let pinned = signal(false);
    let shown = signal(None::<bool>);
    // `onCancel` and `onPosition`, apart from the log of choices.
    let cancels = signal(0u32);
    let placed = signal(String::new());
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            context_menu()
                .open(move || shown.get())
                .on_open_change(move |e: &ContextMenuEvents| {
                    if let ContextMenuEvents::OpenChange(open, reason) = e {
                        note(format!("open:{open}:{reason:?}"));
                        if shown.get_untracked().is_some() {
                            shown.set(Some(*open));
                        }
                    }
                })
                .on_cancel(move || cancels.update(|c| *c += 1))
                .on_position(move |e: &ContextMenuEvents| {
                    if let ContextMenuEvents::Position(placement, bounds, _) = e {
                        placed.set(format!("{placement:?}@{}", bounds.origin.y.0));
                    }
                })
                .trigger(
                    view()
                        .test_id("file")
                        .w(px(200.0))
                        .h(px(40.0))
                        .on_press(move || note("pressed".into()))
                        .child(text("Roadmap")),
                )
                .child(
                    dropdown_menu_item()
                        .on_select(move || note("rename".into()))
                        .child("Rename"),
                )
                .child(
                    dropdown_menu_checkbox_item()
                        .checked(move || pinned.get())
                        .on_change(move |checked: &bool| pinned.set(*checked))
                        .child("Pinned"),
                )
                .child(dropdown_menu_separator())
                .child(
                    dropdown_menu_item()
                        .variant(MenuItemVariant::Destructive)
                        .on_select(move || note("delete".into()))
                        .child("Delete"),
                ),
        )
        .child(
            button()
                .on_press(move |_: &_| shown.set(Some(true)))
                .child("Show"),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(text(move || format!("cancels:{}", cancels.get())))
        .child(text(move || format!("placed:{}", placed.get())))
}

/// The popup of the row `selector` names: the nearest view around it with
/// the popover fill.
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

fn right_click(app: &mut Headless, selector: &str) {
    app.right_click(selector).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

#[test]
fn the_secondary_button_opens_it_at_the_pointer_and_an_item_closes_it() {
    let mut app = start::<File>(true);
    assert!(!app.shows("Rename"));
    right_click(&mut app, "id:file");
    assert!(app.screen().matches("role:menuitem[Rename]").unwrap());
    // No item is focused: the pointer opened it.
    assert_eq!(common::fill(&app, "role:menuitem[Rename]"), None);
    // Its top start corner is where the pointer was: the middle of the
    // trigger.
    let file = common::bounds(&app, "id:file");
    let popup = popup_of(&app, "role:menuitem[Rename]");
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert_eq!(b.origin.x.0, file.origin.x.0 + 100.0, "{b:?}");
    assert_eq!(b.origin.y.0, file.origin.y.0 + 20.0, "{b:?}");
    app.press("role:menuitem[Rename]").unwrap();
    app.wait_for("text:/log:open:true:ContextMenu,rename,open:false:Select/")
        .unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"));
}

/// `onPosition` reports where the popup went (below the pointer), and
/// `onCancel` an Escape, as `nsh/base`'s `ContextMenu` does.
#[test]
fn it_reports_where_it_went_and_an_escape() {
    let mut app = start::<File>(true);
    right_click(&mut app, "id:file");
    let file = common::bounds(&app, "id:file");
    app.wait_for(&format!("text:placed:Bottom@{}", file.origin.y.0 + 20.0))
        .unwrap();
    assert!(app.shows("cancels:0"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("cancels:1"));
    assert!(!app.shows("Rename"));
}

#[test]
fn a_press_on_the_trigger_is_the_triggers_own() {
    let mut app = start::<File>(true);
    app.press("id:file").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("log:pressed"));
    assert!(!app.shows("Rename"));
}

#[test]
fn the_menus_surface_and_rows_reach_it() {
    let (mut app, styles) = start_styled::<File>(true);
    right_click(&mut app, "id:file");
    let popup = popup_of(&app, "role:menuitem[Rename]");
    let popup = format!("view:{popup}");
    assert_eq!(common::fill(&app, &popup), light(POPOVER));
    assert_eq!(common::radius(&app, &styles, &popup), 8.0);
    let style = common::style(&app, &styles, &popup);
    let shadows = style.effects.as_ref().map_or(0, |e| e.box_shadows.len());
    assert_eq!(shadows, 2, "tier 3 has two layers");
    // At least `menu-min-width` wide, its rows inside the edge and
    // `menu-padding`, `menu-item-height-md` tall.
    let b = common::bounds(&app, &popup);
    assert!(b.size.width.0 >= 128.0);
    let row = common::bounds(&app, "role:menuitem[Rename]");
    assert_eq!((row.origin.x - b.origin.x).0, 5.0);
    assert_eq!(row.size.height.0, 28.0);
    assert!(
        app.screen()
            .matches("role:menuitemcheckbox[Pinned]")
            .unwrap()
    );
    // The keys go on from the pointer's opening: Down takes the first item.
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(
        common::fill(&app, "role:menuitem[Rename]"),
        light(MENU_ITEM_FOCUS)
    );
}

/// Its checkbox item is `DropdownMenu`'s: the label at a plain row's
/// start, the check's box at the row's end (kept while unchecked), the
/// check drawn in it once checked.
#[test]
fn a_checkbox_items_check_sits_at_the_rows_end() {
    let mut app = start::<File>(true);
    right_click(&mut app, "id:file");
    let row = "role:menuitemcheckbox[Pinned]";
    let end = |b: nsh_core::geometry::Bounds<Points>| (b.origin.x + b.size.width).0;
    let mark_box = |app: &Headless| {
        let screen = app.screen();
        let row = screen.id(row).unwrap();
        screen
            .layout_nodes()
            .into_iter()
            .rfind(|n| n.parent == row)
            .unwrap()
            .id
    };
    let checks = |app: &Headless| {
        let id = mark_box(app);
        app.screen()
            .layout_nodes()
            .iter()
            .filter(|n| n.parent == id)
            .count()
    };
    let b = common::bounds(&app, row);
    let label = common::bounds(&app, &format!("{row} >> text:Pinned"));
    let rename = common::bounds(&app, "role:menuitem[Rename] >> text:Rename");
    let mark = common::bounds(&app, &format!("view:{}", mark_box(&app)));
    assert_eq!(label.origin.x, rename.origin.x, "as a plain row's label");
    assert_eq!((mark.size.width.0, mark.size.height.0), (16.0, 16.0));
    assert_eq!(end(mark), end(b) - 8.0, "at the row's end");
    assert_eq!(mark.origin.x.0 - end(label), 8.0);
    assert_eq!(checks(&app), 0, "unchecked: an empty box");
    app.press(row).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    right_click(&mut app, "id:file");
    assert_eq!(checks(&app), 1, "checked");
    let mark = common::bounds(&app, &format!("view:{}", mark_box(&app)));
    assert_eq!(end(mark), end(common::bounds(&app, row)) - 8.0, "in place");
}

#[test]
fn the_app_opens_it_below_the_trigger_on_its_first_item() {
    let mut app = start::<File>(true);
    app.press("role:button[Show]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Rename"));
    assert_eq!(
        common::fill(&app, "role:menuitem[Rename]"),
        light(MENU_ITEM_FOCUS)
    );
    let file = common::bounds(&app, "id:file");
    let popup = popup_of(&app, "role:menuitem[Rename]");
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert_eq!(b.origin.x, file.origin.x);
    assert!(b.origin.y >= file.origin.y + file.size.height);
    // Controlled: Escape asks, the app closes it.
    app.press_key("Escape").unwrap();
    app.wait_for("text:/open:false:Cancel/").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"));
}

/// A disabled menu, and a small one.
#[component]
fn Others() -> impl IntoElement {
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(
            context_menu()
                .disabled(true)
                .trigger(view().test_id("off").w(px(200.0)).h(px(40.0)))
                .child(dropdown_menu_item().child("Hidden")),
        )
        .child(
            context_menu()
                .size(Size::Sm)
                .content_style(|s| s.w(px(240.0)))
                .trigger(
                    view()
                        .test_id("small")
                        .w(px(200.0))
                        .h(px(40.0))
                        .on_press(|| {}),
                )
                .child(dropdown_menu_item().child("Tiny")),
        )
}

#[test]
fn a_disabled_one_stays_shut() {
    let mut app = start::<Others>(true);
    right_click(&mut app, "id:off");
    assert!(!app.shows("Hidden"));
}

#[test]
fn rows_take_its_size_and_the_surface_the_apps_style() {
    let mut app = start::<Others>(true);
    right_click(&mut app, "id:small");
    assert_eq!(common::size(&app, "role:menuitem[Tiny]").1, 24.0);
    let popup = popup_of(&app, "role:menuitem[Tiny]");
    assert_eq!(common::size(&app, &format!("view:{popup}")).0, 240.0);
}

#[test]
fn a_held_finger_opens_a_sheet_of_taller_rows_on_a_phone() {
    let mut app = start::<Others>(false);
    app.long_press("id:small").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Tiny"));
    assert_eq!(common::size(&app, "role:menuitem[Tiny]").1, 44.0);
    // A sheet: at the bottom of the window.
    let popup = popup_of(&app, "role:menuitem[Tiny]");
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert_eq!((b.origin.y + b.size.height).0, 600.0, "{b:?}");
}

/// A menu in a dark scope that also changes the highlight.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(
        theme_scope()
            .appearance(ThemeAppearance::Dark)
            .tokens(ScopeTokens::new().set("menu-item-focus", "#2563eb"))
            .child(
                context_menu()
                    .trigger(view().test_id("area").w(px(200.0)).h(px(40.0)))
                    .child(dropdown_menu_item().child("Profile")),
            ),
    )
}

#[test]
fn a_scope_around_it_reaches_its_popup_and_rows() {
    let mut app = start::<Scoped>(true);
    right_click(&mut app, "id:area");
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let popup = popup_of(&app, "role:menuitem[Profile]");
    assert_eq!(
        common::fill(&app, &format!("view:{popup}")),
        Some(common::dark(POPOVER).0)
    );
    assert_eq!(
        common::fill(&app, "role:menuitem[Profile]"),
        common::css("#2563eb")
    );
}

/// From TSX: the secondary button opens it and an item closes it.
#[test]
fn from_tsx_the_secondary_button_opens_it_and_an_item_closes_it() {
    let mut app = common::start_tsx("tests/tsx/context_menu.tsx", true);
    assert!(!app.shows("Rename"));
    right_click(&mut app, "id:file");
    assert!(app.shows("Rename"));
    app.press("role:menuitem[Rename]").unwrap();
    app.wait_for("text:/chose:rename/").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Delete"));
}

/// A list of files with a context menu on each row, the list opening the
/// first row's on Shift+F10 (`open`). With `steer` the list is one Tab
/// stop whose rows take no focus (a cursor of its own), and each menu
/// gives the focus to the list as it closes; without it the rows are
/// stops and the menus leave the focus to `nsh/base`. "Delete" removes the
/// row, and with it the menu: it gives the focus to the list itself, as
/// the menu's events stop with it. Logs the focus the list, the rows and
/// the "Other" button take, and each `onCloseAutoFocus` ("auto").
fn files(steer: bool) -> impl IntoElement {
    let list = element_ref();
    let rows = signal(vec!["Roadmap", "Notes"]);
    let open = signal(None::<&'static str>);
    let log = signal(String::from("log"));
    let note = move |what: &str| log.update(|l| *l = format!("{l} {what}"));
    let row = move |name: &'static str| {
        context_menu()
            .open(move || Some(open.get() == Some(name)))
            .on_open_change(move |e: &ContextMenuEvents| {
                if let ContextMenuEvents::OpenChange(now, _) = e {
                    open.set(now.then_some(name));
                }
            })
            .on_close_auto_focus(move || {
                note("auto");
                if steer {
                    list.focus();
                }
            })
            .trigger(
                view()
                    .test_id(name)
                    .focusable(!steer)
                    .on_focus(move || note(name))
                    .h(px(40.0))
                    .child(text(name)),
            )
            .child(
                dropdown_menu_item()
                    .on_select(move || {
                        rows.update(|r| r.retain(|n| *n != name));
                        list.focus();
                    })
                    .child("Delete"),
            )
            .child(dropdown_menu_item().child("Rename"))
    };
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(text(move || log.get()))
        .child(button().on_focus(move || note("other")).child("Other"))
        .child(
            view()
                .test_id("list")
                .element_ref(&list)
                .focusable(steer)
                .w(px(200.0))
                .on_focus(move || note("list"))
                .on_context_menu(move |_: &ContextMenuEvent| {
                    open.set(rows.get_untracked().first().copied());
                })
                .child(dynamic(move || {
                    view().children(rows.get().into_iter().map(row))
                })),
        )
}

#[component]
fn Steered() -> impl IntoElement {
    files(true)
}

#[component]
fn Unsteered() -> impl IntoElement {
    files(false)
}

/// The list focused (Tab past "Other"), Shift+F10 opens its first row's
/// menu on its first item.
fn open_from_the_list() -> Headless {
    let mut app = start_on::<Steered>(Os::Linux);
    app.press_keys(&["Tab", "Tab"]).unwrap();
    app.wait_for("text:log other list").unwrap();
    app.press_key("Shift+F10").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Rename"));
    app
}

/// Escape closes the menu of a row that takes no focus: the app gives
/// the focus back to the list, which keys keep moving in.
#[test]
fn escape_gives_the_focus_where_the_app_says() {
    let mut app = open_from_the_list();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"));
    assert!(app.shows("log other list auto list"));
}

/// "Delete" removes the row, and with it the menu and its trigger: the
/// focus the item gives to the list outranks the trigger's.
#[test]
fn an_item_that_removes_the_trigger_gives_the_focus_itself() {
    let mut app = open_from_the_list();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Roadmap"));
    assert!(app.shows("log other list list"));
}

/// A press outside closes it and keeps the focus where it pressed: no
/// `onCloseAutoFocus`.
#[test]
fn a_press_outside_keeps_the_focus_where_it_pressed() {
    let mut app = open_from_the_list();
    app.press("role:button[Other]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"));
    assert!(app.shows("log other list"));
}

/// Without the app moving it, the focus goes back to the trigger, as
/// `nsh/base` gives it.
#[test]
fn otherwise_the_focus_goes_back_to_the_trigger() {
    let mut app = start_on::<Unsteered>(Os::Linux);
    app.press_keys(&["Tab", "Tab"]).unwrap();
    app.wait_for("text:log other Roadmap").unwrap();
    app.press_key("Shift+F10").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Rename"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"));
    assert!(app.shows("log other Roadmap auto Roadmap"));
}

/// A context menu in a scope putting the checks at the rows' start and the
/// menus in sheets.
#[component]
fn HostMenu() -> impl IntoElement {
    view().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("menu-item-check-side", 1)
                    .set("menu-presentation", 2),
            )
            .child(
                context_menu()
                    .trigger(view().test_id("area").w(px(200.0)).h(px(40.0)))
                    .child(dropdown_menu_item().child("Rename"))
                    .child(dropdown_menu_checkbox_item().checked(true).child("Pinned")),
            ),
    )
}

/// A context menu follows the menu tokens as a dropdown menu does:
/// `menu-presentation` 2 opens it as a sheet on a desktop, and
/// `menu-item-check-side` 1 puts a checkbox row's check at its start.
#[test]
fn a_context_menu_follows_the_hosts_menu_tokens() {
    let mut app = start::<HostMenu>(true);
    right_click(&mut app, "id:area");
    let popup = popup_of(&app, "role:menuitem[Rename]");
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert_eq!((b.origin.y + b.size.height).0, 600.0, "a sheet: {b:?}");
    let row = "role:menuitemcheckbox[Pinned]";
    let screen = app.screen();
    let id = screen.id(row).unwrap();
    let first = screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == id && n.bounds.size.width.0 > 0.0)
        .min_by(|a, b| a.bounds.origin.x.0.total_cmp(&b.bounds.origin.x.0))
        .unwrap();
    let label = common::bounds(&app, &format!("{row} >> text:Pinned"));
    assert!(first.bounds.origin.x < label.origin.x, "the check first");
    assert_eq!(
        (first.bounds.size.width.0, first.bounds.size.height.0),
        (16.0, 16.0)
    );
}
