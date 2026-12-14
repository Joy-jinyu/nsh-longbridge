//! `Breadcrumb` in a headless engine: the navigation landmark and its
//! name, the links and the current page for screen readers, a link's
//! press (and Return) reporting `onOpen` then `onPress`, the page taking no
//! press and no focus, separators and the ellipsis hidden, the colors (the
//! trail muted, the page `foreground`, a link's hover, a scope's token, the
//! app's class over the library's, a forced dark appearance), the gap with
//! a pointer and on a touch screen, a link's hit slop on a touch screen,
//! the ellipsis's square, the separator's children, and an ellipsis in a
//! `Button` opening a `DropdownMenu`.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, css, light, size, start};
use nsh_core::{AccessibilityCurrent, NodeId, platform::ColorScheme, prelude::*};
use nsh_longbridge::{
    ButtonVariant, PressEvent, ScopeTokens, Size, ThemeAppearance, breadcrumb, breadcrumb_ellipsis,
    breadcrumb_item, breadcrumb_link, breadcrumb_list, breadcrumb_page, breadcrumb_separator,
    button,
    components::breadcrumb::{
        BREADCRUMB_FOREGROUND, BREADCRUMB_LINK_HOVER_FOREGROUND, BREADCRUMB_PAGE_FOREGROUND,
    },
    dropdown_menu, dropdown_menu_item, theme_scope,
};
use nsh_testing::Headless;

/// Home › … › Components › Settings, the app logging what its links
/// report; a second trail named by the app, with a `/` separator and the
/// app's class on a link; a third in a scope that sets the trail's color,
/// forced to dark.
#[component]
fn Trail() -> impl IntoElement {
    let log = signal(String::new());
    let note = move |what: String| log.update(|l| l.push_str(&format!("{what};")));
    view()
        .child(
            breadcrumb().child(
                breadcrumb_list()
                    .test_id("list")
                    .child(
                        breadcrumb_item().test_id("first").child(
                            breadcrumb_link()
                                .href("/")
                                .on_open(move |href: &SharedString| note(format!("open {href}")))
                                .on_press(move |e: &PressEvent| {
                                    note(format!("press {} {:?}", e.click_count, e.pointer_type))
                                })
                                .child("Home"),
                        ),
                    )
                    .child(breadcrumb_separator().test_id("separator"))
                    .child(
                        breadcrumb_item()
                            .test_id("collapsed")
                            .child(breadcrumb_ellipsis().test_id("ellipsis")),
                    )
                    .child(breadcrumb_separator())
                    .child(
                        breadcrumb_item().child(
                            breadcrumb_link()
                                .on_press(move |e: &PressEvent| {
                                    note(format!("bare {} {:?}", e.click_count, e.pointer_type))
                                })
                                .child("Components"),
                        ),
                    )
                    .child(breadcrumb_separator())
                    .child(breadcrumb_item().child(breadcrumb_page().child("Settings"))),
            ),
        )
        .child(text(move || format!("log:{}", log.get())))
        .child(
            breadcrumb().accessibility_label("Folders").child(
                breadcrumb_list()
                    .child(
                        breadcrumb_item().child(
                            breadcrumb_link()
                                .href("/files")
                                .on_press(move |_: &_| note("press files".into()))
                                .hit_slop(EdgeInsets::all(px(4.0)))
                                .app_class(Some("text-[#16a34a]".into()))
                                .child("Files"),
                        ),
                    )
                    .child(breadcrumb_separator().test_id("slash").child("/"))
                    .child(breadcrumb_item().child(breadcrumb_page().child("Reports"))),
            ),
        )
        .child(
            theme_scope()
                .appearance(ThemeAppearance::Dark)
                .tokens(ScopeTokens::new().set("breadcrumb-foreground", "#2563eb"))
                .child(
                    breadcrumb().accessibility_label("Scoped").child(
                        breadcrumb_list()
                            .child(breadcrumb_item().child(breadcrumb_link().child("Up")))
                            .child(breadcrumb_separator())
                            .child(breadcrumb_item().child(breadcrumb_page().child("Here"))),
                    ),
                ),
        )
}

/// The text color of the span `selector`.
fn color(app: &Headless, selector: &str) -> Option<u32> {
    Some(app.screen().span_style(selector).unwrap().color.0)
}

#[test]
fn screen_readers_get_the_landmark_the_links_and_the_page() {
    let app = start::<Trail>(true);
    let screen = app.screen();
    assert!(screen.matches("role:navigation[Breadcrumb]").unwrap());
    assert!(screen.matches("role:navigation[Folders]").unwrap());
    for link in ["Home", "Components"] {
        let selector = format!("role:navigation[Breadcrumb] >> role:link[{link}]");
        let state = screen.accessibility_state(&selector).unwrap();
        assert_eq!(state.current, None, "{link}");
        assert!(!state.disabled, "{link}");
    }
    let page = screen
        .accessibility_state("role:navigation[Breadcrumb] >> role:link[Settings]")
        .unwrap();
    assert_eq!(page.current, Some(AccessibilityCurrent::Page));
    assert!(page.disabled, "not a press target");
}

/// A screen reader in the landmark meets the links and the page only: no
/// separator (a chevron, or a `/`), no ellipsis.
#[test]
fn separators_and_the_ellipsis_are_hidden() {
    let app = start::<Trail>(true);
    for (landmark, shown) in [
        ("Breadcrumb", &["Home", "Components", "Settings"][..]),
        ("Folders", &["Files", "Reports"][..]),
    ] {
        let node = app
            .screen()
            .accessibility(Some(&format!("role:navigation[{landmark}]")))
            .unwrap()
            .unwrap();
        // The names in its tree, depth first (three levels: deeper than
        // the trail goes).
        let mut seen = Vec::new();
        for child in &node.children {
            seen.push(child.name.clone());
            for grandchild in &child.children {
                seen.push(grandchild.name.clone());
                for leaf in &grandchild.children {
                    seen.push(leaf.name.clone());
                }
            }
        }
        assert_eq!(seen, shown, "{landmark}: {node:#?}");
    }
}

#[test]
fn a_press_opens_the_href_then_reports_the_press() {
    let mut app = start::<Trail>(true);
    app.press("role:link[Home]").unwrap();
    app.wait_for("text:log:open /;press 1 Some(Mouse);")
        .unwrap();
    // Without `href` there is nothing to open: the press alone.
    app.press("role:link[Components]").unwrap();
    app.wait_for("text:log:open /;press 1 Some(Mouse);bare 1 Some(Mouse);")
        .unwrap();
}

#[test]
fn return_on_a_focused_link_opens_it_from_the_keyboard() {
    let mut app = start::<Trail>(true);
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:log:open /;press 0 None;").unwrap();
}

/// A click, then Tab and Return on the same link (a click does not focus
/// a link, so Tab reaches it first): the second press reports the
/// keyboard's data (no clicks, no pointer), not the click's.
#[test]
fn a_keyboard_press_after_a_click_reports_its_own_data() {
    let mut app = start::<Trail>(true);
    app.press_at("role:link[Home]", point(px(4.0), px(6.0)))
        .unwrap();
    app.wait_for("text:log:open /;press 1 Some(Mouse);")
        .unwrap();
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:log:open /;press 1 Some(Mouse);open /;press 0 None;")
        .unwrap();
}

#[test]
fn the_page_takes_no_press_and_no_focus() {
    let mut app = start::<Trail>(true);
    let _ = app.press("role:link[Settings]");
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("log:"), "nothing reported");
    assert!(!app.shows("press"), "nothing reported");
    // Tab goes Home, Components, then on to the next trail's link: Return
    // there opens Files.
    for _ in 0..3 {
        app.press_key("Tab").unwrap();
        app.run_for(Duration::from_millis(50)).unwrap();
    }
    app.press_key("Enter").unwrap();
    app.wait_for("text:log:press files;").unwrap();
}

#[test]
fn the_trail_is_muted_and_the_page_foreground() {
    let mut app = start::<Trail>(true);
    let home = "role:link[Home] >> text:Home";
    assert_eq!(color(&app, home), light(BREADCRUMB_FOREGROUND));
    assert_eq!(
        color(&app, "role:link[Settings] >> text:Settings"),
        light(BREADCRUMB_PAGE_FOREGROUND)
    );
    app.hover("role:link[Home]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(color(&app, home), light(BREADCRUMB_LINK_HOVER_FOREGROUND));
}

/// A scope's `breadcrumb-foreground` reaches its trail, in the dark it
/// forces; the page's color is the dark `foreground`.
#[test]
fn a_scope_reaches_the_trail_in_a_forced_appearance() {
    let app = start::<Trail>(true);
    assert_eq!(color(&app, "role:link[Up] >> text:Up"), css("#2563eb"));
    assert_eq!(
        color(&app, "role:link[Here] >> text:Here"),
        Some(common::dark(BREADCRUMB_PAGE_FOREGROUND).0)
    );
}

/// The app's class goes over a link's color in both appearances.
#[test]
fn the_apps_class_goes_over_a_links_color() {
    let mut app = start::<Trail>(true);
    let files = "role:link[Files] >> text:Files";
    assert_eq!(color(&app, files), css("#16a34a"));
    app.set_environment("dark", |e| e.color_scheme = ColorScheme::Dark)
        .unwrap();
    assert_eq!(color(&app, files), css("#16a34a"));
    assert_eq!(
        color(&app, "role:link[Home] >> text:Home"),
        Some(common::dark(BREADCRUMB_FOREGROUND).0)
    );
}

#[test]
fn a_separator_is_a_chevron_or_its_children() {
    let app = start::<Trail>(true);
    // `icon-size-sm`: 14.
    assert_eq!(size(&app, "id:separator"), (14.0, 14.0));
    assert!(app.screen().matches("id:slash >> text:/").unwrap());
}

/// The ellipsis is a square as tall as a line of the trail (20), and the
/// row is a line tall.
#[test]
fn the_ellipsis_is_a_line_tall() {
    let app = start::<Trail>(true);
    assert_eq!(size(&app, "id:ellipsis"), (20.0, 20.0));
    assert_eq!(size(&app, "id:list").1, 20.0);
}

/// The space from the end of an item to the start of the next thing in
/// the row.
fn gap(app: &Headless) -> f32 {
    let first = bounds(app, "id:first");
    let separator = bounds(app, "id:separator");
    separator.origin.x.0 - (first.origin.x.0 + first.size.width.0)
}

#[test]
fn the_gap_is_narrower_on_a_touch_screen() {
    assert_eq!(gap(&start::<Trail>(true)), 10.0);
    assert_eq!(gap(&start::<Trail>(false)), 6.0);
}

/// On a touch screen a link takes presses up to 44 points around its line
/// (20): 12 on each side; none with a pointer. The app's `hitSlop` is used
/// as it is, on both.
#[test]
fn a_link_takes_presses_around_it_on_a_touch_screen() {
    for (desktop, slop) in [(true, 0.0), (false, 12.0)] {
        let mut config = nsh_engine::EngineConfig {
            viewport: nsh_core::Size::new(px(800.0), px(600.0)),
            clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
            ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Trail>())
        };
        config.environment.os = if desktop {
            nsh_core::platform::Os::MacOs
        } else {
            nsh_core::platform::Os::Ios
        };
        let mut app = Headless::start(config).unwrap();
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
        let got = |link: &str| {
            let id = app.screen().id(&format!("role:link[{link}]")).unwrap();
            slops.lock().unwrap().get(&id).copied().unwrap_or_default()
        };
        assert_eq!(got("Home"), EdgeInsets::all(px(slop)), "desktop: {desktop}");
        assert_eq!(got("Files"), EdgeInsets::all(px(4.0)), "desktop: {desktop}");
        assert_eq!(
            size(&app, "role:link[Home]").1,
            20.0,
            "the look keeps its size"
        );
    }
}

/// An ellipsis in a ghost `Button`, a `DropdownMenu`'s trigger, the
/// button naming it.
#[component]
fn Collapsed() -> impl IntoElement {
    breadcrumb().child(
        breadcrumb_list()
            .child(breadcrumb_item().child(breadcrumb_link().href("/").child("Home")))
            .child(breadcrumb_separator())
            .child(
                breadcrumb_item().child(
                    dropdown_menu()
                        .trigger(
                            button()
                                .variant(ButtonVariant::Ghost)
                                .size(Size::Xs)
                                .icon_only(true)
                                .accessibility_label("Show more levels")
                                .child(breadcrumb_ellipsis()),
                        )
                        .child(dropdown_menu_item().child("Documentation"))
                        .child(dropdown_menu_item().child("Themes")),
                ),
            )
            .child(breadcrumb_separator())
            .child(breadcrumb_item().child(breadcrumb_page().child("Breadcrumb"))),
    )
}

#[test]
fn an_ellipsis_in_a_button_opens_a_menu_of_the_levels_left_out() {
    let mut app = start::<Collapsed>(true);
    let trigger = "role:navigation[Breadcrumb] >> role:button[Show more levels]";
    assert!(app.screen().matches(trigger).unwrap());
    app.press(trigger).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(
        app.screen()
            .matches("role:menuitem[Documentation]")
            .unwrap()
    );
    assert!(
        app.screen()
            .accessibility_state(trigger)
            .unwrap()
            .expanded
            .unwrap_or(false)
    );
}

/// What the separator `id:separator` draws (its icon's drawing), with a
/// layout left to right or right to left.
fn separator_drawing(rtl: bool) -> String {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Trail>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    config.environment.rtl = rtl;
    let mut app = Headless::start(config).unwrap();
    let drawings = Arc::new(Mutex::new(HashMap::<NodeId, String>::new()));
    let seen = drawings.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::Canvas { id, drawing } = item {
                seen.lock()
                    .unwrap()
                    .insert(*id, format!("{:?}", drawing.ops));
            }
        }
    });
    app.first_render().unwrap();
    let separator = app.screen().id("id:separator").unwrap();
    let nodes = app.screen().layout_nodes();
    let icon = nodes.iter().find(|n| n.parent == separator).unwrap().id;
    drawings
        .lock()
        .unwrap()
        .get(&icon)
        .cloned()
        .expect("a drawing")
}

/// The chevron points along the trail: mirrored right to left.
#[test]
fn the_chevron_points_along_the_trail() {
    let ltr = separator_drawing(false);
    let rtl = separator_drawing(true);
    assert!(ltr.len() > 2 && rtl.len() > 2, "both draw: {ltr} {rtl}");
    assert_ne!(ltr, rtl);
}

/// A trail too long for its 160 points, wrapping onto three rows.
#[component]
fn Wrapped() -> impl IntoElement {
    let link =
        |name: &'static str| breadcrumb_item().child(breadcrumb_link().href("/").child(name));
    breadcrumb().child(
        breadcrumb_list()
            .w(px(160.0))
            .child(link("Organization"))
            .child(breadcrumb_separator())
            .child(link("Engineering"))
            .child(breadcrumb_separator())
            .child(link("Platform")),
    )
}

/// Wrapped rows are `breadcrumb-gap` apart with a pointer; on a touch
/// screen a touch target (44) from line to line, so the links' slops (12
/// above and below a 20 line) meet without overlapping.
#[test]
fn wrapped_rows_sit_a_touch_target_apart_on_a_touch_screen() {
    for (desktop, pitch) in [(true, 30.0), (false, 44.0)] {
        let app = start::<Wrapped>(desktop);
        let top = |link: &str| bounds(&app, &format!("role:link[{link}]")).origin.y.0;
        assert_eq!(
            top("Engineering") - top("Organization"),
            pitch,
            "desktop: {desktop}"
        );
        assert_eq!(
            top("Platform") - top("Engineering"),
            pitch,
            "desktop: {desktop}"
        );
    }
}

/// A separator's children that come and go switch it between them and
/// its chevron.
#[test]
fn a_separators_children_can_come_and_go() {
    let mut app = common::start_tsx("tests/tsx/breadcrumb_separator.tsx", true);
    // The chevron alone makes it 14 square; the slash alone, as wide as
    // the slash.
    let chevron_shown = |app: &Headless| size(app, "id:separator") == (14.0, 14.0);
    assert!(chevron_shown(&app));
    assert!(!app.screen().matches("id:separator >> text:/").unwrap());
    app.press("id:toggle").unwrap();
    app.wait_for("text:/").unwrap();
    assert!(!chevron_shown(&app), "the chevron hides");
    app.press("id:toggle").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(!app.shows("/"));
    assert!(chevron_shown(&app), "the chevron is back");
}

/// A link at rest and one in a scope that keeps the arrow
/// (`link-cursor: 0`).
#[component]
fn Cursors() -> impl IntoElement {
    let crumb = |name: &'static str| {
        breadcrumb()
            .accessibility_label(name)
            .child(breadcrumb_list().child(breadcrumb_item().child(breadcrumb_link().child(name))))
    };
    view().child(crumb("Hand")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("link-cursor", "0"))
            .child(crumb("Arrow")),
    )
}

/// A link shows `nsh/base`'s pointing hand; `link-cursor` 0 keeps the
/// arrow.
#[test]
fn a_links_cursor_follows_link_cursor() {
    let (app, styles) = common::start_styled::<Cursors>(true);
    let cursor = |name: &str| common::style(&app, &styles, &format!("role:link[{name}]")).cursor;
    assert_eq!(cursor("Hand"), nsh_core::Cursor::Pointer);
    assert_eq!(cursor("Arrow"), nsh_core::Cursor::Default);
}
