//! `Skeleton` in a headless engine: no size of its own, the app's size and
//! corners winning over its own, its fill, a scope's tokens reaching it, and
//! when it pulses (not with reduced motion, not out of sight, not paused).

mod common;

use common::{Styles, css, fill, light, size, start, start_styled, style};
use nsh_core::{platform::Lifecycle, prelude::*};
use nsh_longbridge::{
    ScopeTokens, components::skeleton::SKELETON, foundation::motion, skeleton, theme_scope,
};
use nsh_testing::Headless;

/// A bare skeleton, a sized one, a round one, one in a scope.
#[component]
fn Blocks() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(skeleton().test_id("bare"))
        .child(skeleton().test_id("line").h(px(16.0)).w(px(250.0)))
        .child(skeleton().test_id("avatar").size(px(48.0)).rounded_full())
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("skeleton", "#2563eb"))
                .child(skeleton().test_id("scoped").h(px(16.0)).w(px(100.0))),
        )
}

#[test]
fn it_takes_the_apps_size() {
    let app = start::<Blocks>(true);
    // No size of its own: nothing on screen.
    let bare = app.screen().layout("id:bare").unwrap();
    assert!(bare.is_none_or(|l| l.bounds.size.width.0 == 0.0 && l.bounds.size.height.0 == 0.0));
    assert_eq!(size(&app, "id:line"), (250.0, 16.0));
    assert_eq!(size(&app, "id:avatar"), (48.0, 48.0));
}

#[test]
fn its_fill_is_skeleton_and_a_scope_reaches_it() {
    let app = start::<Blocks>(true);
    assert_eq!(fill(&app, "id:line"), light(SKELETON));
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
}

#[test]
fn screen_readers_skip_it() {
    let app = start::<Blocks>(true);
    let node = app.screen().accessibility(Some("id:line")).unwrap();
    assert!(
        node.as_ref()
            .is_none_or(|n| n.role.is_none() && n.name.is_empty()),
        "{node:?}"
    );
}

/// A skeleton, one in a scope that stills it, and a view whose press
/// pauses the library's loops (and lets them go on at the next).
#[component]
fn Pausable() -> impl IntoElement {
    let hidden = signal(false);
    motion::set_loops_paused(move || hidden.get());
    view()
        .items_start()
        .gap(px(8.0))
        .child(skeleton().test_id("line").h(px(16.0)).w(px(100.0)))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("skeleton-animate", "0"))
                .child(skeleton().test_id("still").h(px(16.0)).w(px(100.0))),
        )
        .child(
            view()
                .test_id("hide")
                .size(px(40.0))
                .on_press(move || hidden.update(|h| *h = !*h)),
        )
}

/// Whether `selector` has its endless animation, as the host last got its
/// style.
fn pulses(app: &Headless, styles: &Styles, selector: &str) -> bool {
    style(app, styles, selector).animation.is_some()
}

#[test]
fn it_pulses_unless_its_token_says_no() {
    let (app, styles) = start_styled::<Pausable>(true);
    assert!(pulses(&app, &styles, "id:line"));
    assert!(
        !pulses(&app, &styles, "id:still"),
        "skeleton-animate: 0 in a scope"
    );
}

#[test]
fn it_is_still_with_reduced_motion_and_follows_the_setting() {
    let (mut app, styles) = start_styled::<Pausable>(true);
    app.set_environment("reduce motion", |e| e.reduce_motion = true)
        .unwrap();
    assert!(!pulses(&app, &styles, "id:line"));
    app.set_environment("motion again", |e| e.reduce_motion = false)
        .unwrap();
    assert!(pulses(&app, &styles, "id:line"));
}

/// A skeleton at the default pace, one at another and one whose duration
/// stills it.
#[component]
fn Paces() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(skeleton().test_id("default").h(px(16.0)).w(px(100.0)))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("skeleton-duration", "1000"))
                .child(skeleton().test_id("fast").h(px(16.0)).w(px(100.0))),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("skeleton-duration", "0"))
                .child(skeleton().test_id("none").h(px(16.0)).w(px(100.0))),
        )
}

#[test]
fn a_pulse_takes_skeleton_duration() {
    let (app, styles) = start_styled::<Paces>(true);
    let pulse = |id: &str| style(&app, &styles, &format!("id:{id}")).animation;
    // As before the token: Tailwind's `animate-pulse`, 2 s along its curve.
    let default = pulse("default").expect("pulses");
    assert_eq!(default.keyframes, Keyframes::Pulse);
    assert_eq!(default.duration, 2000.0);
    assert_eq!(default.easing, [0.4, 0.0, 0.6, 1.0]);
    assert_eq!(default.iterations, None);
    assert_eq!(pulse("fast").expect("pulses").duration, 1000.0);
    assert!(pulse("none").is_none(), "skeleton-duration: 0");
}

/// Nobody sees a hidden app's skeletons: no endless animation keeps its
/// clock running.
#[test]
fn it_stops_while_the_app_is_out_of_sight() {
    let (mut app, styles) = start_styled::<Pausable>(true);
    app.set_environment("hidden", |e| e.lifecycle = Lifecycle::Background)
        .unwrap();
    assert!(!pulses(&app, &styles, "id:line"));
    app.set_environment("behind", |e| e.lifecycle = Lifecycle::Inactive)
        .unwrap();
    assert!(
        pulses(&app, &styles, "id:line"),
        "visible, without the focus"
    );
}

#[test]
fn the_app_pauses_the_loops_and_lets_them_go_on() {
    let (mut app, styles) = start_styled::<Pausable>(true);
    app.press("id:hide").unwrap();
    assert!(!pulses(&app, &styles, "id:line"));
    app.press("id:hide").unwrap();
    assert!(pulses(&app, &styles, "id:line"));
}
