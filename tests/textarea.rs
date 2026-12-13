//! `Textarea` in a headless engine: it grows with its text in the same
//! layout as the edit, from its least height, up to an app's cap; its
//! sizes change the text, not the height; Return breaks the line or
//! submits; the host field's own events passed on; the states screen
//! readers get.

mod common;

use nsh_core::{Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_longbridge::{InputCaretEvent, InputVariant, Size, TextareaEvent, textarea};
use nsh_testing::Headless;

fn start<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// A controlled textarea, one capped at 120 points, one that submits on
/// Return, a disabled and an invalid one.
#[component]
fn Areas() -> impl IntoElement {
    let text_value = signal(String::new());
    let sent = signal(String::new());
    view()
        .items_start()
        .child(
            textarea()
                .value(move || Some(text_value.get().into()))
                .on_change(move |value: &String| text_value.set(value.clone()))
                .placeholder("Type your message here.")
                .accessibility_label("Message"),
        )
        .child(textarea().max_h(px(120.0)).accessibility_label("Capped"))
        .child(
            textarea()
                .submit_behavior(SubmitBehavior::Submit)
                .on_submit(move |value: &String| sent.set(value.clone()))
                .accessibility_label("Chat"),
        )
        .child(textarea().disabled(true).accessibility_label("Disabled"))
        .child(textarea().invalid(true).accessibility_label("Invalid"))
        .child(text(move || format!("sent:{}", sent.get())))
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
fn it_starts_at_its_least_height() {
    let app = start::<Areas>(true);
    assert_eq!(height(&app, "label:Message"), 64.0);
}

#[test]
fn it_grows_with_each_line_in_the_same_layout() {
    let mut app = start::<Areas>(true);
    // Five lines of 20 points, 8 above and below, a 1-point edge.
    let tall = 5.0 * 20.0 + 2.0 * 8.0 + 2.0;
    app.type_text("label:Message", "one").unwrap();
    for _ in 0..4 {
        app.submit("label:Message").unwrap();
    }
    assert_eq!(
        app.screen().input_text("label:Message").unwrap(),
        Some("one\n\n\n\n")
    );
    // No frame between the edit and the height: the host measures the
    // text in the layout the edit makes.
    assert_eq!(height(&app, "label:Message"), tall);
    app.type_text("label:Message", "x").unwrap();
    assert_eq!(height(&app, "label:Message"), tall);
}

#[test]
fn an_apps_cap_stops_it_growing() {
    let mut app = start::<Areas>(true);
    app.type_text("label:Capped", "a").unwrap();
    for _ in 0..10 {
        app.submit("label:Capped").unwrap();
    }
    assert_eq!(height(&app, "label:Capped"), 120.0);
}

#[test]
fn return_submits_when_asked() {
    let mut app = start::<Areas>(true);
    app.type_text("label:Chat", "hello").unwrap();
    app.submit("label:Chat").unwrap();
    app.wait_for("text:sent:hello").unwrap();
    assert_eq!(
        app.screen().input_text("label:Chat").unwrap(),
        Some("hello")
    );
}

#[test]
fn screen_readers_get_the_states() {
    let app = start::<Areas>(true);
    let screen = app.screen();
    assert!(
        screen
            .accessibility_state("label:Disabled")
            .unwrap()
            .disabled
    );
    assert!(screen.accessibility_state("label:Invalid").unwrap().invalid);
}

/// The four sizes, empty.
#[component]
fn Sizes() -> impl IntoElement {
    view()
        .child(textarea().size(Size::Xs).accessibility_label("xs"))
        .child(textarea().size(Size::Sm).accessibility_label("sm"))
        .child(textarea().accessibility_label("md"))
        .child(textarea().size(Size::Lg).accessibility_label("lg"))
}

/// Three lines of `size`'s text: the line height follows the text size.
fn three_lines(desktop: bool, size: &str) -> f32 {
    let mut app = start::<Sizes>(desktop);
    let selector = format!("label:{size}");
    assert_eq!(height(&app, &selector), 64.0, "{size}");
    app.type_text(&selector, "a").unwrap();
    app.submit(&selector).unwrap();
    app.submit(&selector).unwrap();
    height(&app, &selector)
}

#[test]
fn sizes_change_the_text_not_the_least_height() {
    // 8 above and below, a 1-point edge; lines of 16 / 20 / 24 with a
    // pointer, 20 / 24 on touch screens (12 / 14 / 16 and 14 / 16 points
    // of text).
    let frame: f32 = 18.0;
    for (size, pointer_line, touch_line) in [
        ("xs", 16.0_f32, 20.0),
        ("sm", 20.0, 20.0),
        ("md", 20.0, 24.0),
        ("lg", 24.0, 24.0),
    ] {
        let pointer = (3.0 * pointer_line + frame).max(64.0);
        assert_eq!(three_lines(true, size), pointer, "{size}");
        assert_eq!(three_lines(false, size), 3.0 * touch_line + frame, "{size}");
    }
}

/// A message field that notes its keys and whether a composition is going
/// on.
#[component]
fn Message() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |line: String| log.update(|l| l.push(line));
    view()
        .items_start()
        .child(
            textarea()
                .accessibility_label("Draft")
                .on_key_press(move |key: &String| note(format!("press {key}")))
                .on_composition_change(move |e: &TextareaEvent| {
                    if let TextareaEvent::CompositionChange { composing, text } = e {
                        note(format!("compose {composing} {text}"))
                    }
                })
                .on_selection_change(move |e: &TextareaEvent| {
                    if let TextareaEvent::SelectionChange { start, end } = e {
                        note(format!("select {start}-{end}"))
                    }
                })
                .on_caret_move(move |e: &InputCaretEvent| {
                    let tall = e.bounds.size.height.0 > 0.0;
                    let placed = e.page_bounds.origin.x.0 >= e.bounds.origin.x.0;
                    note(format!("caret {tall} {placed}"))
                }),
        )
        .child(text(move || log.get().join("|")))
}

#[test]
fn it_passes_on_the_host_fields_events() {
    let mut app = start::<Message>(true);
    app.type_text("label:Draft", "a").unwrap();
    app.wait_for("text:/press a/").unwrap();
    app.wait_for("text:/select 1-1/").unwrap();
    // Where the caret is: as tall as its line, and in the page too.
    app.wait_for("text:/caret true true/").unwrap();
    app.compose("label:Draft", "ni").unwrap();
    app.wait_for("text:/compose true ni/").unwrap();
}

/// A text area with the look and one without.
#[component]
fn Looks() -> impl IntoElement {
    view()
        .w(px(300.0))
        .gap(px(8.0))
        .child(textarea().accessibility_label("Framed"))
        .child(
            textarea()
                .variant(InputVariant::Unstyled)
                .accessibility_label("Bare"),
        )
}

/// Unstyled, it has no frame and is one line tall until its text grows it.
#[test]
fn an_unstyled_textarea_draws_no_frame_and_starts_at_one_line() {
    let (mut app, styles) = common::start_styled::<Looks>(true);
    assert_eq!(common::size(&app, "label:Framed"), (300.0, 64.0));
    assert_eq!(common::size(&app, "label:Bare"), (300.0, 20.0));
    let bare = app.screen().id("label:Bare").unwrap();
    let bare = styles.lock().unwrap().get(&bare).cloned();
    assert!(bare.is_none_or(|s| s.border_radius.0 == 0.0));
    assert_eq!(common::fill(&app, "label:Bare"), None);
    app.type_text("label:Bare", "one\ntwo").unwrap();
    assert_eq!(common::size(&app, "label:Bare"), (300.0, 40.0));
}

/// Two of them: one as it is, one with `ring-inset` in its class (which
/// draws its focus ring inside its edge).
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(textarea().accessibility_label("Outside"))
        .child(
            textarea()
                .accessibility_label("Inside")
                .app_class(Some("ring-inset".into())),
        )
}

#[test]
fn a_ring_inset_class_draws_the_ring_within_the_edge() {
    let (mut app, styles) = common::start_styled::<FocusRings>(true);
    common::assert_rings_outside_then_inside(&mut app, &styles, |app, name| {
        app.screen().id(&format!("label:{name}")).unwrap()
    });
}

/// A text area made without `value`, given one later (`Load`).
#[component]
fn LateValue() -> impl IntoElement {
    let loaded = signal(None::<SharedString>);
    view()
        .child(
            textarea()
                .value(move || loaded.get())
                .accessibility_label("Late"),
        )
        .child(
            nsh_longbridge::button()
                .on_press(move |_: &_| loaded.set(Some("Notes".into())))
                .child("Load"),
        )
}

/// Whether a text area is controlled is read when it is made, as an
/// `Input`'s: debug builds warn of a `value` given later.
#[test]
fn a_value_given_later_is_warned_about() {
    common::warnings();
    let mut app = common::start::<LateValue>(true);
    assert!(!common::warned(
        "a `Textarea`'s `value` went from unset to set"
    ));
    app.press("text:Load").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(common::warned(
        "a `Textarea`'s `value` went from unset to set"
    ));
}
