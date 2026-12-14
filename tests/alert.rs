//! `Alert` in a headless engine: its padding, the columns for an icon and
//! an action (only with one), the action spanning the text's rows, a
//! child that is not a part, parts added and removed at run time, the
//! colors of each variant, its role, live region and hidden icon, a
//! scope's tokens reaching it, and its TSX face.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use common::{bounds, css, fill, light, start, start_tsx};
use nsh_core::{
    Accessibility, AccessibilityRole, LiveRegion, MountItem, NodeId, Size as Viewport, ViewKind,
    platform::Os, prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    AlertVariant, IconName, ScopeTokens, Size, alert, alert_action, alert_description, alert_title,
    button,
    components::alert::{
        ALERT_DESCRIPTION_FOREGROUND, ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND,
        ALERT_DESTRUCTIVE_FOREGROUND, ALERT_FOREGROUND, ALERT_INFO, ALERT_INFO_BORDER,
        ALERT_INFO_DESCRIPTION_FOREGROUND, ALERT_INFO_FOREGROUND, ALERT_SUCCESS,
        ALERT_SUCCESS_BORDER, ALERT_SUCCESS_DESCRIPTION_FOREGROUND, ALERT_SUCCESS_FOREGROUND,
        ALERT_WARNING, ALERT_WARNING_BORDER, ALERT_WARNING_DESCRIPTION_FOREGROUND,
        ALERT_WARNING_FOREGROUND,
    },
    theme::semantic::CARD,
    theme_scope,
};
use nsh_testing::Headless;

/// Alerts with and without an icon and an action, a destructive one, and
/// one in a scope, each 400 wide.
#[component]
fn Alerts() -> impl IntoElement {
    view()
        .items_start()
        .w(px(400.0))
        .gap(px(16.0))
        .child(
            alert()
                .test_id("full")
                .icon(Some(IconName::Info))
                .child(alert_title().test_id("full-title").child("Heads up"))
                .child(
                    alert_description()
                        .test_id("full-description")
                        .child("You can add components to your app.")
                        .child(text("Second paragraph")),
                ),
        )
        .child(
            alert()
                .test_id("bare")
                .child(alert_title().test_id("bare-title").child("No icon")),
        )
        .child(
            alert()
                .test_id("action")
                .icon(Some(IconName::Info))
                .child(
                    alert_title()
                        .test_id("action-title")
                        .child("With an action"),
                )
                .child(
                    alert_description()
                        .test_id("action-description")
                        .child("Spans both rows"),
                )
                .child(
                    alert_action()
                        .test_id("action-part")
                        .child(button().size(Size::Xs).child("Undo")),
                ),
        )
        .child(
            alert()
                .test_id("short")
                .child(alert_title().child("One row"))
                .child(
                    alert_action()
                        .test_id("short-action")
                        .child(button().child("Retry")),
                ),
        )
        .child(
            alert()
                .test_id("destructive")
                .variant(AlertVariant::Destructive)
                .icon(Some(IconName::OctagonX))
                .child(alert_title().child("Payment failed"))
                .child(alert_description().child("Your card was declined.")),
        )
        .child(
            theme_scope()
                .w_full()
                .tokens(
                    ScopeTokens::new()
                        .set("alert", "#2563eb")
                        .set("alert-foreground", "#e11d48")
                        .set("alert-padding-x", 8),
                )
                .child(
                    alert()
                        .test_id("scoped")
                        .child(alert_title().test_id("scoped-title").child("Scoped"))
                        .child(view().child(text("App text"))),
                ),
        )
}

/// An alert with a child that is not a part, one with an action taller
/// than its text, each 400 wide, and a title outside an alert.
#[component]
fn Odd() -> impl IntoElement {
    view()
        .items_start()
        .w(px(400.0))
        .gap(px(16.0))
        .child(
            alert()
                .test_id("stray")
                .icon(Some(IconName::Info))
                .child(alert_title().test_id("stray-title").child("Stray title"))
                .child(
                    text("A stray body text written directly in the alert").test_id("stray-text"),
                ),
        )
        .child(
            alert()
                .test_id("tall")
                .icon(Some(IconName::Info))
                .child(alert_title().test_id("tall-title").child("Tall action"))
                .child(
                    alert_description()
                        .test_id("tall-description")
                        .child("One line"),
                )
                .child(
                    alert_action()
                        .test_id("tall-action")
                        .child(view().w(px(40.0)).h(px(80.0))),
                ),
        )
        .child(alert_title().test_id("lone-title").child("Lone title"))
}

#[test]
fn the_icon_has_a_column_and_the_text_starts_after_it() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:full");
    let title = bounds(&app, "id:full-title");
    let description = bounds(&app, "id:full-description");
    // The edge (1), `alert-padding-x` (16), the icon (16), `alert-gap` (12).
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 45.0);
    assert_eq!(description.origin.x.0, title.origin.x.0);
    // The text column fills the rest.
    assert_eq!(title.size.width.0, 400.0 - 45.0 - 17.0);
    // The edge and `alert-padding-y` (12) above the title; one 20 line;
    // `alert-title-gap` (2) to the description.
    assert_eq!(title.origin.y.0 - alert.origin.y.0, 13.0);
    assert_eq!(title.size.height.0, 20.0);
    assert_eq!(
        description.origin.y.0 - (title.origin.y.0 + title.size.height.0),
        2.0
    );
    // Two paragraphs, `alert-description-gap` (4) apart.
    assert_eq!(description.size.height.0, 44.0);
    let bottom = alert.origin.y.0 + alert.size.height.0;
    assert_eq!(
        bottom - (description.origin.y.0 + description.size.height.0),
        13.0
    );
}

#[test]
fn without_an_icon_there_is_no_column_and_no_gap() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:bare");
    let title = bounds(&app, "id:bare-title");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 17.0);
    assert_eq!(title.size.width.0, 400.0 - 34.0);
    // One row: 20 and the padding.
    assert_eq!(alert.size.height.0, 20.0 + 26.0);
}

#[test]
fn the_action_has_a_column_at_the_end_across_the_text() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:action");
    let action = bounds(&app, "id:action-part");
    let title = bounds(&app, "id:action-title");
    let description = bounds(&app, "id:action-description");
    // At the end, inside the padding, at the title's top.
    let end = alert.origin.x.0 + alert.size.width.0 - 17.0;
    assert_eq!(action.origin.x.0 + action.size.width.0, end);
    assert_eq!(action.origin.y.0, title.origin.y.0);
    // The text ends `alert-gap` before it.
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        action.origin.x.0 - 12.0
    );
    assert_eq!(description.size.width.0, title.size.width.0);
    // The two rows (42) are taller than an `xs` button (24): the action
    // adds no height.
    assert_eq!(alert.size.height.0, 42.0 + 26.0);
}

#[test]
fn an_action_beside_a_title_alone_adds_no_row() {
    let app = start::<Alerts>(true);
    let alert = bounds(&app, "id:short");
    let action = bounds(&app, "id:short-action");
    // The `md` button (32) is the row: no second row and gap beneath it.
    assert_eq!(action.size.height.0, 32.0);
    assert_eq!(alert.size.height.0, 32.0 + 26.0);
}

#[test]
fn a_child_that_is_not_a_part_goes_in_the_text_column() {
    let app = start::<Odd>(true);
    let alert = bounds(&app, "id:stray");
    let title = bounds(&app, "id:stray-title");
    let stray = bounds(&app, "id:stray-text");
    // The title keeps its place and width beside the icon.
    assert!(app.shows("Stray title"));
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 45.0);
    assert_eq!(title.size.width.0, 400.0 - 45.0 - 17.0);
    // The stray text goes under it, in the text's column, not the icon's.
    assert_eq!(stray.origin.x.0, title.origin.x.0);
    assert_eq!(stray.size.width.0, title.size.width.0);
    assert_eq!(
        stray.origin.y.0,
        title.origin.y.0 + title.size.height.0 + 2.0
    );
}

#[test]
fn a_tall_action_opens_no_gap_under_the_title() {
    let app = start::<Odd>(true);
    let alert = bounds(&app, "id:tall");
    let title = bounds(&app, "id:tall-title");
    let description = bounds(&app, "id:tall-description");
    let action = bounds(&app, "id:tall-action");
    // `alert-title-gap` (2) between the title and the description, as
    // with no action.
    assert_eq!(
        description.origin.y.0 - (title.origin.y.0 + title.size.height.0),
        2.0
    );
    // The action (80) is the alert's height; its extra is under the text.
    assert_eq!(action.size.height.0, 80.0);
    assert_eq!(action.origin.y.0, title.origin.y.0);
    assert_eq!(alert.size.height.0, 80.0 + 26.0);
}

#[test]
fn each_variant_colors_its_title_and_description() {
    let app = start::<Alerts>(true);
    let color = |words: &str| {
        Some(
            app.screen()
                .span_style(&format!("text:{words}"))
                .unwrap()
                .color
                .0,
        )
    };
    assert_eq!(color("Heads up"), light(ALERT_FOREGROUND));
    assert_eq!(
        color("You can add components to your app."),
        light(ALERT_DESCRIPTION_FOREGROUND)
    );
    // An element child of the description takes its text styles too.
    assert_eq!(
        color("Second paragraph"),
        light(ALERT_DESCRIPTION_FOREGROUND)
    );
    assert_eq!(color("Payment failed"), light(ALERT_DESTRUCTIVE_FOREGROUND));
    assert_eq!(
        color("Your card was declined."),
        light(ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND)
    );
    assert_ne!(
        light(ALERT_DESTRUCTIVE_FOREGROUND),
        light(ALERT_DESTRUCTIVE_DESCRIPTION_FOREGROUND)
    );
    // A title outside an alert takes the alert's text color, not NSH's
    // default black.
    let odd = start::<Odd>(true);
    let lone = odd.screen().span_style("text:Lone title").unwrap().color.0;
    assert_eq!(Some(lone), light(ALERT_FOREGROUND));
}

/// An alert whose icon, description and action come and go.
#[component]
fn Changing() -> impl IntoElement {
    let icon = signal(false);
    let description = signal(false);
    let action = signal(false);
    let toggle = |label: &'static str, on: Signal<bool>| {
        view()
            .on_press(move || on.update(|on| *on = !*on))
            .child(text(label))
    };
    view()
        .items_start()
        .w(px(400.0))
        .child(
            alert()
                .test_id("changing")
                .icon(move || icon.get().then_some(IconName::Info))
                .child(alert_title().test_id("changing-title").child("Changing"))
                .child(dynamic(move || {
                    description.get().then(|| {
                        alert_description()
                            .test_id("changing-description")
                            .child("Added later")
                    })
                }))
                .child(dynamic(move || {
                    action.get().then(|| {
                        alert_action()
                            .test_id("changing-action")
                            .child(button().child("Retry"))
                    })
                })),
        )
        .child(toggle("Toggle icon", icon))
        .child(toggle("Toggle description", description))
        .child(toggle("Toggle action", action))
}

#[test]
fn parts_added_and_removed_at_run_time_change_the_grid() {
    let mut app = start::<Changing>(true);
    let toggle = |app: &mut Headless, what: &str| {
        app.press(&format!("text:Toggle {what}")).unwrap();
        app.run_for(std::time::Duration::from_millis(50)).unwrap();
    };
    let title = |app: &Headless| {
        let alert = bounds(app, "id:changing");
        let title = bounds(app, "id:changing-title");
        (title.origin.x.0 - alert.origin.x.0, title.size.width.0)
    };
    assert_eq!(title(&app), (17.0, 400.0 - 34.0));
    // The icon makes its room, and gives it back.
    toggle(&mut app, "icon");
    assert_eq!(title(&app), (45.0, 400.0 - 45.0 - 17.0));
    toggle(&mut app, "icon");
    assert_eq!(title(&app), (17.0, 400.0 - 34.0));
    // An action makes its column: the title ends `alert-gap` before it.
    toggle(&mut app, "action");
    let action = bounds(&app, "id:changing-action");
    let (x, width) = title(&app);
    let alert = bounds(&app, "id:changing");
    assert_eq!(alert.origin.x.0 + x + width, action.origin.x.0 - 12.0);
    // The `md` button (32) is the one row.
    assert_eq!(alert.size.height.0, 32.0 + 26.0);
    // A description added later: the action spans it too, so the two rows
    // (42) are the height, not the button's row and the description's.
    toggle(&mut app, "description");
    let alert = bounds(&app, "id:changing");
    let title_bounds = bounds(&app, "id:changing-title");
    let description = bounds(&app, "id:changing-description");
    assert_eq!(
        description.origin.y.0 - (title_bounds.origin.y.0 + title_bounds.size.height.0),
        2.0
    );
    assert_eq!(alert.size.height.0, 42.0 + 26.0);
    // The action removed: its column goes, the text fills the alert.
    toggle(&mut app, "action");
    assert!(app.screen().id("id:changing-action").is_err());
    assert_eq!(title(&app), (17.0, 400.0 - 34.0));
    // The description removed: one row again.
    toggle(&mut app, "description");
    assert_eq!(bounds(&app, "id:changing").size.height.0, 20.0 + 26.0);
}

#[test]
fn the_fill_is_card_and_a_scope_reaches_it() {
    let app = start::<Alerts>(true);
    assert_eq!(fill(&app, "id:full"), light(CARD));
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
    let alert = bounds(&app, "id:scoped");
    let title = bounds(&app, "id:scoped-title");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 9.0);
    // The app's own text inside takes `alert-foreground`.
    let color = app.screen().span_style("text:App text").unwrap().color;
    assert_eq!(Some(color.0), css("#e11d48"));
}

/// Alerts heard at once, when idle, and not by themselves.
#[component]
fn Announced() -> impl IntoElement {
    let role = signal(AccessibilityRole::Summary);
    view()
        .w(px(400.0))
        .child(
            alert()
                .test_id("assertive")
                .icon(Some(IconName::TriangleAlert))
                .child(alert_title().child("Offline"))
                .child(alert_description().child("Changes are saved when you reconnect.")),
        )
        .child(
            alert()
                .test_id("polite")
                .role(move || Some(role.get()))
                .child(alert_title().child("Synced")),
        )
        .child(
            alert()
                .test_id("quiet")
                .role(Some(AccessibilityRole::None))
                .child(alert_title().child("Read-only")),
        )
        .child(
            view()
                .on_press(move || role.set(AccessibilityRole::Alert))
                .child(text("Urgent")),
        )
}

/// The accessibility props of each view, as the host last got them.
type Props = Arc<Mutex<HashMap<NodeId, Accessibility>>>;

fn start_announced() -> (Headless, Props) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Announced>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let props = Props::default();
    let seen = props.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewProps { id, props } = item {
                seen.lock()
                    .unwrap()
                    .insert(*id, props.accessibility.clone());
            }
        }
    });
    app.first_render().unwrap();
    (app, props)
}

#[test]
fn an_alert_is_heard_at_once_when_idle_or_not_by_itself() {
    let (mut app, props) = start_announced();
    let live = |app: &Headless, name: &str| {
        let id = app.screen().id(&format!("id:{name}")).unwrap();
        let a = props.lock().unwrap()[&id].clone();
        (a.role, a.live_region)
    };
    assert_eq!(
        live(&app, "assertive"),
        (AccessibilityRole::Alert, LiveRegion::Assertive)
    );
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Summary, LiveRegion::Polite)
    );
    assert_eq!(
        live(&app, "quiet"),
        (AccessibilityRole::None, LiveRegion::None)
    );
    // The alert reads its title and description; the icon is not read:
    // its `svg` is hidden, and the box around it is no element.
    assert!(app.screen().matches("role:alert").unwrap());
    assert!(app.shows("Offline"));
    assert!(app.shows("Changes are saved when you reconnect."));
    let nodes = app.screen().layout_nodes();
    let alert = app.screen().id("id:assertive").unwrap();
    let svg = nodes
        .iter()
        .find(|n| {
            n.kind == ViewKind::Canvas
                && nodes.iter().any(|b| b.id == n.parent && b.parent == alert)
        })
        .expect("the icon's svg, in its box in the alert");
    {
        let props = props.lock().unwrap();
        assert!(props[&svg.id].hidden);
        // A view sent no accessibility props has the defaults.
        let icon_box = props.get(&svg.parent).cloned().unwrap_or_default();
        assert_eq!(icon_box, Accessibility::default());
    }
    app.press("text:Urgent").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(
        live(&app, "polite"),
        (AccessibilityRole::Alert, LiveRegion::Assertive)
    );
}

#[test]
fn tsx_takes_the_icon_variant_role_and_parts() {
    let app = start_tsx("tests/tsx/alert.tsx", true);
    let alert = bounds(&app, "id:tsx");
    let title = bounds(&app, "text:Payment failed");
    assert_eq!(title.origin.x.0 - alert.origin.x.0, 45.0);
    let color = app
        .screen()
        .span_style("text:Payment failed")
        .unwrap()
        .color;
    assert_eq!(Some(color.0), light(ALERT_DESTRUCTIVE_FOREGROUND));
    assert!(app.screen().matches("id:update").unwrap());
    assert!(app.screen().matches("role:summary").unwrap());
}

/// An alert with every part on a page the app swaps for another (a
/// router's page change), and back: the parts' cleanups leave the alert
/// alone once it is gone.
#[test]
fn a_page_taken_down_with_its_alerts_leaves_no_panic() {
    use std::sync::atomic::Ordering;
    let disposed = common::disposed_reads();
    let mut app = start_tsx("tests/tsx/alert_page.tsx", true);
    for _ in 0..4 {
        app.press("id:swap").unwrap();
        app.run_for(std::time::Duration::from_millis(50)).unwrap();
    }
    assert!(app.screen().matches("text:Saved").unwrap());
    assert_eq!(disposed.load(Ordering::SeqCst), 0);
}

/// A status alert of each tint, with an icon, a title and a description.
#[component]
fn Tones() -> impl IntoElement {
    let tone = |id: &'static str, variant, title: &'static str, description: &'static str| {
        alert()
            .test_id(id)
            .variant(variant)
            .icon(Some(IconName::Info))
            .child(alert_title().child(title))
            .child(alert_description().child(description))
    };
    view()
        .items_start()
        .w(px(400.0))
        .gap(px(16.0))
        .child(tone(
            "success",
            AlertVariant::Success,
            "Saved",
            "All changes are saved.",
        ))
        .child(tone(
            "warning",
            AlertVariant::Warning,
            "Expiring",
            "The key expires soon.",
        ))
        .child(tone(
            "info",
            AlertVariant::Info,
            "Syncing",
            "This takes a minute.",
        ))
}

#[test]
fn status_variants_take_a_tint_an_edge_and_a_shade_of_their_color() {
    let (app, styles) = common::start_styled::<Tones>(true);
    for (id, tint, edge, shade, description, title, words) in [
        (
            "success",
            ALERT_SUCCESS,
            ALERT_SUCCESS_BORDER,
            ALERT_SUCCESS_FOREGROUND,
            ALERT_SUCCESS_DESCRIPTION_FOREGROUND,
            "Saved",
            "All changes are saved.",
        ),
        (
            "warning",
            ALERT_WARNING,
            ALERT_WARNING_BORDER,
            ALERT_WARNING_FOREGROUND,
            ALERT_WARNING_DESCRIPTION_FOREGROUND,
            "Expiring",
            "The key expires soon.",
        ),
        (
            "info",
            ALERT_INFO,
            ALERT_INFO_BORDER,
            ALERT_INFO_FOREGROUND,
            ALERT_INFO_DESCRIPTION_FOREGROUND,
            "Syncing",
            "This takes a minute.",
        ),
    ] {
        let selector = format!("id:{id}");
        assert_eq!(fill(&app, &selector), light(tint), "{id}");
        let style = common::style(&app, &styles, &selector);
        assert_eq!(Some(style.borders.colors[0].0), light(edge), "{id}");
        let color = |words: &str| {
            Some(
                app.screen()
                    .span_style(&format!("text:{words}"))
                    .unwrap()
                    .color
                    .0,
            )
        };
        assert_eq!(color(title), light(shade), "{id}");
        assert_eq!(color(words), light(description), "{id}");
    }
    // Each status is its own color.
    assert_ne!(light(ALERT_SUCCESS), light(ALERT_WARNING));
    assert_ne!(
        light(ALERT_SUCCESS_FOREGROUND),
        light(ALERT_INFO_FOREGROUND)
    );
}

/// An alert whose icon a scope colors apart from its title.
#[component]
fn IconTone() -> impl IntoElement {
    view().w(px(400.0)).child(
        theme_scope()
            .w_full()
            .tokens(ScopeTokens::new().set("alert-warning-icon-foreground", "#e11d48"))
            .child(
                alert()
                    .variant(AlertVariant::Warning)
                    .icon(Some(IconName::TriangleAlert))
                    .child(alert_title().child("Expiring")),
            ),
    )
}

#[test]
fn the_icon_takes_its_own_token() {
    let (app, strokes) = common::start_dark::<IconTone>();
    // The alert's one drawing is its icon.
    let drawn: Vec<_> = strokes
        .lock()
        .unwrap()
        .values()
        .flatten()
        .copied()
        .collect();
    assert_eq!(drawn, vec![nsh_core::Color::parse("#e11d48").unwrap()]);
    let title = app.screen().span_style("text:Expiring").unwrap().color;
    assert_eq!(title, common::dark(ALERT_WARNING_FOREGROUND));
}

#[component]
fn CustomTextAlert() -> impl IntoElement {
    alert()
        .text_color(AdaptiveColor::rgb(0x2563eb, 0x93c5fd))
        .icon(Some(IconName::Info))
        .child(alert_title().child("Ready"))
}

#[test]
fn an_unmodified_icon_still_inherits_the_alert_text_style() {
    let (app, strokes) = common::start_dark::<CustomTextAlert>();
    let ink = app.screen().span_style("text:Ready").unwrap().color;
    assert_eq!(ink, nsh_core::Color::parse("#93c5fd").unwrap());
    let drawn: Vec<_> = strokes
        .lock()
        .unwrap()
        .values()
        .flatten()
        .copied()
        .collect();
    assert_eq!(drawn, vec![ink]);
}
