//! `DropdownMenu` in a headless engine: its trigger opens it, items report
//! and close it, checkbox and radio items report the values they ask for
//! and draw their check at the row's end, `inset` rows line up with icon
//! rows, disabled items and labels are passed over, the popup surface and its
//! shadow reach the popup, a scope around the menu reaches it, row sizes
//! with a pointer and on touch screens (a sheet), the highlight, the rows'
//! corners concentric in the popup's, submenus (their trigger lit while
//! focused and while open, closing after a grace as the pointer leaves),
//! Tab closing every level, and the popup's zoom from where it lines up
//! with its trigger.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{length, light, radius, start, start_on, start_styled};
use nsh_base::OpenChangeReason;
use nsh_core::{Checked, MountItem, NodeId, PointerEvents, platform::Os, prelude::*};
use nsh_longbridge::{
    ButtonVariant, DropdownMenuEvent, IconName, MenuItemVariant, ScopeTokens, Size,
    ThemeAppearance, button, dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_item,
    dropdown_menu_label, dropdown_menu_radio_group, dropdown_menu_radio_item,
    dropdown_menu_separator, dropdown_menu_shortcut, dropdown_menu_sub, dropdown_menu_sub_trigger,
    foundation::{
        menu::{
            MENU_ITEM_DESCRIPTION_FOCUS_FOREGROUND, MENU_ITEM_DESCRIPTION_FOREGROUND,
            MENU_ITEM_FOCUS, MENU_ITEM_FOCUS_FOREGROUND, MENU_ITEM_ICON_FOREGROUND, MENU_PADDING,
        },
        popup::POPOVER_RADIUS,
    },
    icon,
    theme::semantic::{BORDER_WIDTH, POPOVER, POPOVER_FOREGROUND},
    theme_scope, tooltip,
};
use nsh_testing::Headless;

/// A menu with every kind of part, writing down what it reports.
#[component]
fn Account() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    let status_bar = signal(true);
    let position = signal(Some(SharedString::from("bottom")));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            dropdown_menu()
                .trigger(button().variant(ButtonVariant::Outline).child("Open"))
                .on_open_change(move |e: &DropdownMenuEvent| {
                    if let DropdownMenuEvent::OpenChange(open, reason) = e {
                        note(format!("open:{open}:{reason:?}"));
                    }
                })
                .child(dropdown_menu_label().child("My Account"))
                .child(
                    dropdown_menu_item()
                        .on_select(move || note("profile".into()))
                        .child("Profile")
                        .child(dropdown_menu_shortcut().child("⇧⌘P")),
                )
                .child(
                    dropdown_menu_item()
                        .icon(IconName::Settings)
                        .on_select(move || note("settings".into()))
                        .child("Settings"),
                )
                .child(
                    dropdown_menu_item()
                        .disabled(true)
                        .on_select(move || note("billing".into()))
                        .child("Billing"),
                )
                .child(dropdown_menu_separator())
                .child(
                    dropdown_menu_sub()
                        .trigger(
                            dropdown_menu_sub_trigger()
                                .test_id("sub-invite")
                                .icon(IconName::User)
                                .child("Invite users"),
                        )
                        .child(
                            dropdown_menu_item()
                                .on_select(move || note("email".into()))
                                .child("Email"),
                        ),
                )
                .child(
                    dropdown_menu_checkbox_item()
                        .checked(move || status_bar.get())
                        .on_change(move |checked: &bool| {
                            note(format!("status:{checked}"));
                            status_bar.set(*checked);
                        })
                        .child("Status Bar"),
                )
                .child(
                    dropdown_menu_radio_group()
                        .value(move || position.get())
                        .on_change(move |value: &SharedString| {
                            note(format!("position:{value}"));
                            position.set(Some(value.clone()));
                        })
                        .child(dropdown_menu_radio_item().value("top").child("Top"))
                        .child(dropdown_menu_radio_item().value("bottom").child("Bottom")),
                )
                .child(
                    dropdown_menu_item()
                        .variant(MenuItemVariant::Destructive)
                        .on_select(move || note("logout".into()))
                        .child("Log out"),
                ),
        )
        .child(view().test_id("away").w(px(200.0)).h(px(40.0)))
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// The submenu's trigger row, by the app's test id.
const SUB_TRIGGER: &str = "id:sub-invite";

/// The same row by its role: `nsh/base` makes it the submenu's item, which
/// opens the submenu when pressed.
const SUB_SLOT: &str = "role:menuitem[Invite users] >> nth=0";

fn open(app: &mut Headless) {
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

#[test]
fn the_trigger_opens_it_and_an_item_closes_it() {
    let mut app = start::<Account>(true);
    assert!(!app.shows("Profile"));
    open(&mut app);
    assert!(app.screen().matches("role:menuitem[Profile ⇧⌘P]").unwrap());
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Open]")
            .unwrap()
            .expanded,
        Some(true)
    );
    app.press("role:menuitem[Settings]").unwrap();
    app.wait_for("text:/log:open:true:TriggerPress,settings,open:false:Select/")
        .unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Profile"));
}

/// A menu whose item signs out, removing the menu with the signed-in page.
#[component]
fn SignOut() -> impl IntoElement {
    let signed_in = signal(true);
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        when(
            move || signed_in.get(),
            move || {
                dropdown_menu()
                    .trigger(button().child("Open"))
                    .child(
                        dropdown_menu_item()
                            .on_select(move || signed_in.set(false))
                            .child("Sign out"),
                    )
                    .child(dropdown_menu_item().child("Rename"))
            },
        )
        .otherwise(|| text("signed out")),
    )
}

#[test]
fn an_item_that_removes_its_menu_leaves_no_panic() {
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
    let mut app = start::<SignOut>(true);
    open(&mut app);
    app.press("role:menuitem[Sign out]").unwrap();
    app.wait_for("signed out").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("signed out"));
    assert_eq!(DISPOSED.load(Ordering::SeqCst), 0);
}

/// A menu with an item that opens a page.
#[component]
fn Links() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().child("Open"))
            .child(dropdown_menu_item().child("Rename"))
            .child(
                dropdown_menu_item()
                    .role(Some(AccessibilityRole::Link))
                    .child("Documentation"),
            ),
    )
}

#[test]
fn an_item_takes_a_role() {
    let mut app = start::<Links>(true);
    open(&mut app);
    assert!(app.screen().matches("role:menuitem[Rename]").unwrap());
    assert!(app.screen().matches("role:link[Documentation]").unwrap());
}

#[test]
fn a_disabled_item_and_a_label_are_not_chosen() {
    let mut app = start::<Account>(true);
    open(&mut app);
    let screen = app.screen();
    assert!(
        screen
            .accessibility_state("role:menuitem[Billing]")
            .unwrap()
            .disabled
    );
    // A label is text, not an item.
    assert!(screen.shows("My Account"));
    assert!(!screen.matches("role:menuitem[My Account]").unwrap());
    let _ = app.press("role:menuitem[Billing]");
    assert!(app.shows("Profile"));
    assert!(!app.shows("billing"));
}

/// Presses `name` and lets the highlight follow.
fn key(app: &mut Headless, name: &str) {
    app.press_key(name).unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
}

/// A label is a heading, as Select's group headers are: screen readers
/// move between groups by it. It stays out of the keys' way.
#[test]
fn a_label_is_a_header_the_keys_pass_over() {
    let mut app = start::<Account>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:header[My Account]").unwrap());
    assert!(highlighted(&app, "role:menuitem[Profile ⇧⌘P]"));
    // Up from the first item goes around to the last (a destructive item,
    // lit in its own color), not onto the label; down from there comes
    // back to the first.
    key(&mut app, "ArrowUp");
    assert!(!highlighted(&app, "role:menuitem[Profile ⇧⌘P]"));
    assert!(!highlighted(&app, "role:header[My Account]"));
    key(&mut app, "ArrowDown");
    assert!(highlighted(&app, "role:menuitem[Profile ⇧⌘P]"));
    // Home from further down lands on the first item, not the label.
    key(&mut app, "ArrowDown");
    key(&mut app, "Home");
    assert!(highlighted(&app, "role:menuitem[Profile ⇧⌘P]"));
    assert!(!highlighted(&app, "role:header[My Account]"));
}

#[test]
fn a_checkbox_item_asks_for_the_other_value() {
    let mut app = start::<Account>(true);
    open(&mut app);
    let state = app
        .screen()
        .accessibility_state("role:menuitemcheckbox[Status Bar]")
        .unwrap();
    assert_eq!(state.checked, Some(Checked::True));
    app.press("role:menuitemcheckbox[Status Bar]").unwrap();
    app.wait_for("text:/status:false/").unwrap();
    open(&mut app);
    let state = app
        .screen()
        .accessibility_state("role:menuitemcheckbox[Status Bar]")
        .unwrap();
    assert_eq!(state.checked, Some(Checked::False));
}

#[test]
fn a_radio_item_reports_its_value_each_time_it_is_chosen() {
    let mut app = start::<Account>(true);
    open(&mut app);
    let screen = app.screen();
    assert_eq!(
        screen
            .accessibility_state("role:menuitemradio[Bottom]")
            .unwrap()
            .checked,
        Some(Checked::True)
    );
    assert_eq!(
        screen
            .accessibility_state("role:menuitemradio[Top]")
            .unwrap()
            .checked,
        Some(Checked::False)
    );
    // The values reported, in order.
    let reported = |app: &Headless| -> Vec<String> {
        let texts = app.screen().texts();
        let log = texts.iter().find(|t| t.starts_with("log:")).unwrap();
        log["log:".len()..]
            .split(',')
            .filter_map(|e| e.strip_prefix("position:"))
            .map(String::from)
            .collect()
    };
    // The checked item reports its value too, and closes the menu as any
    // item does; then another item, then that one again.
    app.press("role:menuitemradio[Bottom]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(reported(&app), ["bottom"]);
    assert!(!app.shows("Top"), "the menu closed");
    open(&mut app);
    app.press("role:menuitemradio[Top]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    open(&mut app);
    app.press("role:menuitemradio[Top]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(reported(&app), ["bottom", "top", "top"]);
}

#[test]
fn a_submenu_opens_beside_its_trigger() {
    let mut app = start::<Account>(true);
    open(&mut app);
    assert!(!app.shows("Email"));
    app.press(SUB_SLOT).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // Its first item is level with its trigger (`menu-sub-offset`), beside
    // the menu.
    let trigger = common::bounds(&app, SUB_TRIGGER);
    let email = common::bounds(&app, "role:menuitem[Email]");
    assert_eq!(email.origin.y, trigger.origin.y);
    assert!(email.origin.x > trigger.origin.x + trigger.size.width);
    app.press("role:menuitem[Email]").unwrap();
    app.wait_for("text:/email/").unwrap();
}

#[test]
fn the_keys_open_it_on_its_first_item_highlighted() {
    let mut app = start::<Account>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let style = app
        .screen()
        .view_style("role:menuitem[Profile ⇧⌘P]")
        .unwrap()
        .unwrap();
    assert_eq!(style.background_color, light(MENU_ITEM_FOCUS));
    app.press_key("Enter").unwrap();
    app.wait_for("text:/profile/").unwrap();
}

#[test]
fn rows_take_the_menus_size() {
    let mut app = start::<Account>(true);
    open(&mut app);
    assert_eq!(common::size(&app, "role:menuitem[Profile ⇧⌘P]").1, 28.0);
    // The shortcut sits at the row's end.
    let row = common::bounds(&app, "role:menuitem[Profile ⇧⌘P]");
    let shortcut = common::bounds(&app, "text:⇧⌘P");
    let end = (row.origin.x + row.size.width).0;
    assert!((shortcut.origin.x + shortcut.size.width).0 > end - 12.0);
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

/// The popup: the parent of the rows' column.
fn popup(app: &Headless) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let row = app.screen().id("role:menuitem[Profile ⇧⌘P]").unwrap();
    // The nearest ancestor with the popover fill.
    let mut at = row;
    loop {
        let n = nodes.iter().find(|n| n.id == at).unwrap();
        let style = app
            .screen()
            .view_style(&format!("view:{}", n.parent))
            .unwrap();
        if style.is_some_and(|s| s.background_color == light(POPOVER)) {
            return n.parent;
        }
        at = n.parent;
    }
}

#[test]
fn the_surface_and_its_shadow_reach_the_popup() {
    let mut app = start::<Account>(true);
    let styles = watch_styles(&mut app);
    open(&mut app);
    let popup = popup(&app);
    let style = styles.lock().unwrap().get(&popup).cloned().unwrap();
    let shadows = style
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    assert_eq!(shadows, 2, "tier 3 has two layers: {style:?}");
    assert_eq!(style.border_radius.0, 8.0);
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
    // At least `menu-min-width` wide, its rows inside `menu-padding`.
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert!(b.size.width.0 >= 128.0);
    let row = common::bounds(&app, "role:menuitem[Profile ⇧⌘P]");
    assert_eq!((row.origin.x - b.origin.x).0, 5.0);
}

/// The rows sit `menu-padding` and the edge inside the popup's corners:
/// theirs are `popover-radius` less both (3 in 8).
#[test]
fn the_rows_corners_are_concentric_in_the_popups() {
    let (mut app, styles) = start_styled::<Account>(true);
    open(&mut app);
    let popup = popup(&app);
    let outer = radius(&app, &styles, &format!("view:{popup}"));
    assert_eq!(outer, length(POPOVER_RADIUS));
    let expected = outer - length(MENU_PADDING) - length(BORDER_WIDTH);
    assert_eq!(expected, 3.0);
    for row in ["Profile ⇧⌘P", "Settings", "Log out"] {
        let row = format!("role:menuitem[{row}]");
        assert_eq!(radius(&app, &styles, &row), expected, "{row}");
    }
    assert_eq!(radius(&app, &styles, SUB_TRIGGER), expected);
}

/// The chevron at the end of the row `selector` names: its last view.
fn chevron(app: &Headless, selector: &str) -> NodeId {
    let screen = app.screen();
    let row = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .rfind(|n| n.parent == row)
        .unwrap()
        .id
}

/// The icon at the start of the row `selector` names: its first view.
fn leading_icon(app: &Headless, selector: &str) -> NodeId {
    let screen = app.screen();
    let row = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .find(|n| n.parent == row)
        .unwrap()
        .id
}

/// The submenu's trigger row takes the highlight, its chevron in the
/// highlight's text color, while the keys focus it and while its submenu
/// is open with the highlight on one of the submenu's rows. From TSX.
#[test]
fn from_tsx_a_sub_trigger_is_lit_while_focused_and_while_its_submenu_is_open() {
    let (mut app, strokes) = common::start_tsx_dark("tests/tsx/dropdown_menu_sub.tsx");
    let trigger = SUB_TRIGGER;
    let lit = Some(common::dark(MENU_ITEM_FOCUS).0);
    let chevron_color = |app: &Headless| {
        let chevron = format!("view:{}", chevron(app, trigger));
        common::stroke(app, &strokes, &chevron)
    };
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(
        chevron_color(&app),
        common::dark(MENU_ITEM_ICON_FOREGROUND),
        "at rest"
    );
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.shows("Email"), "the submenu is closed");
    assert_eq!(common::fill(&app, trigger), lit);
    assert_eq!(
        chevron_color(&app),
        common::dark(MENU_ITEM_FOCUS_FOREGROUND)
    );
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press(SUB_SLOT).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // The pointer on a row of the submenu takes the highlight there; the
    // trigger stays lit.
    app.hover("role:menuitem[Email]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, "role:menuitem[Email]"), lit);
    assert_eq!(common::fill(&app, trigger), lit);
    assert_eq!(
        chevron_color(&app),
        common::dark(MENU_ITEM_FOCUS_FOREGROUND)
    );
}

/// From Rust, where the app makes `dropdown_menu_sub_trigger()` outside
/// its `DropdownMenuSub` (no context of the submenu reaches it): the
/// trigger row's fill, label, icon and chevron take the highlight while
/// its submenu is open, with the highlight on one of the submenu's rows
/// and with the pointer gone from both menus.
#[test]
fn from_rust_a_sub_trigger_is_lit_while_its_submenu_is_open() {
    let (mut app, strokes) = common::start_dark::<Account>();
    let stroke =
        |app: &Headless, node: NodeId| common::stroke(app, &strokes, &format!("view:{node}"));
    let label = |app: &Headless| app.screen().span_style("text:Invite users").unwrap().color;
    let (rest, icon_rest) = (
        common::dark(POPOVER_FOREGROUND),
        common::dark(MENU_ITEM_ICON_FOREGROUND),
    );
    let (lit, lit_text) = (
        Some(common::dark(MENU_ITEM_FOCUS).0),
        common::dark(MENU_ITEM_FOCUS_FOREGROUND),
    );
    open(&mut app);
    assert_eq!(common::fill(&app, SUB_TRIGGER), None, "at rest");
    assert_eq!(label(&app), rest, "at rest");
    assert_eq!(
        stroke(&app, leading_icon(&app, SUB_TRIGGER)),
        icon_rest,
        "at rest"
    );
    assert_eq!(
        stroke(&app, chevron(&app, SUB_TRIGGER)),
        icon_rest,
        "at rest"
    );
    app.press(SUB_SLOT).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.hover("role:menuitem[Email]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, "role:menuitem[Email]"), lit);
    for at in ["the pointer in the submenu", "the pointer away"] {
        assert!(app.shows("Email"), "{at}: the submenu is open");
        assert_eq!(common::fill(&app, SUB_TRIGGER), lit, "{at}");
        assert_eq!(label(&app), lit_text, "{at}");
        assert_eq!(
            stroke(&app, leading_icon(&app, SUB_TRIGGER)),
            lit_text,
            "{at}"
        );
        assert_eq!(stroke(&app, chevron(&app, SUB_TRIGGER)), lit_text, "{at}");
        app.hover("away").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
    }
}

/// A menu with a submenu and a disabled one.
#[component]
fn Subs() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().child("Open"))
            .child(dropdown_menu_item().child("Profile"))
            .child(
                dropdown_menu_sub()
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("sub-share")
                            .child("Share"),
                    )
                    .child(dropdown_menu_item().child("Email")),
            )
            .child(
                dropdown_menu_sub()
                    .disabled(true)
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("sub-export")
                            .child("Export"),
                    )
                    .child(dropdown_menu_item().child("PDF")),
            )
            .child(dropdown_menu_item().child("Log out")),
    )
}

/// The trigger row of the submenu `label` opens (its test id is
/// `sub-<the label's first word, lowercase>`).
fn sub_row(label: &str) -> String {
    let word = label.split(' ').next().unwrap_or(label).to_lowercase();
    format!("id:sub-{word}")
}

/// The pointer lights a submenu's trigger as it does any row (it takes
/// the focus there and opens the submenu), and the light goes with the
/// focus as the pointer moves on to another row and the submenu closes
/// after `nsh/base`'s grace; a press anywhere on the
/// trigger row opens the submenu. A disabled submenu's trigger never
/// lights under the pointer.
#[test]
fn the_pointer_lights_a_sub_trigger_only_while_it_has_the_focus() {
    let (mut app, strokes) = common::start_dark::<Subs>();
    open(&mut app);
    let lit = Some(common::dark(MENU_ITEM_FOCUS).0);
    let chevron_color = |app: &Headless, label: &str| {
        let chevron = format!("view:{}", chevron(app, &sub_row(label)));
        common::stroke(app, &strokes, &chevron)
    };
    app.hover(&sub_row("Export")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, &sub_row("Export")), None);
    assert_eq!(
        chevron_color(&app, "Export"),
        common::dark(MENU_ITEM_ICON_FOREGROUND)
    );
    assert!(!app.shows("PDF"));
    app.hover(&sub_row("Share")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Email"), "the pointer opens it");
    assert_eq!(common::fill(&app, &sub_row("Share")), lit);
    assert_eq!(
        chevron_color(&app, "Share"),
        common::dark(MENU_ITEM_FOCUS_FOREGROUND)
    );
    // Another row closes it once the pointer stays there past `nsh/base`'s
    // grace (300), which keeps it for a pointer on its way to the submenu.
    app.hover("role:menuitem[Profile]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("Email"), "kept while the pointer may head to it");
    assert_eq!(common::fill(&app, "role:menuitem[Profile]"), lit);
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Email"), "another row closes it");
    assert_eq!(common::fill(&app, "role:menuitem[Profile]"), lit);
    assert_eq!(common::fill(&app, &sub_row("Share")), None);
    assert_eq!(
        chevron_color(&app, "Share"),
        common::dark(MENU_ITEM_ICON_FOREGROUND)
    );
    app.press(&sub_row("Share")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Email"), "a press on the row opens it");
}

/// A disabled submenu's trigger row keeps the pointer (as a disabled item
/// does), rather than letting it through to the menu: a tooltip on it (why
/// it is off) can show, and it never lights nor opens its submenu. The
/// headless pointer reaches a view that lets it through anyway, so the
/// mounted `pointerEvents` is checked.
#[test]
fn a_disabled_sub_trigger_keeps_the_pointer() {
    let mut app = start::<Subs>(true);
    let seen = Arc::new(Mutex::new(HashMap::<NodeId, PointerEvents>::new()));
    let props = seen.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewProps { id, props: p } = item {
                props.lock().unwrap().insert(*id, p.pointer_events);
            }
        }
    });
    open(&mut app);
    let row = app.screen().id(&sub_row("Export")).unwrap();
    let pointer = seen.lock().unwrap().get(&row).copied();
    assert!(
        pointer.is_none_or(|p| p != PointerEvents::None),
        "{pointer:?}"
    );
    app.hover(&sub_row("Export")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, &sub_row("Export")), None, "no highlight");
    assert!(!app.shows("PDF"), "the pointer does not open it");
}

/// From TSX a menu's rows take tooltips (`tooltip` is a host prop of
/// every component), which show under the pointer while the menu is open:
/// an item's, and a disabled submenu's trigger's (why it is off), which
/// neither lights nor opens.
#[test]
fn from_tsx_a_rows_tooltip_shows_in_the_open_menu() {
    let mut app = common::start_tsx("tests/tsx/dropdown_menu_sub_disabled.tsx", true);
    open(&mut app);
    app.hover("id:profile").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Item tip"), "an item's tooltip shows");
    app.hover("id:sub-export").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(
        app.shows("Needs a paid plan"),
        "the disabled trigger's shows"
    );
    assert_eq!(common::fill(&app, "id:sub-export"), None, "no highlight");
    assert!(!app.shows("PDF"), "the pointer does not open it");
    // A row of a submenu: its tooltip shows too.
    app.hover("id:sub-share").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Copy link"), "the submenu opened");
    app.hover("id:share-link").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Anyone with it"), "a submenu row's tooltip shows");
}

/// A disabled submenu's trigger is dimmed like a disabled item and says
/// so to screen readers; the keys pass it over, and neither a press, the
/// pointer nor the keys open it.
#[test]
fn a_disabled_submenus_trigger_is_dimmed_skipped_and_never_opens() {
    let mut app = start::<Subs>(true);
    open(&mut app);
    let screen = app.screen();
    let opacity = |selector: &str| screen.view_style(selector).unwrap().unwrap().opacity;
    // `opacity-disabled`, a disabled item's.
    assert_eq!(opacity(&sub_row("Export")), 0.5);
    assert_eq!(opacity(&sub_row("Share")), 1.0);
    for item in [sub_row("Export"), "role:menuitem[Export] >> nth=0".into()] {
        assert!(
            screen.accessibility_state(&item).unwrap().disabled,
            "{item}"
        );
    }
    let pressed = app.press(&sub_row("Export"));
    assert!(pressed.is_err_and(|e| e.contains("is disabled")));
    app.hover(&sub_row("Export")).unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("PDF"), "the pointer does not open it");
    // The keys go from Share to Log out and back, past Export.
    app.hover("role:menuitem[Profile]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let lit = common::light(MENU_ITEM_FOCUS);
    for (key, row) in [
        ("ArrowDown", sub_row("Share")),
        ("ArrowDown", "role:menuitem[Log out]".into()),
        ("ArrowUp", sub_row("Share")),
    ] {
        app.press_key(key).unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_eq!(common::fill(&app, &row), lit, "{key} to {row}");
    }
    assert!(!app.shows("PDF"));
}

/// A menu in a dark scope that also changes `popover`.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(
        theme_scope()
            .appearance(ThemeAppearance::Dark)
            .tokens(ScopeTokens::new().set("menu-item-focus", "#2563eb"))
            .child(
                dropdown_menu()
                    .trigger(button().child("Open"))
                    .child(dropdown_menu_item().child("Profile")),
            ),
    )
}

#[test]
fn a_scope_around_the_menu_reaches_its_popup_and_rows() {
    let mut app = start::<Scoped>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let screen = app.screen();
    let popup = popup_of(&app);
    let fill = screen
        .view_style(&format!("view:{popup}"))
        .unwrap()
        .unwrap();
    let base = nsh_base::Theme::default().into_tokens();
    let dark = nsh_longbridge::theme::resolve_color_in(&base, &[], true, POPOVER).dark;
    assert_eq!(fill.background_color, Some(nsh_core::Color::from(dark).0));
    let row = screen
        .view_style("role:menuitem[Profile]")
        .unwrap()
        .unwrap();
    assert_eq!(row.background_color, common::css("#2563eb"));
}

/// The popup of the only row: its row's parent chain's first fill.
fn popup_of(app: &Headless) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id("role:menuitem[Profile]").unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            return parent;
        }
        at = parent;
    }
}

/// A `sm` menu a Rust app makes, with a submenu whose trigger it passes as
/// the submenu's slot content.
#[component]
fn SmallSubs() -> impl IntoElement {
    view().child(
        dropdown_menu()
            .size(Size::Sm)
            .default_open(true)
            .trigger(button().child("Open"))
            .child(dropdown_menu_item().icon(IconName::User).child("Profile"))
            .child(
                dropdown_menu_sub()
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("sub-share")
                            .icon(IconName::User)
                            .child("Share"),
                    )
                    .child(dropdown_menu_item().child("Email")),
            ),
    )
}

/// From Rust, a submenu's trigger takes the menu's size as the items do:
/// its row as tall as theirs and its icon as large (the menu's context
/// reaches slot content where the submenu places it).
#[test]
fn from_rust_a_sub_trigger_takes_the_menus_size() {
    let app = start::<SmallSubs>(true);
    let item = "role:menuitem[Profile]";
    let trigger = &sub_row("Share");
    assert_eq!(common::size(&app, item).1, 24.0);
    assert_eq!(common::size(&app, trigger).1, 24.0);
    let icon =
        |selector: &str| common::size(&app, &format!("view:{}", leading_icon(&app, selector)));
    assert_eq!(icon(item), (14.0, 14.0));
    assert_eq!(icon(trigger), (14.0, 14.0));
}

/// A small menu and a large one.
#[component]
fn Sizes() -> impl IntoElement {
    view().child(
        dropdown_menu()
            .size(Size::Xs)
            .default_open(true)
            .trigger(button().child("Small"))
            .child(dropdown_menu_item().child("Tiny")),
    )
}

#[test]
fn touch_screens_get_a_sheet_of_taller_rows() {
    let desktop = start::<Sizes>(true);
    assert_eq!(common::size(&desktop, "role:menuitem[Tiny]").1, 20.0);
    let mut touch = start::<Sizes>(false);
    touch.run_for(Duration::from_millis(600)).unwrap();
    assert_eq!(common::size(&touch, "role:menuitem[Tiny]").1, 44.0);
    // A sheet: as wide as the window.
    let popup = popup_of_item(&touch, "role:menuitem[Tiny]");
    assert_eq!(common::size(&touch, &format!("view:{popup}")).0, 800.0);
}

/// A menu closed at first, to watch its sheet's style as it opens.
#[component]
fn Closed() -> impl IntoElement {
    view().child(
        dropdown_menu()
            .trigger(button().child("More"))
            .child(dropdown_menu_item().child("Rename")),
    )
}

#[test]
fn the_sheet_is_a_drawer_square_at_the_bottom() {
    // Top corners `menu-sheet-radius` (10), square bottom ones and a top
    // edge alone, not the popup's corners and edge all round: it meets the
    // bottom of the window. Its rows `menu-sheet-padding` (8) inside.
    let mut app = start::<Closed>(false);
    let styles = watch_styles(&mut app);
    app.press("role:button[More]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    let sheet = popup_of_item(&app, "role:menuitem[Rename]");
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
    let b = common::bounds(&app, &format!("view:{sheet}"));
    let row = common::bounds(&app, "role:menuitem[Rename]");
    assert_eq!((row.origin.x - b.origin.x).0, 8.0);
}

fn popup_of_item(app: &Headless, selector: &str) -> NodeId {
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

/// Three 300-wide menus above their triggers along the window's bottom,
/// aligned to the start, the center and the end of their trigger.
#[component]
fn AlignedAbove() -> impl IntoElement {
    let menu = |align: Align, name: &'static str| {
        view().self_start().child(
            dropdown_menu()
                .placement(Placement::Top)
                .align(align)
                .content_style(|s| s.w(px(300.0)))
                .trigger(button().child(name))
                .child(dropdown_menu_item().child(format!("{name} row"))),
        )
    };
    view()
        .pt(px(540.0))
        .px(px(40.0))
        .flex_row()
        .justify_between()
        .child(menu(Align::Start, "Start"))
        .child(menu(Align::Center, "Center"))
        .child(menu(Align::End, "End"))
}

/// Where `popup`'s scale origin is, as fractions of its width and height,
/// in the style the host last got for it.
fn scale_origin(styles: &common::Styles, popup: NodeId) -> (f32, f32) {
    let origin = styles.lock().unwrap()[&popup].transform_origin;
    let fraction = |l: DefiniteLength| match l {
        DefiniteLength::Fraction(f) => f.0,
        DefiniteLength::Absolute(a) => panic!("{a:?}, not a fraction"),
    };
    (fraction(origin.x), fraction(origin.y))
}

/// A popup zooms out of its trigger: from the point of its edge facing the
/// trigger where it lines up with the trigger, a corner when it is aligned
/// to the trigger's start or end, as Radix's
/// `--radix-dropdown-menu-content-transform-origin`.
#[test]
fn an_aligned_menu_zooms_from_where_it_meets_its_trigger() {
    for (name, expected) in [
        ("Start", (0.0, 1.0)),
        ("Center", (0.5, 1.0)),
        ("End", (1.0, 1.0)),
    ] {
        let mut app = start::<AlignedAbove>(true);
        let styles = watch_styles(&mut app);
        app.press(&format!("role:button[{name}]")).unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        let popup = popup_of_item(&app, &format!("role:menuitem[{name} row]"));
        let b = common::bounds(&app, &format!("view:{popup}"));
        let trigger = common::bounds(&app, &format!("role:button[{name}]"));
        assert!(b.origin.y < trigger.origin.y, "{name}: above, {b:?}");
        match name {
            "Start" => assert_eq!(b.origin.x, trigger.origin.x, "{name}"),
            "End" => assert_eq!(end(b), end(trigger), "{name}"),
            _ => {}
        }
        assert_eq!(scale_origin(&styles, popup), expected, "{name}");
    }
}

/// A menu below its trigger, aligned to its start (the default).
#[component]
fn AlignedBelow() -> impl IntoElement {
    view().pt(px(100.0)).px(px(100.0)).child(
        view().self_start().child(
            dropdown_menu()
                .content_style(|s| s.w(px(300.0)))
                .trigger(button().child("Open"))
                .child(dropdown_menu_item().child("Profile")),
        ),
    )
}

/// In a right-to-left layout a menu aligned to its trigger's start lines
/// up with the trigger's right edge, and zooms from its top right corner.
#[test]
fn in_a_right_to_left_layout_the_start_corner_is_the_right_one() {
    let mut app = common::start_rtl::<AlignedBelow>();
    let styles = watch_styles(&mut app);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let popup = popup_of(&app);
    let b = common::bounds(&app, &format!("view:{popup}"));
    let trigger = common::bounds(&app, "role:button[Open]");
    assert!(b.origin.y > trigger.origin.y, "below: {b:?}");
    assert_eq!(end(b), end(trigger), "lined up on the right");
    assert_eq!(scale_origin(&styles, popup), (1.0, 0.0));
}

/// A trigger with a tooltip, opened from the keyboard.
#[component]
fn TippedTrigger() -> impl IntoElement {
    view().pt(px(100.0)).pl(px(100.0)).child(
        view()
            .self_start()
            .tooltip(tooltip().delay(0.0).child("Hint"))
            .child(
                dropdown_menu()
                    .trigger(button().child("Open"))
                    .child(dropdown_menu_item().child("Profile")),
            ),
    )
}

/// The trigger's tooltip stays hidden while its menu is open (the menu
/// takes the focus, and its content counts among the open popups). On
/// Windows, whose keyboard focus shows a tooltip: on macOS only the pointer
/// does, so Tab would show no tooltip to keep out.
#[test]
fn a_triggers_tooltip_stays_out_of_its_open_menu() {
    let mut app = start_on::<TippedTrigger>(Os::Windows);
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Hint"), "the focused trigger's hint");
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Profile"), "opened from the keyboard");
    assert!(!app.shows("Hint"), "the tooltip shows over the open menu");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Profile"), "the first Escape closes the menu");
}

/// From TSX, a library `Button` as the trigger (it takes the press before
/// the trigger slot's view) opens and closes it; an item closes it.
#[test]
fn from_tsx_a_button_trigger_opens_and_closes_it() {
    let mut app = common::start_tsx("tests/tsx/dropdown_menu.tsx", true);
    let open = |app: &mut Headless| {
        app.press("role:button[Account]").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
    };
    open(&mut app);
    assert!(app.shows("Settings"));
    open(&mut app);
    assert!(!app.shows("Settings"), "a second press closes it");
    open(&mut app);
    app.press("role:menuitem[Settings]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Settings"), "an item closes it");
}

/// From TSX, with a library `Button` as the trigger, the keys open it on
/// its first item highlighted, as from Rust.
#[test]
fn from_tsx_the_keys_open_it_on_its_first_item_highlighted() {
    let mut app = common::start_tsx("tests/tsx/dropdown_menu.tsx", true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let style = app
        .screen()
        .view_style("role:menuitem[Profile]")
        .unwrap()
        .unwrap();
    assert_eq!(style.background_color, light(MENU_ITEM_FOCUS));
}

/// A menu whose trigger is at the window's right edge.
#[component]
fn AtTheEdge() -> impl IntoElement {
    view().items_end().child(
        dropdown_menu()
            .content_class(Some("w-[200px]".into()))
            .trigger(button().child("Edge"))
            .child(dropdown_menu_item().child("Profile")),
    )
}

/// The popup keeps `popover-margin` (4) from the window's edges, as a
/// popover does.
#[test]
fn the_popup_keeps_the_popover_margin_from_the_edges() {
    let mut app = start::<AtTheEdge>(true);
    app.press("role:button[Edge]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let popup = popup_of(&app);
    let b = common::bounds(&app, &format!("view:{popup}"));
    assert_eq!((b.origin.x + b.size.width).0, 800.0 - 4.0, "{b:?}");
}

/// A row's icon is 4 from its label, parts of one control (the Design
/// Guides' menu icon / label); the label keeps 8 to what sits at the row's
/// end, another lane (a shortcut, a submenu's chevron).
#[test]
fn an_icon_is_4_from_its_label_and_the_end_8() {
    let mut app = start::<Account>(true);
    open(&mut app);
    let settings = "role:menuitem[Settings]";
    let icon = common::bounds(&app, &format!("view:{}", leading_icon(&app, settings)));
    let label = common::bounds(&app, &format!("{settings} >> text:Settings"));
    assert_eq!((label.origin.x - icon.origin.x - icon.size.width).0, 4.0);
    let invite = common::bounds(&app, &format!("{SUB_TRIGGER} >> text:Invite users"));
    let sub_icon = common::bounds(&app, &format!("view:{}", leading_icon(&app, SUB_TRIGGER)));
    assert_eq!(
        (invite.origin.x - sub_icon.origin.x - sub_icon.size.width).0,
        4.0
    );
    // The end lane: the label (taking the room left), the row's gap of 4,
    // then the shortcut's and the chevron's start margin of 4.
    let profile = common::bounds(&app, "role:menuitem[Profile ⇧⌘P] >> text:Profile");
    let keys = common::bounds(&app, "role:menuitem[Profile ⇧⌘P] >> text:⇧⌘P");
    let arrow = common::bounds(&app, &format!("view:{}", chevron(&app, SUB_TRIGGER)));
    let end = |b: nsh_core::geometry::Bounds<Points>| (b.origin.x + b.size.width).0;
    assert_eq!(keys.origin.x.0 - end(profile), 8.0);
    assert_eq!(arrow.origin.x.0 - end(invite), 8.0);
    assert_eq!(arrow.size.width.0, 16.0);
}

/// A menu whose checkable items have icons, and a submenu with a width of
/// its own.
#[component]
fn Model() -> impl IntoElement {
    let fast = signal(true);
    let model = signal(Some(SharedString::from("large")));
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().child("Open"))
            .child(dropdown_menu_item().icon(IconName::Settings).child("Plain"))
            .child(
                dropdown_menu_checkbox_item()
                    .icon(IconName::Activity)
                    .checked(move || fast.get())
                    .close_on_select(false)
                    .on_change(move |checked: &bool| fast.set(*checked))
                    .child("Fast")
                    .child(dropdown_menu_shortcut().child("⌘F")),
            )
            .child(
                dropdown_menu_radio_group()
                    .value(move || model.get())
                    .on_change(move |value: &SharedString| model.set(Some(value.clone())))
                    .child(
                        dropdown_menu_radio_item()
                            .icon(IconName::User)
                            .value("small")
                            .child("Small"),
                    )
                    .child(
                        dropdown_menu_radio_item()
                            .icon(IconName::User)
                            .value("large")
                            .child("Large"),
                    ),
            )
            .child(
                dropdown_menu_sub()
                    .content_style(|s| s.w(px(240.0)))
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("sub-more")
                            .child("More"),
                    )
                    .child(dropdown_menu_item().child("Email")),
            ),
    )
}

/// The children of the row `selector` names, in order.
fn parts(app: &Headless, selector: &str) -> Vec<nsh_core::geometry::Bounds<Points>> {
    let screen = app.screen();
    let row = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == row)
        // A part not laid out (the side `menu-item-check-side` leaves) has
        // no bounds.
        .filter_map(|n| screen.layout(&format!("view:{}", n.id)).ok().flatten())
        .map(|l| l.bounds)
        .collect()
}

/// The right edge of `b`.
fn end(b: nsh_core::geometry::Bounds<Points>) -> f32 {
    (b.origin.x + b.size.width).0
}

/// The box holding the check of the checkable row `selector` names: the
/// row's last part.
fn indicator(app: &Headless, selector: &str) -> NodeId {
    let screen = app.screen();
    let row = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .rfind(|n| n.parent == row)
        .unwrap()
        .id
}

/// A checkable item's start is a plain row's: its icon at the row's
/// start, its label 4 after it; the box of its check is the row's last
/// part, at its end, after what sits there (a shortcut) and 8 from it.
#[test]
fn a_checkable_items_icon_leads_the_row_and_its_check_ends_it() {
    #[component]
    fn Leading() -> impl IntoElement {
        view().child(
            dropdown_menu().trigger(button().child("Open")).child(
                dropdown_menu_checkbox_item()
                    .icon(IconName::Activity)
                    .checked(true)
                    .child("Fast")
                    .child(dropdown_menu_shortcut().child("⌘F")),
            ),
        )
    }
    let mut app = start::<Leading>(true);
    open(&mut app);
    let row = "role:menuitemcheckbox[Fast ⌘F]";
    let b = common::bounds(&app, row);
    let label = common::bounds(&app, &format!("{row} >> text:Fast"));
    let keys = common::bounds(&app, &format!("{row} >> text:⌘F"));
    // The row's padding, the icon (16), the gap of 4.
    let boxes = parts(&app, row);
    assert_eq!((boxes[0].origin.x - b.origin.x).0, 8.0, "the icon first");
    assert_eq!((label.origin.x - b.origin.x).0, 8.0 + 16.0 + 4.0);
    // The check's box: 16 square, the row's padding of 8 after it, the end
    // lane's 8 before it.
    let mark = common::bounds(&app, &format!("view:{}", indicator(&app, row)));
    assert_eq!(*boxes.last().unwrap(), mark);
    assert_eq!((mark.size.width.0, mark.size.height.0), (16.0, 16.0));
    assert_eq!(end(mark), end(b) - 8.0, "at the row's end");
    assert_eq!(mark.origin.x.0 - end(keys), 8.0, "after the shortcut");
    assert_eq!(keys.origin.x.0 - end(label), 8.0);
}

/// Without an icon a checkable item's label starts where a plain row's
/// does (the row's padding of 8): the check sits at the row's end, its
/// box kept while unchecked, so the label of every row ends 32 from the
/// row's end at `md` (shadcn/ui's `pr-8`), checked or not.
#[test]
fn a_checkable_items_label_starts_as_a_plain_rows_and_its_check_sits_at_the_end() {
    let mut app = start::<Account>(true);
    open(&mut app);
    for (row, label) in [
        ("role:menuitemcheckbox[Status Bar]", "Status Bar"),
        ("role:menuitemradio[Top]", "Top"),
        ("role:menuitemradio[Bottom]", "Bottom"),
    ] {
        let b = common::bounds(&app, row);
        let l = common::bounds(&app, &format!("{row} >> text:{label}"));
        let mark = common::bounds(&app, &format!("view:{}", indicator(&app, row)));
        assert_eq!((l.origin.x - b.origin.x).0, 8.0, "{row}: the label's start");
        assert_eq!(
            (mark.size.width.0, mark.size.height.0),
            (16.0, 16.0),
            "{row}"
        );
        assert_eq!(end(mark), end(b) - 8.0, "{row}: the check's box at the end");
        assert_eq!(end(b) - end(l), 32.0, "{row}: the label's end");
        let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
        assert!((middle(mark) - middle(b)).abs() <= 0.5, "{row}: centered");
    }
    let plain = common::bounds(&app, "role:menuitem[Settings] >> text:Settings");
    let profile = common::bounds(&app, "role:menuitem[Profile ⇧⌘P] >> text:Profile");
    let status = common::bounds(&app, "role:menuitemcheckbox[Status Bar] >> text:Status Bar");
    assert_eq!(status.origin.x, profile.origin.x, "as a plain row's label");
    assert!(
        status.origin.x < plain.origin.x,
        "before an icon row's label"
    );
}

/// A checked radio item draws the check a checkbox item draws (the icon
/// size, 16 at `md`), not a smaller dot; an unchecked one draws nothing in
/// its box.
#[test]
fn a_radio_item_is_checked_with_the_checkbox_items_check() {
    let mut app = start::<Account>(true);
    open(&mut app);
    let marks = |row: &str| {
        let mark_box = indicator(&app, row);
        app.screen()
            .layout_nodes()
            .iter()
            .filter(|n| n.parent == mark_box)
            .map(|n| common::size(&app, &format!("view:{}", n.id)))
            .collect::<Vec<_>>()
    };
    let check = marks("role:menuitemcheckbox[Status Bar]");
    assert_eq!(check, vec![(16.0, 16.0)]);
    assert_eq!(marks("role:menuitemradio[Bottom]"), check);
    assert!(marks("role:menuitemradio[Top]").is_empty());
}

/// Rows of every kind, `inset` ones among them.
#[component]
fn Inset() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().child("Open"))
            .child(dropdown_menu_label().inset(true).child("Heading"))
            .child(dropdown_menu_item().icon(IconName::Settings).child("Icon"))
            .child(dropdown_menu_item().inset(true).child("Inset"))
            .child(
                dropdown_menu_checkbox_item()
                    .icon(IconName::Activity)
                    .checked(true)
                    .child("Checked icon"),
            )
            .child(dropdown_menu_checkbox_item().child("Checked plain"))
            .child(
                dropdown_menu_sub()
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("inset-sub")
                            .inset(true)
                            .child("Inset sub"),
                    )
                    .child(dropdown_menu_item().child("Email")),
            ),
    )
}

/// `inset` lines a row's label up with the rows that have an icon at
/// their start (8 + 16 + 4 at `md`), checkable ones too, rather than with
/// a check: a checkable item without an icon starts its label as a plain
/// row does.
#[test]
fn an_inset_rows_label_lines_up_with_an_icon_rows() {
    let mut app = start::<Inset>(true);
    open(&mut app);
    let start_of = |row: &str, words: &str| {
        let b = common::bounds(&app, row);
        let l = common::bounds(&app, &format!("{row} >> text:{words}"));
        (l.origin.x - b.origin.x).0
    };
    for (row, words) in [
        ("role:menuitem[Icon]", "Icon"),
        ("role:menuitem[Inset]", "Inset"),
        ("role:menuitemcheckbox[Checked icon]", "Checked icon"),
        ("id:inset-sub", "Inset sub"),
    ] {
        assert_eq!(start_of(row, words), 28.0, "{row}");
    }
    let icon_row = common::bounds(&app, "role:menuitem[Icon] >> text:Icon");
    let heading = common::bounds(&app, "text:Heading");
    assert_eq!(heading.origin.x, icon_row.origin.x, "an inset label");
    assert_eq!(
        start_of("role:menuitemcheckbox[Checked plain]", "Checked plain"),
        8.0
    );
}

/// A submenu's `contentStyle` gives its popup a width of its own: the
/// menu's popup keeps its own.
#[test]
fn a_submenu_takes_a_width_of_its_own() {
    let mut app = start::<Model>(true);
    open(&mut app);
    let menu = popup_of_item(&app, "role:menuitem[Plain]");
    let menu_width = common::size(&app, &format!("view:{menu}")).0;
    for _ in 0..2 {
        app.press("role:menuitem[More] >> nth=0").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        let sub = popup_of_item(&app, "role:menuitem[Email]");
        // The column of 240, `menu-padding` and the edge on both sides.
        assert_eq!(common::size(&app, &format!("view:{sub}")).0, 250.0);
        assert_eq!(common::size(&app, "role:menuitem[Email]").0, 240.0);
        assert_eq!(common::size(&app, &format!("view:{menu}")).0, menu_width);
        assert!(menu_width < 250.0);
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert!(!app.shows("Email"));
    }
}

/// A menu whose item has a label and an element after it.
#[component]
fn ElementInARow() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().variant(ButtonVariant::Outline).child("Open"))
            .child(
                dropdown_menu_item()
                    .child("Share")
                    .child(icon().test_id("glyph").name(IconName::ArrowRight)),
            ),
    )
}

#[test]
fn an_element_in_a_row_sits_in_its_lane_not_in_a_text() {
    let mut app = start::<ElementInARow>(true);
    open(&mut app);
    common::assert_strut_fits_words(&app, "Share");
    let nodes = app.screen().layout_nodes();
    let glyph = app.screen().id("id:glyph").unwrap();
    let node = |id: NodeId| nodes.iter().find(|n| n.id == id).unwrap();
    // In a view of its own (its lane), not in a text.
    let lane = node(node(glyph).parent);
    assert!(lane.text.is_none(), "the element is not in a text");
    // The lane is the row's, beside the label's (the label in a column of
    // its own, which holds its description), and at the row's end.
    let label = nodes
        .iter()
        .find(|n| n.text.as_ref().is_some_and(|t| t.text.text == "Share"))
        .unwrap();
    assert_eq!(lane.parent, node(label.parent).parent);
    let row = common::bounds(&app, "role:menuitem[Share]");
    let glyph = common::bounds(&app, "id:glyph");
    let label_end = label.bounds.origin.x + label.bounds.size.width;
    assert!(glyph.origin.x >= label_end);
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(glyph) - middle(row)).abs() <= 0.5,
        "centered on the row"
    );
}

/// Whether the row `selector` names has the highlight (the focus).
fn highlighted(app: &Headless, selector: &str) -> bool {
    app.screen()
        .view_style(selector)
        .unwrap()
        .is_some_and(|s| s.background_color == light(MENU_ITEM_FOCUS))
}

#[test]
fn the_keys_open_a_submenu_on_its_first_item() {
    for key in ["ArrowRight", "Enter"] {
        let mut app = start::<Account>(true);
        app.press_key("Tab").unwrap();
        app.press_key("ArrowDown").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        // Profile, Settings, (Billing is disabled), the submenu's trigger.
        app.press_key("ArrowDown").unwrap();
        app.press_key("ArrowDown").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();
        assert!(!app.shows("Email"), "{key}: the submenu is closed");
        // One item to screen readers, not the slot and an item inside it.
        assert_eq!(
            app.screen().count("role:menuitem[Invite users]").unwrap(),
            1
        );
        app.press_key(key).unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert!(app.shows("Email"), "{key}: the submenu is open");
        assert!(
            highlighted(&app, "role:menuitem[Email]"),
            "{key}: the focus is on the submenu's first item"
        );
        // The keys go on in the submenu: Return chooses it.
        app.press_key("Enter").unwrap();
        app.wait_for("text:/email/").unwrap();
    }
}

/// A menu whose submenu trigger the app holds a ref to, focused once the
/// menu is open (some frames on, after the opening's own focus), as an
/// item's ref focuses the item.
#[component]
fn HeldTrigger() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let trigger = element_ref();
    trigger.on_focus_in(move || log.update(|l| l.push("focus-in".into())));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            dropdown_menu()
                .trigger(button().variant(ButtonVariant::Outline).child("Open"))
                .on_open_change(move |e: &DropdownMenuEvent| {
                    if let DropdownMenuEvent::OpenChange(true, _) = e {
                        spawn(async move {
                            for _ in 0..10 {
                                next_frame().await;
                            }
                            trigger.focus();
                        });
                    }
                })
                .child(dropdown_menu_item().child("Profile"))
                .child(
                    dropdown_menu_sub()
                        .trigger(
                            dropdown_menu_sub_trigger()
                                .element_ref(&trigger)
                                .child("Invite users"),
                        )
                        .child(
                            dropdown_menu_item()
                                .on_select(move || log.update(|l| l.push("email".into())))
                                .child("Email"),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn a_ref_on_the_sub_trigger_focuses_the_item() {
    let mut app = start::<HeldTrigger>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(
        highlighted(&app, "role:menuitem[Invite users]"),
        "the ref's focus lands on the item"
    );
    assert!(!highlighted(&app, "role:menuitem[Profile]"));
    assert!(app.shows("log:focus-in"), "the ref hears the focus come in");
    // The item's keys: Right opens the submenu on its first item.
    app.press_key("ArrowRight").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(highlighted(&app, "role:menuitem[Email]"));
    app.press_key("Enter").unwrap();
    app.wait_for("text:/email/").unwrap();
}

/// A menu whose rows have free content: an icon or an app's element
/// before the label, a shortcut at the end, a description under the label.
#[component]
fn FreeRows() -> impl IntoElement {
    let speed = signal(Some(SharedString::from("fast")));
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().variant(ButtonVariant::Outline).child("Open"))
            .child(
                dropdown_menu_item()
                    .test_id("copy-row")
                    .child(icon().test_id("copy-icon").name(IconName::Copy))
                    .child("Copy")
                    .child(dropdown_menu_shortcut().child("⌘C")),
            )
            .child(
                dropdown_menu_item()
                    .test_id("logo-row")
                    .child(view().test_id("logo").w(px(20.0)).h(px(20.0)))
                    .child("Model"),
            )
            .child(dropdown_menu_item().test_id("plain-row").child("Plain"))
            .child(
                dropdown_menu_radio_group()
                    .value(move || speed.get())
                    .on_change(move |value: &SharedString| speed.set(Some(value.clone())))
                    .child(
                        dropdown_menu_radio_item()
                            .test_id("fast-row")
                            .value("fast")
                            .description("For everyday tasks")
                            .child("Fast")
                            .child(dropdown_menu_shortcut().child("⌘1")),
                    )
                    .child(
                        dropdown_menu_radio_item()
                            .test_id("deep-row")
                            .value("deep")
                            .description("Takes longer")
                            .accessibility_description("Thinks longer before it answers")
                            .child("Deep"),
                    ),
            )
            .child(
                dropdown_menu_item()
                    .test_id("described-row")
                    .icon(IconName::Settings)
                    .description("Open the settings")
                    .child("Settings"),
            ),
    )
}

/// An element before the label is the row's leading part: as large as it
/// is, at the row's start, 4 from the label, as the `icon` prop's; the
/// label takes the room left, and what follows it sits at the end, 8 from
/// it.
#[test]
fn an_element_before_the_label_leads_the_row() {
    let mut app = start::<FreeRows>(true);
    open(&mut app);
    let end = |b: nsh_core::geometry::Bounds<Points>| (b.origin.x + b.size.width).0;
    for (row, lead, words, side) in [
        ("id:copy-row", "id:copy-icon", "Copy", 16.0),
        ("id:logo-row", "id:logo", "Model", 20.0),
    ] {
        let b = common::bounds(&app, row);
        let lead = common::bounds(&app, lead);
        let label = common::bounds(&app, &format!("{row} >> text:{words}"));
        assert_eq!((lead.origin.x - b.origin.x).0, 8.0, "{row}: at the start");
        assert_eq!(lead.size.width.0, side, "{row}: as large as it is");
        assert_eq!(label.origin.x.0 - end(lead), 4.0, "{row}: 4 from the label");
        let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
        assert!((middle(lead) - middle(b)).abs() <= 0.5, "{row}: centered");
        assert_eq!(b.size.height.0, 28.0, "{row}: one line");
    }
    common::assert_strut_fits_words(&app, "Copy");
    let label = common::bounds(&app, "id:copy-row >> text:Copy");
    let keys = common::bounds(&app, "id:copy-row >> text:⌘C");
    let row = common::bounds(&app, "id:copy-row");
    assert_eq!(keys.origin.x.0 - end(label), 8.0, "the end lane");
    assert_eq!(end(keys), end(row) - 8.0, "at the row's end");
    // The row's name is its words, not the icon's.
    assert!(app.screen().id("role:menuitem[Copy ⌘C]").is_ok());
}

/// From TSX: an `Icon` before the label takes the leading icon's color,
/// lit with the row; an app's element before the label leads the row; a
/// badge after it sits at the end.
#[test]
fn from_tsx_an_icon_before_the_label_takes_the_leading_icons_color() {
    let (mut app, strokes) = common::start_tsx_dark("tests/tsx/dropdown_menu_rows.tsx");
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(
        common::stroke(&app, &strokes, "id:copy-icon"),
        common::dark(MENU_ITEM_ICON_FOREGROUND),
        "at rest"
    );
    app.hover("id:copy-row").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(
        common::fill(&app, "id:copy-row"),
        Some(common::dark(MENU_ITEM_FOCUS).0)
    );
    assert_eq!(
        common::stroke(&app, &strokes, "id:copy-icon"),
        common::dark(MENU_ITEM_FOCUS_FOREGROUND),
        "lit with the row"
    );
    let end = |b: nsh_core::geometry::Bounds<Points>| (b.origin.x + b.size.width).0;
    let row = common::bounds(&app, "id:model-row");
    let logo = common::bounds(&app, "id:logo");
    let label = common::bounds(&app, "id:model-row >> text:Model");
    let badge = common::bounds(&app, "id:badge");
    assert_eq!((logo.origin.x - row.origin.x).0, 8.0);
    assert_eq!(label.origin.x.0 - end(logo), 4.0);
    assert_eq!(badge.origin.x.0 - end(label), 8.0);
    assert_eq!(end(badge), end(row) - 8.0);
    // A description under the label, from TSX too.
    let fast = common::bounds(&app, "id:fast-row >> text:Fast");
    let words = common::bounds(&app, "id:fast-row >> text:For everyday tasks");
    assert_eq!(words.origin.x, fast.origin.x);
    assert_eq!(words.origin.y, fast.origin.y + fast.size.height);
}

/// A `description` goes under the label, in the same column, muted and
/// 12 points; the row grows to its two lines, keeping a one-line row's
/// space above and below (4 + 20 + 16 + 4 at `md`), and what sits at
/// its end stays centered. Screen readers read it with the label, as a
/// shortcut; the app's `accessibilityDescription` is its own.
#[test]
fn a_description_goes_under_the_label() {
    let mut app = start::<FreeRows>(true);
    open(&mut app);
    for row in ["id:fast-row", "id:described-row"] {
        assert_eq!(common::size(&app, row).1, 44.0, "{row}");
    }
    assert_eq!(common::size(&app, "id:plain-row").1, 28.0);
    let row = common::bounds(&app, "id:fast-row");
    let label = common::bounds(&app, "id:fast-row >> text:Fast");
    let words = common::bounds(&app, "id:fast-row >> text:For everyday tasks");
    assert_eq!((label.origin.y - row.origin.y).0, 4.0);
    assert_eq!(words.origin.x, label.origin.x, "under the label");
    assert_eq!(words.origin.y, label.origin.y + label.size.height);
    assert_eq!(words.size.height.0, 16.0);
    // At a plain row's start: the radio's check is at the row's end.
    assert_eq!((label.origin.x - row.origin.x).0, 8.0);
    let keys = common::bounds(&app, "id:fast-row >> text:⌘1");
    let mark = common::bounds(&app, &format!("view:{}", indicator(&app, "id:fast-row")));
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(keys) - middle(row)).abs() <= 0.5,
        "the end stays centered"
    );
    assert!((middle(mark) - middle(row)).abs() <= 0.5, "the check too");
    assert_eq!(mark.origin.x.0 - end(keys), 8.0, "after the shortcut");
    assert_eq!(end(mark), end(row) - 8.0, "at the row's end");
    // An icon row's description starts under its label, past the icon.
    let label = common::bounds(&app, "id:described-row >> text:Settings");
    let words = common::bounds(&app, "id:described-row >> text:Open the settings");
    assert_eq!(words.origin.x, label.origin.x);
    let nodes = app.screen().layout_nodes();
    let size_of = |words: &str| {
        nodes
            .iter()
            .filter_map(|n| n.text.as_ref())
            .find(|t| t.text.text == words)
            .map(|t| t.text.spans[0].style.font_size.0)
            .unwrap()
    };
    assert_eq!(size_of("For everyday tasks"), 12.0);
    assert_eq!(size_of("Fast"), 14.0);
    // Read with the label, after it, as the shortcut is.
    let screen = app.screen();
    assert!(
        screen
            .id("role:menuitemradio[Fast For everyday tasks ⌘1]")
            .is_ok()
    );
    assert_eq!(
        screen.accessibility_description("id:fast-row").unwrap(),
        None
    );
    assert_eq!(
        screen
            .accessibility_description("id:deep-row")
            .unwrap()
            .as_deref(),
        Some("Thinks longer before it answers")
    );
}

/// On a touch screen a row with a description keeps a one-line row's
/// space above its label and below its description, and its description
/// is 14 points.
#[test]
fn on_touch_screens_a_description_is_14_points() {
    let mut app = start::<FreeRows>(false);
    open(&mut app);
    let row = common::bounds(&app, "id:fast-row");
    let label = common::bounds(&app, "id:fast-row >> text:Fast");
    let words = common::bounds(&app, "id:fast-row >> text:For everyday tasks");
    let pad = (label.origin.y - row.origin.y).0;
    assert_eq!(words.origin.y, label.origin.y + label.size.height);
    assert_eq!(
        row.size.height.0,
        pad + label.size.height.0 + words.size.height.0 + pad
    );
    assert!(row.size.height.0 > 44.0);
    let size = app
        .screen()
        .layout_nodes()
        .iter()
        .filter_map(|n| n.text.as_ref())
        .find(|t| t.text.text == "For everyday tasks")
        .map(|t| t.text.spans[0].style.font_size.0)
        .unwrap();
    assert_eq!(size, 14.0);
}

/// Rows with content taller than a line: an avatar beside the label, and
/// a card the app draws, its row's padding taken off by the app's style
/// (shadcn/ui's `className="p-0"`), named for screen readers and
/// typeahead by `accessibilityLabel`.
#[component]
fn TallRows() -> impl IntoElement {
    let chosen = signal(SharedString::from("none"));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(text(move || format!("chose {}", chosen.get())))
        .child(
            dropdown_menu()
                .trigger(button().child("Open"))
                .child(
                    dropdown_menu_item()
                        .test_id("card-row")
                        .accessibility_label("Plan and usage")
                        .on_select(move || chosen.set("card".into()))
                        .p(px(0.0))
                        .child(
                            view()
                                .test_id("card")
                                .w_full()
                                .h(px(64.0))
                                .child(text("Pro plan"))
                                .child(text("40% used")),
                        ),
                )
                .child(
                    dropdown_menu_item()
                        .test_id("avatar-row")
                        .child(view().test_id("avatar").w(px(32.0)).h(px(32.0)))
                        .child("Ada"),
                )
                .child(dropdown_menu_item().test_id("plain-row").child("Plain")),
        )
}

/// A row grows with content taller than its label's line, keeping a
/// one-line row's space above and below (4 at `md`) as its padding; a
/// one-line row stays 28. A row the app takes the padding off holds its
/// content flush, as tall as it: the keys reach it, light it and choose it
/// as any row, by the name it is given.
#[test]
fn a_row_grows_with_taller_content() {
    let mut app = start::<TallRows>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::size(&app, "id:plain-row").1, 28.0);
    let row = common::bounds(&app, "id:avatar-row");
    let avatar = common::bounds(&app, "id:avatar");
    assert_eq!(row.size.height.0, 40.0, "32 + 4 above and below");
    assert_eq!((avatar.origin.y - row.origin.y).0, 4.0);

    let row = common::bounds(&app, "id:card-row");
    let card = common::bounds(&app, "id:card");
    assert_eq!(row.size.height.0, 64.0, "as tall as the card");
    assert_eq!(
        (card.origin, card.size.width),
        (row.origin, row.size.width),
        "flush"
    );
    assert_eq!(
        common::fill(&app, "id:card-row"),
        light(MENU_ITEM_FOCUS),
        "the keys open the menu on it, highlighted"
    );
    assert!(
        app.screen()
            .matches("role:menuitem[Plan and usage]")
            .unwrap()
    );
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert_eq!(common::fill(&app, "id:avatar-row"), light(MENU_ITEM_FOCUS));
    assert_eq!(common::fill(&app, "id:card-row"), None);
    app.press_key("ArrowUp").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:chose card").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Ada"), "choosing it closes the menu");
}

/// WCAG's contrast ratio of two opaque colors packed as `0xRRGGBBAA`.
fn contrast(a: u32, b: u32) -> f32 {
    let luminance = |c: u32| {
        let channel = |shift: u32| {
            let v = ((c >> shift) & 0xff) as f32 / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(24) + 0.7152 * channel(16) + 0.0722 * channel(8)
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A submenu whose trigger has a description.
#[component]
fn DescribedSub() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .trigger(button().child("Open"))
            .child(dropdown_menu_item().child("Profile"))
            .child(
                dropdown_menu_sub()
                    .trigger(
                        dropdown_menu_sub_trigger()
                            .test_id("sub-model")
                            .description("Picks for you")
                            .child("Model"),
                    )
                    .child(dropdown_menu_item().child("Fast")),
            ),
    )
}

/// A description is muted at rest and lit with its row, as the leading
/// icon is: in `menu-item-description-focus-foreground` while the row is
/// highlighted (the pointer or the keys on it, a submenu's trigger while
/// its submenu is open), which reads on the highlight's fill at 4.5 : 1
/// in both appearances, where the muted color does not.
#[test]
fn a_description_is_lit_with_its_row() {
    let words = "id:fast-row >> text:For everyday tasks";
    let ink = |app: &Headless, selector: &str| app.screen().span_style(selector).unwrap().color.0;
    for dark in [false, true] {
        let mut app = if dark {
            common::start_dark::<FreeRows>().0
        } else {
            start::<FreeRows>(true)
        };
        open(&mut app);
        let token = |token| {
            if dark {
                common::dark(token).0
            } else {
                light(token).unwrap()
            }
        };
        assert_eq!(
            ink(&app, words),
            token(MENU_ITEM_DESCRIPTION_FOREGROUND),
            "muted at rest (dark: {dark})"
        );
        app.hover("id:fast-row").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        let fill = common::fill(&app, "id:fast-row").expect("the highlight");
        assert_eq!(fill, token(MENU_ITEM_FOCUS));
        let lit = ink(&app, words);
        assert_eq!(
            lit,
            token(MENU_ITEM_DESCRIPTION_FOCUS_FOREGROUND),
            "lit with the row (dark: {dark})"
        );
        assert!(
            contrast(lit, fill) >= 4.5,
            "reads on the highlight: {} (dark: {dark})",
            contrast(lit, fill)
        );
        assert_eq!(
            ink(&app, "id:described-row >> text:Open the settings"),
            token(MENU_ITEM_DESCRIPTION_FOREGROUND),
            "another row's stays muted (dark: {dark})"
        );
    }

    let (mut app, _) = common::start_dark::<DescribedSub>();
    open(&mut app);
    let words = "id:sub-model >> text:Picks for you";
    assert_eq!(
        ink(&app, words),
        common::dark(MENU_ITEM_DESCRIPTION_FOREGROUND).0
    );
    app.hover("id:sub-model").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Fast"), "the submenu opens");
    assert_eq!(
        ink(&app, words),
        common::dark(MENU_ITEM_DESCRIPTION_FOCUS_FOREGROUND).0,
        "a lit trigger's description"
    );
}

/// A submenu's trigger follows the app while the menu is open: swapped
/// for another, it shows the new one; taken away and given back, the
/// submenu has none, then has it again, in its place among the rows (the
/// keys reach it between "Profile" and "Log out") and opening its
/// submenu. From TSX, a timer changing it under the open menu.
#[test]
fn from_tsx_a_sub_trigger_follows_the_app_while_the_menu_is_open() {
    let mut app = common::start_tsx("tests/tsx/dropdown_menu_sub_trigger.tsx", true);
    let reopen = |app: &mut Headless, button: &str| {
        app.press(button).unwrap();
        app.press("role:button[Open]").unwrap();
        app.run_for(Duration::from_millis(200)).unwrap();
    };
    reopen(&mut app, "id:swap");
    assert!(app.shows("One"));
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Profile"), "still open");
    assert!(!app.shows("One") && app.shows("Two"), "swapped");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    reopen(&mut app, "id:drop");
    assert!(app.shows("Two"));
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Profile") && !app.shows("Two"), "taken away");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    reopen(&mut app, "id:drop");
    assert!(!app.shows("Two"));
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Two"), "given back while open");
    let lit = common::light(MENU_ITEM_FOCUS);
    app.hover("role:menuitem[Profile]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, "id:sub-two"), lit, "after Profile");
    app.press_key("ArrowRight").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Email"), "it opens its submenu");
}

/// A menu whose trigger and a "Notes" view log the focus they take (and
/// "Notes" its presses); its `onCloseAutoFocus` logs "auto" and, once
/// "Move" was chosen, gives the focus to "Notes".
#[component]
fn CloseFocused() -> impl IntoElement {
    let notes = element_ref();
    let moved = signal(false);
    let log = signal(String::from("log"));
    let note = move |what: &str| log.update(|l| *l = format!("{l} {what}"));
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(text(move || log.get()))
        .child(
            dropdown_menu()
                .on_close_auto_focus(move || {
                    note("auto");
                    if moved.get_untracked() {
                        notes.focus();
                    }
                })
                .trigger(button().on_focus(move || note("trigger")).child("Open"))
                .child(
                    dropdown_menu_item()
                        .on_select(move || moved.set(true))
                        .child("Move"),
                )
                .child(dropdown_menu_item().child("Stay")),
        )
        .child(
            // In the corner, clear of the menu that opens below the
            // trigger: a press on it is outside the menu.
            view()
                .test_id("notes")
                .element_ref(&notes)
                .focusable(true)
                .on_focus(move || note("notes"))
                .on_press(move || note("pressed"))
                .absolute()
                .top(px(0.0))
                .right(px(0.0))
                .w(px(100.0))
                .h(px(40.0)),
        )
}

/// The trigger focused, Down opens the menu on its first item.
fn open_from_the_keyboard() -> Headless {
    let mut app = start::<CloseFocused>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Move"));
    app
}

/// Escape closes it: `onCloseAutoFocus` hears it, and the trigger gets
/// the focus back as the app leaves it alone.
#[test]
fn escape_gives_the_focus_back_to_the_trigger_unless_the_app_moves_it() {
    let mut app = open_from_the_keyboard();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Move"));
    assert!(app.shows("log trigger auto trigger"));
}

/// A choice closes it and the app gives the focus to another view.
#[test]
fn a_choice_gives_the_focus_where_the_app_says() {
    let mut app = open_from_the_keyboard();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Move"));
    assert!(app.shows("log trigger auto notes"));
}

/// A press outside keeps the focus where it pressed: no `onCloseAutoFocus`.
#[test]
fn a_press_outside_tells_no_close_auto_focus() {
    let mut app = start::<CloseFocused>(true);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app.press("id:notes").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Move"));
    app.wait_for("text:/pressed/").unwrap();
    assert!(!app.screen().texts().iter().any(|t| t.contains("auto")));
}

/// From TSX, `onCloseAutoFocus` gives the focus to another view as Escape
/// closes the menu.
#[test]
fn from_tsx_the_app_gives_the_focus_elsewhere_as_it_closes() {
    let mut app = common::start_tsx("tests/tsx/dropdown_menu_close_focus.tsx", true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Profile"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Profile"));
    assert!(app.shows("log auto notes"));
}

/// A controlled menu that refuses a press outside (it stays open) and
/// whose "Done" item closes it from the app, logging each
/// `onCloseAutoFocus` ("auto") and the presses outside on "Notes".
#[component]
fn Refusing() -> impl IntoElement {
    let open = signal(false);
    let log = signal(String::from("log"));
    let note = move |what: &str| log.update(|l| *l = format!("{l} {what}"));
    view()
        .pt(px(100.0))
        .pl(px(100.0))
        .items_start()
        .child(text(move || log.get()))
        .child(
            dropdown_menu()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &DropdownMenuEvent| {
                    if let DropdownMenuEvent::OpenChange(now, reason) = e
                        && *reason != OpenChangeReason::PressOutside
                    {
                        open.set(*now);
                    }
                })
                .on_close_auto_focus(move || note("auto"))
                .trigger(button().child("Open"))
                .child(
                    dropdown_menu_item()
                        .close_on_select(false)
                        .on_select(move || open.set(false))
                        .child("Done"),
                ),
        )
        .child(
            // In the corner, clear of the menu: a press on it is outside.
            view()
                .test_id("notes")
                .on_press(move || note("pressed"))
                .absolute()
                .top(px(0.0))
                .right(px(0.0))
                .w(px(100.0))
                .h(px(40.0)),
        )
}

/// The app refuses the close a press outside asks for; Down brings the
/// focus back to "Done", whose close by the app is still heard.
#[test]
fn a_refused_press_outside_leaves_the_apps_close_heard() {
    let mut app = start::<Refusing>(true);
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Done"));
    app.press("id:notes").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Done"), "the app keeps it open");
    app.press_key("ArrowDown").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Done"));
    assert!(app.shows("log pressed auto"));
}

/// A menu with a submenu whose trigger logs the focus it takes, writing
/// down the menu's open changes and `onCloseAutoFocus`, between a button
/// before it and one after it.
#[component]
fn TabOut() -> impl IntoElement {
    let log = signal(String::from("log"));
    let note = move |what: String| log.update(|l| *l = format!("{l} {what}"));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(text(move || log.get()))
        .child(
            button()
                .on_focus(move || note("before".into()))
                .child("Before"),
        )
        .child(
            dropdown_menu()
                .on_open_change(move |e: &DropdownMenuEvent| {
                    if let DropdownMenuEvent::OpenChange(open, reason) = e {
                        note(format!("open:{open}:{reason:?}"));
                    }
                })
                .on_close_auto_focus(move || note("auto".into()))
                .trigger(
                    button()
                        .on_focus(move || note("trigger".into()))
                        .child("Open"),
                )
                .child(dropdown_menu_item().child("Profile"))
                .child(
                    dropdown_menu_sub()
                        .trigger(dropdown_menu_sub_trigger().child("Share"))
                        .child(dropdown_menu_item().child("Email"))
                        .child(dropdown_menu_item().child("Link")),
                ),
        )
        .child(
            button()
                .on_focus(move || note("after".into()))
                .child("After"),
        )
}

/// Tab and Shift+Tab in an open menu, from inside its submenu, close
/// every level (`"focus"`) with `onCloseAutoFocus` and, in the same press,
/// move the focus on to the stop after the trigger (before it, on
/// Shift+Tab), as WAI-ARIA's menu button does (nsh#4015).
#[test]
fn tab_from_a_submenu_closes_every_level_and_the_focus_moves_past_the_trigger() {
    for (key, to, back) in [
        ("Tab", "after", "Shift+Tab"),
        ("Shift+Tab", "before", "Tab"),
    ] {
        let mut app = start::<TabOut>(true);
        app.press_key("Tab").unwrap();
        app.press_key("Tab").unwrap();
        app.press_key("ArrowDown").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        app.press_key("ArrowDown").unwrap();
        app.press_key("ArrowRight").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert!(app.shows("Email"), "{key}: the submenu is open");
        assert!(highlighted(&app, "role:menuitem[Email]"), "{key}");
        app.press_key(key).unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        assert!(!app.shows("Email"), "{key}: the submenu closed");
        assert!(!app.shows("Profile"), "{key}: the menu closed");
        let log = format!("log before trigger open:true:TriggerPress open:false:Focus auto {to}");
        assert!(app.shows(&log), "{key}: {:?}", app.screen().texts());
        // The other key from there goes back to the trigger.
        app.press_key(back).unwrap();
        app.wait_for("text:/ trigger$/").unwrap();
    }
}

/// A menu whose rows lead with an icon, an element and an `inset` blank,
/// in a scope that turns the leading parts and the group line off
/// (`menu-item-icon-visible: 0`, `menu-group-separator-visible: 0`) while `web` holds; its
/// last row flips `web` and keeps the menu open.
#[component]
fn HostMenu() -> impl IntoElement {
    let web = signal(true);
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope()
            .tokens(move || {
                let flag = if web.get() { "0" } else { "1" };
                ScopeTokens::new()
                    .set("menu-item-icon-visible", flag)
                    .set("menu-group-separator-visible", flag)
            })
            .child(
                dropdown_menu()
                    .trigger(button().child("Open"))
                    .child(dropdown_menu_label().inset(true).child("Heading"))
                    .child(
                        dropdown_menu_item()
                            .test_id("icon-row")
                            .icon(IconName::Settings)
                            .child("Settings")
                            .child(dropdown_menu_shortcut().child("⌘,")),
                    )
                    .child(
                        dropdown_menu_item()
                            .test_id("element-row")
                            .child(icon().test_id("lead").name(IconName::Copy))
                            .child("Copy"),
                    )
                    .child(
                        dropdown_menu_item()
                            .test_id("inset-row")
                            .inset(true)
                            .child("Inset"),
                    )
                    .child(dropdown_menu_separator())
                    .child(
                        dropdown_menu_checkbox_item()
                            .test_id("check-row")
                            .icon(IconName::Activity)
                            .checked(true)
                            .child("Checked"),
                    )
                    .child(
                        dropdown_menu_item()
                            .close_on_select(false)
                            .on_select(move || web.update(|w| *w = !*w))
                            .child("Flip"),
                    ),
            ),
    )
}

/// `menu-item-icon-visible` 0 draws no leading part (an `icon`, an element before
/// the label, an `inset` blank): every label starts at the row's start,
/// a heading's too; what sits at the end (a shortcut, a check) stays.
/// `menu-group-separator-visible` 0 draws no line and leaves no space. Both follow
/// the tokens changed while the menu is open.
#[test]
fn leading_parts_and_the_group_line_follow_the_hosts_tokens() {
    let mut app = start::<HostMenu>(true);
    open(&mut app);
    let start_of = |app: &Headless, row: &str, words: &str| {
        let b = common::bounds(app, row);
        let l = common::bounds(app, &format!("{row} >> text:{words}"));
        (l.origin.x - b.origin.x).0
    };
    let gap = |app: &Headless| {
        let above = common::bounds(app, "id:inset-row");
        let below = common::bounds(app, "id:check-row");
        (below.origin.y - (above.origin.y + above.size.height)).0
    };
    let rows = [
        ("id:icon-row", "Settings"),
        ("id:element-row", "Copy"),
        ("id:inset-row", "Inset"),
        ("id:check-row", "Checked"),
    ];
    for (row, words) in rows {
        assert_eq!(start_of(&app, row, words), 8.0, "{row}: at the start");
    }
    let heading = common::bounds(&app, "text:Heading");
    let label = common::bounds(&app, "id:icon-row >> text:Settings");
    assert_eq!(heading.origin.x, label.origin.x, "the heading too");
    assert!(app.shows("⌘,"), "the shortcut stays");
    let check = indicator(&app, "id:check-row");
    let check = common::bounds(&app, &format!("view:{check}"));
    assert_eq!(
        end(check),
        end(common::bounds(&app, "id:check-row")) - 8.0,
        "the check stays at the end"
    );
    assert_eq!(gap(&app), 0.0, "no line, no space");

    app.press("role:menuitem[Flip]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    for (row, words) in rows {
        assert_eq!(
            start_of(&app, row, words),
            28.0,
            "{row}: after its leading part"
        );
    }
    assert_eq!(gap(&app), 9.0, "the line and `menu-padding` around it");
}

/// A row with a shortcut, in a scope that turns shortcuts off
/// (`menu-shortcut-visible: 0`) while `off` holds; its last row flips `off` and
/// keeps the menu open.
#[component]
fn Shortcuts() -> impl IntoElement {
    let off = signal(true);
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope()
            .tokens(move || {
                let flag = if off.get() { "0" } else { "1" };
                ScopeTokens::new().set("menu-shortcut-visible", flag)
            })
            .child(
                dropdown_menu()
                    .trigger(button().child("Open"))
                    .child(
                        dropdown_menu_item()
                            .test_id("save-row")
                            .child("Save")
                            .child(dropdown_menu_shortcut().child("⌘S")),
                    )
                    .child(
                        dropdown_menu_item()
                            .close_on_select(false)
                            .on_select(move || off.update(|o| *o = !*o))
                            .child("Flip"),
                    ),
            ),
    )
}

/// `menu-shortcut-visible` 0 lays out no shortcut: the label takes the row; set
/// back to 1 the shortcut comes back at the row's end.
#[test]
fn a_rows_shortcut_follows_menu_shortcut() {
    let mut app = start::<Shortcuts>(true);
    open(&mut app);
    let label_end = |app: &Headless| end(common::bounds(app, "id:save-row >> text:Save"));
    let row_end = end(common::bounds(&app, "id:save-row"));
    assert!(!app.shows("⌘S"), "no shortcut");
    {
        let row = app.screen().id("id:save-row").unwrap();
        for n in app.screen().layout_nodes() {
            if n.parent == row {
                eprintln!(
                    "child {:?} {:?} text={:?}",
                    n.id,
                    n.bounds,
                    n.text.as_ref().map(|t| t.text.text.clone())
                );
            }
        }
    }
    assert_eq!(label_end(&app), row_end - 8.0, "the label takes the row");
    app.press("role:menuitem[Flip]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("⌘S"));
    let keys = common::bounds(&app, "id:save-row >> text:⌘S");
    assert_eq!(end(keys), row_end - 8.0, "at the row's end");
}

/// A menu, open, in a scope putting the icons at the rows' end and the
/// checks at their start (iOS's icons, the desktops' checks).
#[component]
fn Sides() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("menu-item-icon-side", 1)
                    .set("menu-item-check-side", 1),
            )
            .child(
                dropdown_menu()
                    .default_open(true)
                    .trigger(button().child("Open"))
                    .child(
                        dropdown_menu_item()
                            .test_id("icon-row")
                            .icon(IconName::Settings)
                            .child("Settings")
                            .child(dropdown_menu_shortcut().child("⌘,")),
                    )
                    .child(
                        dropdown_menu_checkbox_item()
                            .test_id("check-row")
                            .icon(IconName::Activity)
                            .checked(true)
                            .child("Checked"),
                    ),
            ),
    )
}

/// `menu-item-icon-side` 1: the label starts the row and the icon ends it,
/// after the shortcut. `menu-item-check-side` 1: the check starts the row,
/// before the label.
#[test]
fn icons_and_checks_take_the_side_their_tokens_say() {
    let mut app = start::<Sides>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let row = common::bounds(&app, "id:icon-row");
    let label = common::bounds(&app, "id:icon-row >> text:Settings");
    let keys = common::bounds(&app, "id:icon-row >> text:⌘,");
    let boxes = parts(&app, "id:icon-row");
    let icon = *boxes.last().unwrap();
    assert_eq!(label.origin.x.0 - row.origin.x.0, 8.0, "the label first");
    assert_eq!(end(icon), end(row) - 8.0, "the icon at the end");
    assert!(icon.origin.x.0 > end(keys), "after the shortcut");
    let check_row = common::bounds(&app, "id:check-row");
    let boxes = parts(&app, "id:check-row");
    let mark = boxes[0];
    assert_eq!((mark.size.width.0, mark.size.height.0), (16.0, 16.0));
    assert_eq!(
        mark.origin.x.0 - check_row.origin.x.0,
        8.0,
        "the check first"
    );
    let checked = common::bounds(&app, "id:check-row >> text:Checked");
    assert_eq!(checked.origin.x.0, end(mark) + 4.0, "then the label");
    assert_eq!(
        end(*boxes.last().unwrap()),
        end(check_row) - 8.0,
        "the icon last"
    );
}

/// A menu, open, with the icons at the rows' end and the checks at their
/// start: a checkbox row, an `inset` row and an `inset` label.
#[component]
fn InsetSides() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("menu-item-icon-side", 1)
                    .set("menu-item-check-side", 1),
            )
            .child(
                dropdown_menu()
                    .default_open(true)
                    .trigger(button().child("Open"))
                    .child(dropdown_menu_label().inset(true).child("Heading"))
                    .child(dropdown_menu_checkbox_item().checked(true).child("Checked"))
                    .child(dropdown_menu_item().inset(true).child("Inset")),
            ),
    )
}

/// With the checks at the start, an `inset` row and label keep the check's
/// room, so their labels line up with a checkbox row's, wherever the icons
/// are.
#[test]
fn inset_rows_line_up_with_checks_at_the_start() {
    let mut app = start::<InsetSides>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let checked = common::bounds(&app, "text:Checked");
    let inset = common::bounds(&app, "text:Inset");
    let heading = common::bounds(&app, "text:Heading");
    assert_eq!(inset.origin.x, checked.origin.x, "{inset:?} {checked:?}");
    assert_eq!(
        heading.origin.x, checked.origin.x,
        "{heading:?} {checked:?}"
    );
}

/// A menu, open, with the icons at the rows' end and the checks there too:
/// an `inset` label and row, a sub trigger with an icon, a plain row.
#[component]
fn IconsAtTheEnd() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope()
            .tokens(ScopeTokens::new().set("menu-item-icon-side", 1))
            .child(
                dropdown_menu()
                    .default_open(true)
                    .trigger(button().child("Open"))
                    .child(dropdown_menu_label().inset(true).child("Heading"))
                    .child(dropdown_menu_item().inset(true).child("Inset"))
                    .child(
                        dropdown_menu_sub()
                            .trigger(
                                dropdown_menu_sub_trigger()
                                    .test_id("sub")
                                    .icon(IconName::User)
                                    .child("Invite"),
                            )
                            .child(dropdown_menu_item().child("Email")),
                    )
                    .child(dropdown_menu_item().child("Plain")),
            ),
    )
}

/// With the icons at the end and nothing else leading the rows, an `inset`
/// row or label keeps no blank, and a sub trigger's icon goes to its end,
/// before the chevron: every label starts where a plain row's does.
#[test]
fn with_the_icons_at_the_end_inset_rows_and_sub_triggers_start_with_the_label() {
    let mut app = start::<IconsAtTheEnd>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    let plain = common::bounds(&app, "text:Plain").origin.x;
    for label in ["Heading", "Inset", "Invite"] {
        let x = common::bounds(&app, &format!("text:{label}")).origin.x;
        assert_eq!(x, plain, "{label}");
    }
    let row = common::bounds(&app, "id:sub");
    let label = common::bounds(&app, "id:sub >> text:Invite");
    let boxes = parts(&app, "id:sub");
    assert_eq!(
        boxes.len(),
        3,
        "the label, the icon, the chevron: {boxes:?}"
    );
    assert!(boxes[1].origin.x.0 > end(label), "the icon after the label");
    assert_eq!(end(boxes[2]), end(row) - 8.0, "the chevron last");
}

/// `menu-presentation` 2 shows a desktop's menu as a sheet; 1 a touch
/// screen's as a popup.
#[component]
fn AsSheet() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("menu-presentation", 2))
        .child(sizes_menu())
}

#[component]
fn AsPopup() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("menu-presentation", 1))
        .child(sizes_menu())
}

fn sizes_menu() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dropdown_menu()
            .default_open(true)
            .trigger(button().child("Small"))
            .child(dropdown_menu_item().child("Tiny")),
    )
}

#[test]
fn menu_presentation_overrides_the_devices_way() {
    let mut desktop = start::<AsSheet>(true);
    desktop.run_for(Duration::from_millis(600)).unwrap();
    let popup = popup_of_item(&desktop, "role:menuitem[Tiny]");
    assert_eq!(
        common::size(&desktop, &format!("view:{popup}")).0,
        800.0,
        "a sheet"
    );
    let mut touch = start::<AsPopup>(false);
    touch.run_for(Duration::from_millis(600)).unwrap();
    let popup = popup_of_item(&touch, "role:menuitem[Tiny]");
    assert!(
        common::size(&touch, &format!("view:{popup}")).0 < 800.0,
        "a popup"
    );
}

/// An open menu with a label and a row, under `tokens`.
fn weighed(tokens: ScopeTokens) -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope().tokens(tokens).child(
            dropdown_menu()
                .default_open(true)
                .trigger(button().child("Open"))
                .child(dropdown_menu_label().child("Heading"))
                .child(dropdown_menu_item().child("Profile")),
        ),
    )
}

#[component]
fn WeighedAsTheyAre() -> impl IntoElement {
    weighed(ScopeTokens::new())
}

#[component]
fn WeighedHeavier() -> impl IntoElement {
    weighed(ScopeTokens::new().set("menu-item-font-weight", 600))
}

/// The weight of the text `words`.
fn weight_of(app: &Headless, words: &str) -> u16 {
    app.screen()
        .span_style(&format!("text:{words}"))
        .unwrap()
        .font_weight
}

/// Rows take `menu-item-font-weight` (400 by default); a label keeps its
/// `font-weight-medium` over it.
#[test]
fn rows_take_menu_item_font_weight_and_a_label_keeps_its_own() {
    let mut app = start::<WeighedAsTheyAre>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(weight_of(&app, "Profile"), 400);
    assert_eq!(weight_of(&app, "Heading"), 500);
    let mut app = start::<WeighedHeavier>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(weight_of(&app, "Profile"), 600);
    assert_eq!(weight_of(&app, "Heading"), 500);
}

/// A menu of three rows (the second checked) under `tokens`.
fn lined(tokens: ScopeTokens) -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        theme_scope().tokens(tokens).child(
            dropdown_menu()
                .trigger(button().child("Open"))
                .child(
                    dropdown_menu_item()
                        .icon(Some(IconName::User))
                        .child("Profile"),
                )
                .child(
                    dropdown_menu_checkbox_item()
                        .checked(true)
                        .child("Status bar"),
                )
                .child(dropdown_menu_item().child("Sign out")),
        ),
    )
}

#[component]
fn LinedAsTheyAre() -> impl IntoElement {
    lined(ScopeTokens::new())
}

/// A phone app's rows: a 20 check, a red line between rows, a dimmed press.
#[component]
fn LinedOfAPhone() -> impl IntoElement {
    lined(
        ScopeTokens::new()
            .set("menu-item-check-size-md", 20)
            .set("menu-item-separator", "#ff0000")
            .set("menu-item-active-opacity", 0.7),
    )
}

/// The ids of `selector` and the nodes inside it.
fn inside(app: &Headless, selector: &str) -> Vec<NodeId> {
    let nodes = app.screen().layout_nodes();
    let mut inside = vec![app.screen().id(selector).unwrap()];
    let mut i = 0;
    while i < inside.len() {
        let at = inside[i];
        inside.extend(nodes.iter().filter(|n| n.parent == at).map(|n| n.id));
        i += 1;
    }
    inside
}

/// The bounds of the views inside row `selector` filled with `color`.
fn lines_in(app: &Headless, selector: &str, color: u32) -> Vec<Bounds<Points>> {
    let nodes = app.screen().layout_nodes();
    inside(app, selector)
        .into_iter()
        .filter(|id| {
            app.screen()
                .view_style(&format!("view:{id}"))
                .unwrap()
                .is_some_and(|s| s.background_color == Some(color))
        })
        .map(|id| nodes.iter().find(|n| n.id == id).unwrap().bounds)
        .collect()
}

/// The side of the check drawn in row `selector`: its one laid-out node
/// that is neither a view nor a text.
fn check_side(app: &Headless, selector: &str) -> (f32, f32) {
    let nodes = app.screen().layout_nodes();
    let ids = inside(app, selector);
    nodes
        .iter()
        .filter(|n| {
            ids.contains(&n.id)
                && !matches!(n.kind, nsh_core::ViewKind::View | nsh_core::ViewKind::Text)
        })
        .find(|n| n.bounds.size.width > px(0.0))
        .map_or((0.0, 0.0), |n| {
            (n.bounds.size.width.0, n.bounds.size.height.0)
        })
}

/// `C` with its menu opened, the views' latest styles watched from before.
fn opened<C: Component<Props = ()>>() -> (Headless, Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>>)
{
    let mut app = start::<C>(true);
    let styles = Arc::new(Mutex::new(HashMap::new()));
    let seen = styles.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                seen.lock().unwrap().insert(*id, (**style).clone());
            }
        }
    });
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    (app, styles)
}

/// Whether row `selector` clips what overflows it.
fn clips(
    app: &Headless,
    styles: &Arc<Mutex<HashMap<NodeId, nsh_core::ViewStyle>>>,
    selector: &str,
) -> bool {
    let id = app.screen().id(selector).unwrap();
    styles
        .lock()
        .unwrap()
        .get(&id)
        .is_some_and(|s| s.overflow_hidden)
}

/// The row tokens' defaults keep the rows as they were: a 16 check, no line,
/// no row clipping.
#[test]
fn the_row_tokens_keep_the_menus_rows_as_they_were() {
    let (app, styles) = opened::<LinedAsTheyAre>();
    let red = 0xff0000ff;
    assert_eq!(
        check_side(&app, "role:menuitemcheckbox[Status bar]"),
        (16.0, 16.0)
    );
    for row in [
        "role:menuitem[Profile]",
        "role:menuitemcheckbox[Status bar]",
        "role:menuitem[Sign out]",
    ] {
        assert!(lines_in(&app, row, red).is_empty(), "{row}");
        assert!(!clips(&app, &styles, row), "{row}");
    }
}

/// A theme's row tokens: the check's side, and a line under each row from
/// its label's start to its end, just below its edge, the last row
/// clipping its own.
#[test]
fn the_row_tokens_set_the_menus_check_and_lines() {
    let (app, styles) = opened::<LinedOfAPhone>();
    let red = 0xff0000ff;
    assert_eq!(
        check_side(&app, "role:menuitemcheckbox[Status bar]"),
        (20.0, 20.0)
    );
    let row = common::bounds(&app, "role:menuitem[Profile]");
    let label = common::bounds(&app, "role:menuitem[Profile] >> text:Profile");
    let lines = lines_in(&app, "role:menuitem[Profile]", red);
    assert_eq!(lines.len(), 1);
    let line = lines[0];
    assert_eq!(line.origin.x, label.origin.x, "{line:?} {label:?}");
    assert_eq!(
        line.origin.x + line.size.width,
        row.origin.x + row.size.width
    );
    assert_eq!(line.origin.y, row.origin.y + row.size.height);
    assert_eq!(line.size.height.0, 1.0);
    assert!(!clips(&app, &styles, "role:menuitem[Profile]"));
    assert!(!clips(&app, &styles, "role:menuitemcheckbox[Status bar]"));
    assert!(
        clips(&app, &styles, "role:menuitem[Sign out]"),
        "the last row"
    );
}

#[component]
fn LitCheck() -> impl IntoElement {
    lined(
        ScopeTokens::new()
            .set("menu-item-check-foreground", "#ff0000")
            .set("menu-item-check-focus-foreground", "#00ff00"),
    )
}

/// A checkable row's check strokes in `menu-item-check-foreground` at rest
/// and in `menu-item-check-focus-foreground` while its row has the focus.
#[test]
fn a_checkable_rows_check_takes_the_check_colors() {
    let (mut app, strokes) = common::start_dark::<LitCheck>();
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let row = "role:menuitemcheckbox[Status bar]";
    let check = |app: &Headless| {
        let nodes = app.screen().layout_nodes();
        let ids = inside(app, row);
        let id = nodes
            .iter()
            .find(|n| {
                ids.contains(&n.id)
                    && !matches!(n.kind, nsh_core::ViewKind::View | nsh_core::ViewKind::Text)
                    && n.bounds.size.width > px(0.0)
            })
            .unwrap()
            .id;
        common::stroke(app, &strokes, &format!("view:{id}")).0
    };
    assert_eq!(Some(check(&app)), common::css("#ff0000"));
    // The keys move the focus down the rows: past "Profile" to the
    // checkable row.
    let lit = (0..3).any(|_| {
        app.press_key("ArrowDown").unwrap();
        app.run_for(Duration::from_millis(100)).unwrap();
        Some(check(&app)) == common::css("#00ff00")
    });
    assert!(lit, "the focused row's check takes the focus color");
}
