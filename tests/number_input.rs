//! `NumberInput` in a headless engine: what it forwards from `nsh/base`
//! (typing, the buttons and keys stepping to the bounds, a controlled and
//! an uncontrolled value, submit, focus and blur, the `spinbutton` role),
//! and what the library adds: the field look's sizes, the steppers'
//! squares and column, their hover and dimming, `invalid`, `disabled` and
//! `readonly`, a `Field`'s state and label, the ref's `focus()`, a ring
//! drawn inside with `ring-inset`, and a scope's token reaching its look.

mod common;

use nsh_core::{NodeId, prelude::*};
use nsh_longbridge::{
    NumberInput, NumberInputApi, ScopeTokens, Size,
    components::number_input::NUMBER_INPUT_ICON_FOREGROUND,
    field, field_label,
    foundation::field::{INPUT_BORDER, INPUT_BORDER_INVALID},
    number_input, theme_scope,
};
use nsh_testing::Headless;

/// `5`, `none`.
fn show(value: Option<f64>) -> String {
    value.map_or_else(|| "none".to_owned(), |v| format!("{v}"))
}

/// A controlled input from 1 to 10 that reports its value, its submits and
/// its focus; an uncontrolled one; a disabled, a read-only and an invalid
/// one; one with its controls at the end.
#[component]
fn Inputs() -> impl IntoElement {
    let quantity = signal(Some(5.0));
    let events = signal(Vec::<String>::new());
    let log = move |e: String| events.update(|all| all.push(e));
    view()
        .flex_col()
        .gap(px(8.0))
        .child(
            number_input()
                .test_id("quantity")
                .value(move || quantity.get())
                .min(1.0)
                .max(10.0)
                .on_change(move |v: &Option<f64>| {
                    quantity.set(*v);
                    log(format!("change {}", show(*v)));
                })
                .on_submit(move |v: &Option<f64>| log(format!("submit {}", show(*v))))
                .on_focus(move || log("focus".into()))
                .on_blur(move || log("blur".into()))
                .accessibility_label("Quantity"),
        )
        .child(
            number_input()
                .test_id("own")
                .default_value(0.5)
                .step(0.25)
                .accessibility_label("Own"),
        )
        .child(
            number_input()
                .test_id("disabled")
                .disabled(true)
                .default_value(3.0)
                .accessibility_label("Disabled"),
        )
        .child(
            number_input()
                .test_id("readonly")
                .readonly(true)
                .default_value(3.0)
                .accessibility_label("Readonly"),
        )
        .child(
            number_input()
                .test_id("invalid")
                .invalid(true)
                .default_value(3.0)
                .accessibility_label("Invalid"),
        )
        .child(
            number_input()
                .test_id("right")
                .controls_right(true)
                .default_value(7.0)
                .accessibility_label("Right"),
        )
        .child(text(move || format!("Value {}", show(quantity.get()))))
        .child(text(move || format!("Events {}", events.get().join(", "))))
}

/// What the field named `label` shows.
fn field_text(app: &Headless, label: &str) -> String {
    app.screen()
        .input_text(&format!("label:{label}"))
        .unwrap()
        .expect("the field")
        .to_owned()
}

/// The views directly in the root of the input whose test id is `id`, left
/// to right.
fn parts(app: &Headless, id: &str) -> Vec<NodeId> {
    let root = app.screen().id(&format!("id:{id}")).unwrap();
    let nodes = app.screen().layout_nodes();
    let mut row: Vec<_> = nodes.iter().filter(|n| n.parent == root).collect();
    row.sort_by(|a, b| a.bounds.origin.x.0.total_cmp(&b.bounds.origin.x.0));
    row.iter().map(|n| n.id).collect()
}

/// The decrement and increment buttons of the input `id` (in the default
/// layout, its first and last parts; with `controlsRight`, the column's
/// lower and upper button).
fn buttons(app: &Headless, id: &str, right: bool) -> (NodeId, NodeId) {
    let row = parts(app, id);
    if !right {
        return (row[0], *row.last().unwrap());
    }
    let column = *row.last().unwrap();
    let nodes = app.screen().layout_nodes();
    let mut pair: Vec<_> = nodes.iter().filter(|n| n.parent == column).collect();
    pair.sort_by(|a, b| a.bounds.origin.y.0.total_cmp(&b.bounds.origin.y.0));
    (pair[1].id, pair[0].id)
}

fn view_of(id: NodeId) -> String {
    format!("view:{id}")
}

#[test]
fn the_field_is_a_spinbutton_that_reports_what_is_typed_and_submitted() {
    let mut app = common::start::<Inputs>(true);
    assert_eq!(app.screen().count("role:spinbutton").unwrap(), 6);
    assert_eq!(field_text(&app, "Quantity"), "5");
    app.clear("label:Quantity").unwrap();
    app.type_text("label:Quantity", "8").unwrap();
    app.wait_for("text:Value 8").unwrap();
    app.submit("label:Quantity").unwrap();
    app.wait_for("text:/submit 8/").unwrap();
    assert!(app.shows("Events focus, change none, change 8, submit 8, blur"));
}

#[test]
fn the_buttons_step_to_the_bounds_and_leave_the_focus_where_it_was() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "quantity", false);
    app.press(&view_of(more)).unwrap();
    app.wait_for("text:Value 6").unwrap();
    app.press(&view_of(less)).unwrap();
    app.press(&view_of(less)).unwrap();
    app.wait_for("text:Value 4").unwrap();
    // Never focused: the buttons do not take the focus.
    assert!(app.shows("Events change 6, change 5, change 4"));
    for _ in 0..3 {
        app.press(&view_of(less)).unwrap();
    }
    app.wait_for("text:Value 1").unwrap();
    // At `min` a step down does nothing: the button takes no presses.
    assert_eq!(app.screen().press_target(&view_of(less)).unwrap(), None);
    assert!(app.screen().press_target(&view_of(more)).unwrap().is_some());
}

#[test]
fn the_keys_step_the_focused_field() {
    let mut app = common::start::<Inputs>(true);
    app.type_text("label:Quantity", "").unwrap();
    app.press_key("up").unwrap();
    app.wait_for("text:Value 6").unwrap();
    app.press_key("down").unwrap();
    app.press_key("down").unwrap();
    app.wait_for("text:Value 4").unwrap();
    app.press_key("pageup").unwrap();
    // Ten steps up stop at `max`.
    app.wait_for("text:Value 10").unwrap();
    assert_eq!(field_text(&app, "Quantity"), "10");
}

#[test]
fn an_uncontrolled_input_keeps_its_own_value_with_the_steps_decimals() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "own", false);
    app.press(&view_of(more)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Own"), "0.75");
    app.press(&view_of(less)).unwrap();
    app.press(&view_of(less)).unwrap();
    app.press(&view_of(less)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    // The step's decimals, as `nsh/base` keeps them.
    assert_eq!(field_text(&app, "Own"), "0.00");
}

#[test]
fn controls_on_the_right_are_a_column_that_steps_the_same() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "right", true);
    let field = common::bounds(&app, "label:Right");
    let up = common::bounds(&app, &view_of(more));
    let down = common::bounds(&app, &view_of(less));
    // After the number, the increment over the decrement, each half as
    // tall as the field's buttons (32 − 8 = 24).
    assert!(up.origin.x.0 >= field.origin.x.0 + field.size.width.0 - 1.0);
    assert!(up.origin.y.0 < down.origin.y.0);
    assert_eq!(up.size.height.0, 12.0);
    assert_eq!(down.size.height.0, 12.0);
    assert_eq!(up.size.width.0, 18.0);
    app.press(&view_of(more)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Right"), "8");
    app.press(&view_of(less)).unwrap();
    app.press(&view_of(less)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Right"), "6");
}

#[test]
fn a_disabled_input_takes_nothing_and_dims_once() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "disabled", false);
    assert_eq!(app.screen().press_target(&view_of(less)).unwrap(), None);
    assert_eq!(app.screen().press_target(&view_of(more)).unwrap(), None);
    let root = app.screen().view_style("id:disabled").unwrap().unwrap();
    assert_eq!(root.opacity, 0.5);
    // The buttons are not dimmed again inside the dimmed field.
    let button = app.screen().view_style(&view_of(more)).unwrap().unwrap();
    assert_eq!(button.effective_opacity, 0.5);
    app.type_text("label:Disabled", "9").unwrap_or(());
    assert_eq!(field_text(&app, "Disabled"), "3");
}

#[test]
fn a_readonly_input_dims_its_buttons_and_keeps_its_value() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "readonly", false);
    assert_eq!(app.screen().press_target(&view_of(less)).unwrap(), None);
    assert_eq!(app.screen().press_target(&view_of(more)).unwrap(), None);
    // The field as at rest, the buttons that do nothing dimmed.
    let root = app.screen().view_style("id:readonly").unwrap().unwrap();
    assert_eq!(root.opacity, 1.0);
    let button = app.screen().view_style(&view_of(more)).unwrap().unwrap();
    assert_eq!(button.opacity, 0.5);
    // Tab reaches it (Quantity, Own, then past the disabled one); Up does
    // nothing there.
    for _ in 0..3 {
        common::tab(&mut app);
    }
    app.press_key("up").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Readonly"), "3");
}

#[test]
fn a_button_at_a_bound_dims_and_the_others_do_not() {
    let mut app = common::start::<Inputs>(true);
    let (less, more) = buttons(&app, "quantity", false);
    let opacity = |app: &Headless, id| {
        app.screen()
            .view_style(&view_of(id))
            .unwrap()
            .unwrap()
            .opacity
    };
    assert_eq!((opacity(&app, less), opacity(&app, more)), (1.0, 1.0));
    app.type_text("label:Quantity", "").unwrap();
    app.press_key("pagedown").unwrap();
    app.wait_for("text:Value 1").unwrap();
    assert_eq!((opacity(&app, less), opacity(&app, more)), (0.5, 1.0));
}

#[test]
fn a_button_under_the_pointer_takes_the_ghost_hover_unless_disabled() {
    let mut app = common::start::<Inputs>(true);
    let hover = common::light(nsh_longbridge::components::button::BUTTON_GHOST_HOVER);
    let (_, more) = buttons(&app, "quantity", false);
    assert_eq!(common::fill(&app, &view_of(more)), None);
    app.hover(&view_of(more)).unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, &view_of(more)), hover);
    let (_, locked) = buttons(&app, "readonly", false);
    app.hover(&view_of(locked)).unwrap();
    app.run_for(std::time::Duration::from_millis(300)).unwrap();
    assert_eq!(common::fill(&app, &view_of(locked)), None);
}

#[test]
fn an_invalid_input_draws_the_destructive_edge() {
    let (app, styles) = common::start_styled::<Inputs>(true);
    let edge = |id: &str| {
        let node = app.screen().id(&format!("id:{id}")).unwrap();
        Some(common::style(&app, &styles, &view_of(node)).borders.colors[0].0)
    };
    assert_eq!(edge("invalid"), common::light(INPUT_BORDER_INVALID));
    assert_eq!(edge("own"), common::light(INPUT_BORDER));
}

/// One input of each size, on a desktop or a phone.
#[component]
fn Sizes() -> impl IntoElement {
    let sizes = [
        (Size::Xs, "Xs"),
        (Size::Sm, "Sm"),
        (Size::Md, "Md"),
        (Size::Lg, "Lg"),
    ];
    view().children(sizes.map(|(size, name)| {
        number_input()
            .test_id(name)
            .size(size)
            .default_value(1.0)
            .accessibility_label(name)
    }))
}

#[test]
fn sizes_follow_input_and_the_buttons_are_squares_inset_by_four() {
    for (desktop, heights) in [
        (true, [24.0, 28.0, 32.0, 36.0]),
        (false, [32.0, 36.0, 40.0, 48.0]),
    ] {
        let app = common::start::<Sizes>(desktop);
        for (name, height) in ["Xs", "Sm", "Md", "Lg"].iter().zip(heights) {
            let root = common::bounds(&app, &format!("id:{name}"));
            assert_eq!(root.size.height.0, height, "{name} desktop:{desktop}");
            let (less, more) = buttons(&app, name, false);
            let minus = common::bounds(&app, &view_of(less));
            let plus = common::bounds(&app, &view_of(more));
            assert_eq!(minus.size.width.0, height - 8.0, "{name}");
            assert_eq!(minus.size.height.0, height - 8.0, "{name}");
            assert_eq!(minus.origin.x.0 - root.origin.x.0, 4.0, "{name}");
            assert_eq!(
                root.origin.x.0 + root.size.width.0 - plus.origin.x.0 - plus.size.width.0,
                4.0,
                "{name}"
            );
        }
    }
}

/// A number input in a `Field` with a label, the field invalid; one in a
/// disabled field.
#[component]
fn InFields() -> impl IntoElement {
    view()
        .child(
            field()
                .invalid(true)
                .child(field_label().child("Seats"))
                .child(
                    number_input()
                        .test_id("seats")
                        .default_value(2.0)
                        .accessibility_label("Seats"),
                ),
        )
        .child(
            field().disabled(true).child(
                number_input()
                    .test_id("locked")
                    .default_value(2.0)
                    .accessibility_label("Locked"),
            ),
        )
}

#[test]
fn a_field_hands_it_its_state_and_its_label_focuses_it() {
    let (mut app, styles) = common::start_styled::<InFields>(true);
    let edge = common::style(&app, &styles, "id:seats").borders.colors[0].0;
    assert_eq!(Some(edge), common::light(INPUT_BORDER_INVALID));
    let locked = app.screen().view_style("id:locked").unwrap().unwrap();
    assert_eq!(locked.opacity, 0.5);
    // The label's press focuses the field: its keys step it.
    app.press("text:Seats").unwrap();
    app.press_key("up").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Seats"), "3");
}

/// An input whose ref a button focuses.
#[component]
fn WithRef() -> impl IntoElement {
    let r = component_ref::<NumberInput>();
    view()
        .child(
            number_input()
                .component_ref(&r)
                .default_value(1.0)
                .accessibility_label("Count"),
        )
        .child(
            view()
                .on_press(move || {
                    if let Some(api) = r.api::<NumberInputApi>() {
                        api.focus();
                    }
                })
                .child(text("Focus")),
        )
}

#[test]
fn the_ref_focuses_the_field() {
    let mut app = common::start::<WithRef>(true);
    app.press("text:Focus").unwrap();
    app.press_key("up").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Count"), "2");
}

/// Two inputs: one as it is, one with `ring-inset` in its class.
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(number_input().accessibility_label("Outside"))
        .child(
            number_input()
                .accessibility_label("Inside")
                .app_class(Some("ring-inset".into())),
        )
}

#[test]
fn a_ring_inset_class_draws_the_ring_within_the_edge() {
    let (mut app, styles) = common::start_styled::<FocusRings>(true);
    // The row around the field draws the look.
    common::assert_rings_outside_then_inside(&mut app, &styles, |app, name| {
        common::parent_of(app, &format!("label:{name}"))
    });
}

/// One input inside a scope that colors fields' edges, one outside.
#[component]
fn Scoped() -> impl IntoElement {
    view()
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("input-background", "#2563eb"))
                .child(number_input().test_id("in").accessibility_label("In")),
        )
        .child(number_input().test_id("out").accessibility_label("Out"))
}

#[test]
fn a_scopes_field_tokens_reach_it() {
    let app = common::start::<Scoped>(true);
    let blue = Some(0x2563ebff);
    assert_eq!(common::fill(&app, "id:in"), blue);
    assert_ne!(common::fill(&app, "id:out"), blue);
}

/// One input as it is, one whose increment button's class colors its text.
#[component]
fn Recolored() -> impl IntoElement {
    view()
        .child(number_input().test_id("plain").accessibility_label("Plain"))
        .child(
            number_input()
                .test_id("blue")
                .increment_button_class("text-[#2563eb]")
                .accessibility_label("Blue"),
        )
}

/// The drawing inside the button `button`: its icon.
fn icon_in(app: &Headless, button: NodeId) -> NodeId {
    let nodes = app.screen().layout_nodes();
    nodes.iter().find(|n| n.parent == button).unwrap().id
}

#[test]
fn the_icons_take_their_buttons_text_color_which_a_class_changes() {
    let (app, strokes) = common::start_dark::<Recolored>();
    let muted = common::dark(NUMBER_INPUT_ICON_FOREGROUND);
    let (less, more) = buttons(&app, "plain", false);
    for button in [less, more] {
        let icon = view_of(icon_in(&app, button));
        assert_eq!(common::stroke(&app, &strokes, &icon), muted);
    }
    let (less, more) = buttons(&app, "blue", false);
    let plus = view_of(icon_in(&app, more));
    assert_eq!(common::stroke(&app, &strokes, &plus).0, 0x2563ebff);
    let minus = view_of(icon_in(&app, less));
    assert_eq!(common::stroke(&app, &strokes, &minus), muted);
}

/// Inputs under `number-input-controls` 1: one leaving `controlsRight`
/// out, one saying `false`.
#[component]
fn HostControls() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("number-input-controls", "1"))
        .child(
            number_input()
                .test_id("host")
                .default_value(7.0)
                .accessibility_label("Host"),
        )
        .child(
            number_input()
                .test_id("ends")
                .controls_right(false)
                .default_value(7.0)
                .accessibility_label("Ends"),
        )
}

#[test]
fn controls_right_left_out_follows_number_input_controls() {
    let mut app = common::start::<HostControls>(true);
    // A column after the field, the increment over the decrement.
    let (less, more) = buttons(&app, "host", true);
    let field = common::bounds(&app, "label:Host");
    let up = common::bounds(&app, &view_of(more));
    let down = common::bounds(&app, &view_of(less));
    assert!(up.origin.x.0 >= field.origin.x.0 + field.size.width.0 - 1.0);
    assert!(up.origin.y.0 < down.origin.y.0);
    assert_eq!(up.size.height.0, 12.0);
    app.press(&view_of(more)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(field_text(&app, "Host"), "8");
    // `controlsRight` given wins: a minus at the start, a plus at the end.
    let (less, more) = buttons(&app, "ends", false);
    let field = common::bounds(&app, "label:Ends");
    assert!(common::bounds(&app, &view_of(less)).origin.x.0 < field.origin.x.0);
    assert!(
        common::bounds(&app, &view_of(more)).origin.x.0
            >= field.origin.x.0 + field.size.width.0 - 1.0
    );
}

/// The forms `docs/api-design.md` "Exceptions" gives for `controls_right`
/// now that it is optional: a value, a closure over a `bool` handle, an
/// optional handle. A compile check; the layouts are tested above.
#[allow(dead_code)]
fn controls_right_takes_the_migrations_forms(on: Signal<bool>, chosen: Signal<Option<bool>>) {
    let _ = number_input().controls_right(true);
    let _ = number_input().controls_right(move || on.get());
    let _ = number_input().controls_right(chosen);
}
