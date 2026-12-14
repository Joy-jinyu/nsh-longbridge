//! `Stepper` in a headless engine: the group and each step's description
//! ("Step 2 of 3", completed), the current step announced as the current
//! step, an invalid step announced and drawn as an error; a stepper that is
//! not `selectable` taking no press and no focus; a `selectable` one whose
//! done steps report `onChange` from a press and from the keyboard, the
//! current and upcoming ones reporting nothing, the app refusing a step;
//! the indicator's look following `step`, a scoped token and the app's
//! class (the circle too); the connectors (none after the last, the done
//! color after a done step, a vertical one under the indicator, also right
//! to left); an invalid done step's hover and press agreeing; the count
//! following steps added and removed, and the highest step's number; a
//! touch screen's hit slop, short of the next step's.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use common::{bounds, css, fill, light, parent_of, radius, start_styled, tab};
use nsh_core::{AccessibilityCurrent, NodeId, geometry::Axis, prelude::*};
use nsh_longbridge::{
    ScopeTokens,
    components::stepper::{
        STEPPER_CONNECTOR, STEPPER_CURRENT_INDICATOR, STEPPER_CURRENT_INDICATOR_BORDER,
        STEPPER_DONE_CONNECTOR, STEPPER_DONE_INDICATOR, STEPPER_DONE_INDICATOR_BORDER,
        STEPPER_INDICATOR, STEPPER_INDICATOR_BORDER, STEPPER_INDICATOR_INVALID,
    },
    stepper, stepper_item, theme_scope,
};
use nsh_testing::Headless;

/// The step whose label reads `label`: its trigger, the element screen
/// readers hear (the label's text is in the text column, in the trigger).
fn step(app: &Headless, label: &str) -> String {
    let words = parent_of(app, &format!("text:{label}"));
    let trigger = parent_of(app, &format!("view:{words}"));
    format!("view:{trigger}")
}

/// The indicator of the step whose label reads `label`: the trigger's
/// first child.
fn indicator(app: &Headless, label: &str) -> String {
    let trigger = app.screen().id(&step(app, label)).unwrap();
    let first = app
        .screen()
        .layout_nodes()
        .iter()
        .find(|n| n.parent == trigger)
        .unwrap()
        .id;
    format!("view:{first}")
}

/// The connector after the step whose label reads `label`: the item's
/// second child.
fn connector(app: &Headless, label: &str) -> NodeId {
    let trigger = app.screen().id(&step(app, label)).unwrap();
    let item = parent_of(app, &format!("view:{trigger}"));
    app.screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.parent == item)
        .nth(1)
        .unwrap()
        .id
}

fn description(app: &Headless, label: &str) -> Option<String> {
    app.screen()
        .accessibility_description(&step(app, label))
        .unwrap()
}

/// Three steps at the second, the app keeping the step; `selectable` from
/// `selectable`, and the app refusing step 1 while `refuse`.
fn flow(selectable: bool, refuse: bool) -> impl IntoElement {
    let at = signal(2u32);
    let seen = signal(0u32);
    view()
        .child(
            stepper()
                .step(at)
                .selectable(selectable)
                .on_change(move |to: &u32| {
                    seen.update(|n| *n += 1);
                    if !(refuse && *to == 1) {
                        at.set(*to);
                    }
                })
                .accessibility_label("Checkout steps")
                .child(stepper_item().step(1).child("Account"))
                .child(stepper_item().step(2).child("Shipping"))
                .child(stepper_item().step(3).child("Payment")),
        )
        .child(text(move || {
            format!("step:{} seen:{}", at.get(), seen.get())
        }))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .on_press(move || at.update(|n| *n += 1))
                .child(text("Next")),
        )
}

#[component]
fn Plain() -> impl IntoElement {
    flow(false, false)
}

#[component]
fn Selectable() -> impl IntoElement {
    flow(true, false)
}

#[component]
fn Refusing() -> impl IntoElement {
    flow(true, true)
}

#[test]
fn screen_readers_hear_the_group_the_position_and_the_current_step() {
    let app = common::start::<Plain>(true);
    let screen = app.screen();
    assert!(screen.matches("role:group[Checkout steps]").unwrap());
    assert_eq!(
        description(&app, "Account").as_deref(),
        Some("Step 1 of 3, completed")
    );
    assert_eq!(
        description(&app, "Shipping").as_deref(),
        Some("Step 2 of 3")
    );
    assert_eq!(description(&app, "Payment").as_deref(), Some("Step 3 of 3"));
    let state = |label: &str| screen.accessibility_state(&step(&app, label)).unwrap();
    assert_eq!(state("Shipping").current, Some(AccessibilityCurrent::Step));
    assert_eq!(state("Account").current, None);
    assert_eq!(state("Payment").current, None);
    // One element each, with no role while it takes no press. (Its
    // indicator is hidden from screen readers; the headless screen's name
    // joins every text inside an element, hidden or not, so it reads "2
    // Shipping" here.)
    let node = screen
        .accessibility(Some(&step(&app, "Shipping")))
        .unwrap()
        .unwrap();
    assert_ne!(node.role, Some(AccessibilityRole::Button));
    assert!(node.children.is_empty());
}

#[test]
fn a_stepper_that_is_not_selectable_takes_no_press_and_no_focus() {
    let mut app = common::start::<Plain>(true);
    assert!(!app.screen().matches("role:button[Account]").unwrap());
    app.press(&step(&app, "Account")).unwrap();
    app.wait_for("text:step:2 seen:0").unwrap();
    // Tab goes past the steps to the app's own button.
    tab(&mut app);
    app.press_key("Return").unwrap();
    app.wait_for("text:step:3 seen:0").unwrap();
}

#[test]
fn a_done_step_reports_its_press_and_the_others_do_not() {
    let mut app = common::start::<Selectable>(true);
    let screen = app.screen();
    assert!(screen.matches("role:button[Account]").unwrap());
    // The current step's name ends with its label (the headless screen
    // reads its hidden number too: see above).
    assert!(screen.matches("role:button[/Shipping$/]").unwrap());
    assert!(
        !screen.matches("role:button[/Payment$/]").unwrap(),
        "an upcoming step is no button"
    );
    app.press("role:button[/Shipping$/]").unwrap();
    app.press(&step(&app, "Payment")).unwrap();
    app.wait_for("text:step:2 seen:0").unwrap();
    app.press("role:button[Account]").unwrap();
    app.wait_for("text:step:1 seen:1").unwrap();
    // Now the first step is current, the others upcoming.
    assert!(!app.screen().matches("role:button[/Shipping$/]").unwrap());
    assert_eq!(description(&app, "Account").as_deref(), Some("Step 1 of 3"));
}

#[test]
fn the_keyboard_goes_back_to_a_done_step() {
    let mut app = common::start::<Selectable>(true);
    // The first stop is the done step; Return presses it.
    tab(&mut app);
    app.press_key("Return").unwrap();
    app.wait_for("text:step:1 seen:1").unwrap();
    // The focus stays on it, now the current step: Space reports nothing.
    app.press_key("Space").unwrap();
    app.wait_for("text:step:1 seen:1").unwrap();
    // The next stop is the app's button: the upcoming steps take none.
    tab(&mut app);
    app.press_key("Return").unwrap();
    app.wait_for("text:step:2 seen:1").unwrap();
}

#[test]
fn a_step_the_app_refuses_is_not_shown() {
    let mut app = common::start::<Refusing>(true);
    app.press("role:button[Account]").unwrap();
    app.wait_for("text:step:2 seen:1").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state(&step(&app, "Shipping"))
            .unwrap()
            .current,
        Some(AccessibilityCurrent::Step)
    );
}

#[test]
fn the_indicators_and_connectors_follow_the_step() {
    let mut app = common::start::<Plain>(true);
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(
        fill(&app, &indicator(&app, "Account")),
        light(STEPPER_DONE_INDICATOR)
    );
    assert_eq!(
        fill(&app, &indicator(&app, "Shipping")),
        light(STEPPER_CURRENT_INDICATOR)
    );
    assert_eq!(
        fill(&app, &indicator(&app, "Payment")),
        light(STEPPER_INDICATOR)
    );
    let line = |app: &Headless, label: &str| fill(app, &format!("view:{}", connector(app, label)));
    assert_eq!(line(&app, "Account"), light(STEPPER_DONE_CONNECTOR));
    assert_eq!(line(&app, "Shipping"), light(STEPPER_CONNECTOR));
    // The indicator is 24 across, the line 2 thick at its middle.
    assert_eq!(
        common::size(&app, &indicator(&app, "Account")),
        (24.0, 24.0)
    );
    let account = bounds(&app, &format!("view:{}", connector(&app, "Account")));
    let dot = bounds(&app, &indicator(&app, "Account"));
    assert_eq!(account.size.height.0, 2.0);
    assert_eq!(account.origin.y.0, dot.origin.y.0 + 11.0);
    assert!(account.size.width.0 > 50.0, "the lines share the room");
    // The last step has none.
    assert!(
        app.screen()
            .layout(&format!("view:{}", connector(&app, "Payment")))
            .unwrap()
            .is_none_or(|l| l.bounds.size.width.0 == 0.0),
        "no line after the last step"
    );
    // The app moves on: the second step is done, its line too.
    app.press("text:Next").unwrap();
    app.wait_for("text:step:3 seen:0").unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(
        fill(&app, &indicator(&app, "Shipping")),
        light(STEPPER_DONE_INDICATOR)
    );
    assert_eq!(line(&app, "Shipping"), light(STEPPER_DONE_CONNECTOR));
}

/// A vertical stepper with an invalid step and descriptions, a scoped
/// current fill, and an indicator class.
#[component]
fn Column() -> impl IntoElement {
    view()
        .child(
            stepper()
                .step(2)
                .orientation(Axis::Vertical)
                .accessibility_label("Import")
                .child(
                    stepper_item()
                        .step(1)
                        .invalid(true)
                        .description(Some("3 rows have no email".into()))
                        .child("Upload"),
                )
                .child(stepper_item().step(2).child("Map"))
                .child(stepper_item().step(3).child("Review")),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("stepper-current-indicator", "#2563eb"))
                .child(
                    stepper()
                        .step(1)
                        .child(stepper_item().step(1).child("Scoped"))
                        .child(
                            stepper_item()
                                .step(2)
                                .indicator_class(Some("bg-[#16a34a] rounded-md".into()))
                                .child("Classed"),
                        ),
                ),
        )
}

#[test]
fn an_invalid_step_is_announced_and_drawn_as_an_error() {
    let mut app = common::start::<Column>(true);
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert!(
        app.screen()
            .accessibility_state(&step(&app, "Upload"))
            .unwrap()
            .invalid
    );
    assert_eq!(
        fill(&app, &indicator(&app, "Upload")),
        light(STEPPER_INDICATOR_INVALID)
    );
}

#[test]
fn a_vertical_connector_runs_under_the_indicator_to_the_next_step() {
    let app = common::start::<Column>(true);
    let dot = bounds(&app, &indicator(&app, "Upload"));
    let next = bounds(&app, &indicator(&app, "Map"));
    let line = bounds(&app, &format!("view:{}", connector(&app, "Upload")));
    assert_eq!(line.size.width.0, 2.0);
    assert_eq!(line.origin.x.0, dot.origin.x.0 + 11.0);
    // From 4 below the indicator to 4 above the next one.
    assert_eq!(line.origin.y.0, dot.origin.y.0 + 28.0);
    assert_eq!(line.origin.y.0 + line.size.height.0, next.origin.y.0 - 4.0);
    // Beside the description: the next step starts 24 below the text.
    let words = bounds(&app, "text:3 rows have no email");
    assert_eq!(
        next.origin.y.0,
        words.origin.y.0 + words.size.height.0 + 24.0
    );
}

#[test]
fn a_scoped_token_and_the_apps_class_reach_the_indicator() {
    let mut app = common::start::<Column>(true);
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(
        fill(&app, &indicator(&app, "Scoped")),
        common::css("#2563eb")
    );
    assert_eq!(
        fill(&app, &indicator(&app, "Classed")),
        common::css("#16a34a")
    );
}

#[test]
fn the_indicators_circle_is_a_class_the_apps_class_replaces() {
    let (mut app, styles) = start_styled::<Column>(true);
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert!(radius(&app, &styles, &indicator(&app, "Scoped")) >= 12.0);
    assert_eq!(radius(&app, &styles, &indicator(&app, "Classed")), 6.0);
}

#[test]
fn a_vertical_connector_starts_at_the_right_from_right_to_left() {
    let app = common::start_rtl::<Column>();
    let dot = bounds(&app, &indicator(&app, "Upload"));
    let line = bounds(&app, &format!("view:{}", connector(&app, "Upload")));
    assert!(dot.origin.x.0 > 400.0, "the indicator is at the right");
    assert_eq!(line.size.width.0, 2.0);
    assert_eq!(line.origin.x.0, dot.origin.x.0 + 11.0, "under its center");
}

/// A `selectable` stepper at its third step, the first done but
/// `invalid`.
#[component]
fn Fixing() -> impl IntoElement {
    let at = signal(3u32);
    view()
        .child(
            stepper()
                .step(at)
                .selectable(true)
                .on_change(move |to: &u32| at.set(*to))
                .child(stepper_item().step(1).invalid(true).child("Upload"))
                .child(stepper_item().step(2).child("Map"))
                .child(stepper_item().step(3).child("Review")),
        )
        .child(text(move || format!("step:{}", at.get())))
        .child(view().test_id("away").size(px(40.0)))
}

#[test]
fn an_invalid_done_step_shows_the_hover_it_takes_the_press_for() {
    let mut app = common::start::<Fixing>(true);
    let settle = |app: &mut Headless| app.run_for(std::time::Duration::from_millis(300)).unwrap();
    app.hover("id:away").unwrap();
    settle(&mut app);
    let upload = fill(&app, &indicator(&app, "Upload"));
    let review = fill(&app, &indicator(&app, "Review"));
    assert_eq!(upload, light(STEPPER_INDICATOR_INVALID));
    app.hover(&step(&app, "Upload")).unwrap();
    settle(&mut app);
    assert_ne!(fill(&app, &indicator(&app, "Upload")), upload, "lit");
    // The current step takes no press: no hover either.
    app.hover(&step(&app, "Review")).unwrap();
    settle(&mut app);
    assert_eq!(fill(&app, &indicator(&app, "Review")), review);
    app.press(&step(&app, "Upload")).unwrap();
    app.wait_for("text:step:1").unwrap();
}

/// Steps numbered with a gap: 1, 2 and 4.
#[component]
fn Gapped() -> impl IntoElement {
    view().child(
        stepper()
            .step(2)
            .child(stepper_item().step(1).child("G1"))
            .child(stepper_item().step(2).child("G2"))
            .child(stepper_item().step(4).child("G4")),
    )
}

#[test]
fn the_count_is_the_highest_step() {
    let app = common::start::<Gapped>(true);
    assert_eq!(description(&app, "G2").as_deref(), Some("Step 2 of 4"));
    assert_eq!(description(&app, "G4").as_deref(), Some("Step 4 of 4"));
    let line = |label: &str| {
        app.screen()
            .layout(&format!("view:{}", connector(&app, label)))
            .unwrap()
            .is_some_and(|l| l.bounds.size.width.0 > 0.0)
    };
    assert!(line("G2"));
    assert!(!line("G4"), "the highest is the last");
}

/// Steps the app adds and removes.
#[component]
fn Growing() -> impl IntoElement {
    let count = signal(2u32);
    view()
        .child(stepper().step(1).child(each(
            move || (1..=count.get()).collect::<Vec<_>>(),
            |n| *n,
            |n, _| {
                let n = n.get_untracked();
                stepper_item().step(n).child(format!("S{n}"))
            },
        )))
        .child(
            view()
                .role(AccessibilityRole::Button)
                .on_press(move || count.update(|n| *n += 1))
                .child(text("Add")),
        )
        .child(
            view()
                .role(AccessibilityRole::Button)
                .on_press(move || count.update(|n| *n -= 1))
                .child(text("Remove")),
        )
}

#[test]
fn the_count_and_the_last_step_follow_the_steps() {
    let mut app = common::start::<Growing>(true);
    assert_eq!(description(&app, "S1").as_deref(), Some("Step 1 of 2"));
    let has_line = |app: &Headless, label: &str| {
        app.screen()
            .layout(&format!("view:{}", connector(app, label)))
            .unwrap()
            .is_some_and(|l| l.bounds.size.width.0 > 0.0)
    };
    assert!(!has_line(&app, "S2"));
    app.press("text:Add").unwrap();
    app.wait_for("text:S3").unwrap();
    assert_eq!(description(&app, "S1").as_deref(), Some("Step 1 of 3"));
    assert!(has_line(&app, "S2"), "no longer the last");
    assert!(!has_line(&app, "S3"));
    app.press("text:Remove").unwrap();
    app.press("text:Remove").unwrap();
    app.wait_for_gone("text:S2", std::time::Duration::from_secs(1))
        .unwrap();
    assert_eq!(description(&app, "S1").as_deref(), Some("Step 1 of 1"));
    assert!(!has_line(&app, "S1"));
}

/// `C` on a touch screen, and the hit slop the host got for each view.
fn on_touch<C: Component<Props = ()>>() -> (Headless, Arc<Mutex<HashMap<NodeId, EdgeInsets>>>) {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(400.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = nsh_core::platform::Os::Ios;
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
    (app, slops)
}

fn slop(app: &Headless, slops: &Mutex<HashMap<NodeId, EdgeInsets>>, label: &str) -> EdgeInsets {
    let id = app.screen().id(&step(app, label)).unwrap();
    slops.lock().unwrap().get(&id).copied().unwrap_or_default()
}

fn edges(top: f32, side: f32) -> EdgeInsets {
    EdgeInsets {
        top: px(top),
        bottom: px(top),
        left: px(side),
        right: px(side),
    }
}

#[test]
fn a_pressable_step_gets_a_touch_screens_hit_slop() {
    let (app, slops) = on_touch::<Selectable>();
    // 24 to see, 44 to press; in a row, the sides stop at half the room
    // to the next step (a `stepper-gap` each side of the line).
    assert_eq!(slop(&app, &slops, "Account"), edges(10.0, 8.0));
    assert_eq!(slop(&app, &slops, "Payment"), EdgeInsets::default());
}

/// A `selectable` column with 8 between its steps.
#[component]
fn TightColumn() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("stepper-item-gap", 8))
        .child(
            stepper()
                .step(2)
                .selectable(true)
                .orientation(Axis::Vertical)
                .child(stepper_item().step(1).child("Account"))
                .child(stepper_item().step(2).child("Shipping")),
        )
}

#[test]
fn a_columns_hit_slop_stops_at_half_the_room_between_its_steps() {
    let (app, slops) = on_touch::<TightColumn>();
    assert_eq!(slop(&app, &slops, "Account"), edges(4.0, 10.0));
}

/// A stepper the app turns from a row to a column.
#[component]
fn Turning() -> impl IntoElement {
    let axis = signal(Axis::Horizontal);
    view()
        .child(
            stepper()
                .step(1)
                .orientation(axis)
                .child(stepper_item().step(1).child("One"))
                .child(stepper_item().step(2).child("Two")),
        )
        .child(
            view()
                .role(AccessibilityRole::Button)
                .on_press(move || axis.set(Axis::Vertical))
                .child(text("Turn")),
        )
}

#[test]
fn the_orientation_follows_the_app() {
    let mut app = common::start::<Turning>(true);
    let one = bounds(&app, &indicator(&app, "One"));
    let two = bounds(&app, &indicator(&app, "Two"));
    assert_eq!(two.origin.y.0, one.origin.y.0, "a row");
    assert!(two.origin.x.0 > one.origin.x.0);
    app.press("text:Turn").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    let one = bounds(&app, &indicator(&app, "One"));
    let two = bounds(&app, &indicator(&app, "Two"));
    assert_eq!(two.origin.x.0, one.origin.x.0, "a column");
    // 24 between the first step's text and the second step.
    assert_eq!(two.origin.y.0, one.origin.y.0 + 24.0 + 24.0);
    let line = bounds(&app, &format!("view:{}", connector(&app, "One")));
    // From 4 below the first indicator to 4 above the second.
    assert_eq!((line.size.width.0, line.size.height.0), (2.0, 16.0));
}

/// The checkout flow in a scope that outlines the current and upcoming
/// steps, the current one thicker.
#[component]
fn Outlined() -> impl IntoElement {
    theme_scope()
        .tokens(
            ScopeTokens::new()
                .set("stepper-current-indicator", "transparent")
                .set("stepper-current-indicator-border", "#18181b")
                .set("stepper-current-indicator-border-width", "2px")
                .set("stepper-indicator", "transparent")
                .set("stepper-indicator-border", "#e4e4e7"),
        )
        .child(flow(false, false))
}

/// Each place's edge follows its tokens, inside the indicator's size; by
/// default none shows.
#[test]
fn the_indicators_edges_follow_their_place() {
    let (app, styles) = start_styled::<Outlined>(true);
    let edge = |label: &str| {
        let s = common::style(&app, &styles, &indicator(&app, label));
        (s.borders.widths.top.0, s.borders.colors[0].0)
    };
    assert_eq!(edge("Shipping"), (2.0, css("#18181b").unwrap()));
    assert_eq!(edge("Payment"), (1.0, css("#e4e4e7").unwrap()));
    assert_eq!(edge("Account").1 & 0xff, 0, "a done step's edge unseen");
    assert_eq!(
        common::size(&app, &indicator(&app, "Shipping")),
        (24.0, 24.0)
    );
    assert_eq!(light(STEPPER_INDICATOR_BORDER), None);
    assert_eq!(light(STEPPER_CURRENT_INDICATOR_BORDER), None);
    assert_eq!(light(STEPPER_DONE_INDICATOR_BORDER), None);
}
