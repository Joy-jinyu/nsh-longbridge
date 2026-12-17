//! `Dialog` in a headless engine: its trigger, the overlay, Escape, the
//! "×" and `DialogClose` close it with their reasons; it is a `dialog` named
//! by its title and described by its description; a scope around it
//! reaches its panel; Escape closes a popover inside it before it; the
//! panel's width and its layout on narrow and wide windows; a controlled
//! dialog waits for its app; `dialog-animate: 0`; pressed open (from Rust
//! and TSX), the panel grows out of the point pressed; on its way out its
//! buttons take no keys and Escape is not another cancel; a drag between
//! the overlay and the panel closes nothing; a press dragged off the
//! trigger leaves no point to grow from; a held "×" shows the press; a
//! long panel stays in the window's room and its body scrolls; one Escape
//! in a field (an `Input`, a `Textarea`, a `Combobox`) closes the dialog,
//! or only reports it with `closeOnEscape` false, after a list open in it;
//! opened by the app, the panel grows out of `pressPosition`, zooms in
//! place without one, and its trigger's openings never use it;
//! `dialog-presentation`: the centered panel by default, a bottom sheet
//! docked full width with `sheet-radius` corners inside the safe area,
//! `Auto` by platform and size class, the grabber and the swipe only as a
//! bottom sheet, its footer by `sheet-footer-layout`.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, light, start};
use nsh_core::element::scroll;
use nsh_core::platform::Os;
use nsh_core::{
    MountItem, NodeId, TransformKind, ViewStyle,
    animation::{AnimationOp, AnimationProp, Output},
    prelude::*,
    tailwind::state,
};
use nsh_longbridge::{
    ButtonVariant, DialogEvent, DialogPlacement, PressEvent, ScopeTokens, ThemeAppearance, button,
    components::dialog::DIALOG, dialog, dialog_close, dialog_content, dialog_description,
    dialog_footer, dialog_header, dialog_title, input, popover, theme_scope,
};
use nsh_longbridge::{SelectItem, combobox, select, textarea};
use nsh_testing::{Headless, TouchAction, TouchPointer};

/// A dialog opened by its trigger, writing down its events.
#[component]
fn Basic() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            dialog()
                .trigger(
                    button()
                        .variant(ButtonVariant::Outline)
                        .child("Edit profile"),
                )
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(open, reason) = e {
                        let entry = format!("change:{open}:{reason:?}");
                        log.update(|l| l.push(entry));
                    }
                })
                .on_open(move || log.update(|l| l.push("open".into())))
                .on_close(move || log.update(|l| l.push("close".into())))
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .child(
                    dialog_content()
                        .child(
                            dialog_header()
                                .test_id("header")
                                .child(dialog_title().test_id("title").child("Edit profile"))
                                .child(
                                    dialog_description()
                                        .child("Make changes to your profile here."),
                                ),
                        )
                        .child(
                            dialog_footer()
                                .child(dialog_close().child("Cancel"))
                                .child(button().child("Save changes")),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// Presses the overlay near the window's top left corner: the view as
/// large as the window there that hears presses.
fn press_overlay(app: &mut Headless) {
    let candidates: Vec<String> = app
        .screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.bounds.size.width.0 == 800.0 && n.bounds.size.height.0 == 600.0)
        .map(|n| format!("view:{}", n.id))
        .collect();
    for candidate in candidates.iter().rev() {
        if app.press_at(candidate, point(px(10.0), px(10.0))).is_ok() {
            return;
        }
    }
    panic!("no overlay to press among {candidates:?}");
}

/// The panel: the view around its header (`id:header`).
fn panel(app: &Headless) -> nsh_core::geometry::Bounds<Points> {
    let header = app.screen().id("id:header").unwrap();
    let nodes = app.screen().layout_nodes();
    let parent = nodes.iter().find(|n| n.id == header).unwrap().parent;
    nodes.iter().find(|n| n.id == parent).unwrap().bounds
}

/// The panel's view, as a selector.
fn panel_selector(app: &Headless) -> String {
    let header = app.screen().id("id:header").unwrap();
    let nodes = app.screen().layout_nodes();
    format!(
        "view:{}",
        nodes.iter().find(|n| n.id == header).unwrap().parent
    )
}

fn open(app: &mut Headless) {
    app.press("role:button[Edit profile]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Make changes to your profile here."));
}

fn gone(app: &mut Headless) {
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Make changes to your profile here."));
}

#[test]
fn the_trigger_opens_it_and_escape_closes_it() {
    let mut app = start::<Basic>(true);
    assert!(!app.shows("Make changes to your profile here."));
    open(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open")
        .unwrap();
    app.press_key("Escape").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:Cancel,close")
        .unwrap();
}

#[test]
fn dialog_close_closes_it_as_a_choice() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    app.press("role:button[Cancel]").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Select,close")
        .unwrap();
}

#[test]
fn the_close_button_cancels() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    app.press("role:button[Close]").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:Cancel,close")
        .unwrap();
}

#[test]
fn a_press_on_the_overlay_closes_it() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    press_overlay(&mut app);
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:BackdropPress,close")
        .unwrap();
}

/// The overlay closes on a press, down and up on it: a drag from the
/// overlay into the panel, or from the panel (a selection in a field) out
/// onto the overlay, closes nothing; nor is it a close attempt.
#[test]
fn a_drag_between_the_overlay_and_the_panel_closes_nothing() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let header = bounds(&app, "id:header");
    // The window-sized view that takes presses itself.
    let screen = app.screen();
    let overlay = screen
        .layout_nodes()
        .iter()
        .filter(|n| n.bounds.size.width.0 == 800.0 && n.bounds.size.height.0 == 600.0)
        .find(|n| screen.press_target(&format!("view:{}", n.id)) == Ok(Some(n.id)))
        .map(|n| format!("view:{}", n.id))
        .expect("the overlay");
    // From the overlay's top left corner into the panel's header, and from
    // the header out to that corner.
    let into_panel = point(header.origin.x + px(4.0), header.origin.y + px(4.0));
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: overlay,
                position: Some(point(px(10.0), px(10.0))),
            },
            TouchAction::Move {
                position: into_panel,
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    app.touch(&[TouchPointer::new(
        2,
        vec![
            TouchAction::Down {
                target: "id:header".into(),
                position: Some(point(px(4.0), px(4.0))),
            },
            TouchAction::Move {
                // In the header's points: the window's (10, 10).
                position: point(px(10.0) - header.origin.x, px(10.0) - header.origin.y),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Make changes to your profile here."));
    app.wait_for("text:log:change:true:TriggerPress,open")
        .unwrap();
    // A press on it, down and up there, closes it.
    press_overlay(&mut app);
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:BackdropPress,close")
        .unwrap();
}

#[test]
fn screen_readers_get_a_named_described_dialog() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let screen = app.screen();
    assert!(
        screen.matches("role:dialog[Edit profile]").unwrap(),
        "named by its title"
    );
    assert!(screen.matches("role:header[Edit profile]").unwrap());
    assert!(
        screen
            .accessibility_described_by("role:dialog[Edit profile]")
            .unwrap()
            .is_some(),
        "described by its description"
    );
    let trigger = screen
        .accessibility_state("role:button[Edit profile]")
        .unwrap();
    assert_eq!(trigger.expanded, Some(true));
}

/// The panel is centered, `dialog-max-width` (512) wide on an 800 wide
/// window, with the `dialog` fill; the "×" is 16 square.
#[test]
fn the_panel_is_centered_and_512_wide() {
    let mut app = start::<Basic>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.size.width.0, 512.0, "{panel:?}");
    assert!(
        (panel.origin.x.0 - 144.0).abs() < 0.5,
        "centered: {panel:?}"
    );
    let middle = panel.origin.y.0 + panel.size.height.0 / 2.0;
    assert!((middle - 300.0).abs() < 1.0, "centered: {panel:?}");
    assert_eq!(common::fill(&app, &panel_selector(&app)), light(DIALOG));
    let close = bounds(&app, "role:button[Close]");
    assert_eq!((close.size.width.0, close.size.height.0), (16.0, 16.0));
    // On the content's edge, `dialog-padding` (24) inside the panel's edge
    // (1), and centered on the title's 18 point line: 1 down more.
    assert_eq!(close.origin.y.0 - panel.origin.y.0, 26.0);
    assert_eq!(
        panel.origin.x.0 + panel.size.width.0 - (close.origin.x.0 + 16.0),
        25.0
    );
}

/// A dialog in a dark scope that changes `dialog`: the scope reaches the
/// panel drawn in the modal.
#[component]
fn Scoped() -> impl IntoElement {
    view().items_start().child(
        theme_scope()
            .tokens(ScopeTokens::new().set("dialog", "#2563eb"))
            .appearance(ThemeAppearance::Dark)
            .child(
                dialog().default_open(true).child(
                    dialog_content().child(
                        dialog_header()
                            .test_id("header")
                            .child(dialog_title().child("Scoped")),
                    ),
                ),
            ),
    )
}

#[test]
fn a_scope_around_the_dialog_reaches_its_panel() {
    let mut app = start::<Scoped>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Scoped"));
    let blue = nsh_core::Color::parse("#2563eb").unwrap().0;
    assert_eq!(common::fill(&app, &panel_selector(&app)), Some(blue));
}

/// A popover inside an open dialog.
#[component]
fn Nested() -> impl IntoElement {
    view().child(
        dialog().default_open(true).child(
            dialog_content().child(dialog_title().child("Outer")).child(
                view().self_start().child(
                    popover()
                        .trigger(button().child("More"))
                        .child(text("Inner panel")),
                ),
            ),
        ),
    )
}

/// Escape goes to the topmost layer: the popover first, then the dialog.
#[test]
fn escape_closes_a_popover_in_the_dialog_first() {
    let mut app = start::<Nested>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("role:button[More]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Inner panel"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Inner panel"), "the popover closed");
    assert!(app.shows("Outer"), "the dialog stays");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Outer"), "the second Escape closes the dialog");
}

/// `C` on a window `width` × 700 of a Mac or an iPhone.
fn start_at<C: Component<Props = ()>>(width: f32, desktop: bool) -> Headless {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(width), px(700.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop {
        nsh_core::platform::Os::MacOs
    } else {
        nsh_core::platform::Os::Ios
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// Narrower than 640 (a phone): the panel keeps 16 from the window's sides,
/// the header is centered and the footer a column, its first button at the
/// bottom and each as wide as the panel.
#[test]
fn a_narrow_window_stacks_the_footer() {
    let mut app = start_at::<Basic>(390.0, false);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.origin.x.0, 16.0, "{panel:?}");
    assert_eq!(panel.size.width.0, 390.0 - 32.0);
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert!(cancel.origin.y > save.origin.y, "Cancel below Save");
    // Full width inside the padding (24) and the edge (1).
    assert_eq!(cancel.size.width.0, panel.size.width.0 - 50.0);
    // Its header is centered.
    let title = bounds(&app, "id:title");
    let middle = title.origin.x.0 + title.size.width.0 / 2.0;
    assert!((middle - 195.0).abs() < 0.5, "centered: {title:?}");
}

#[test]
fn a_wide_window_puts_the_footer_in_a_row_at_the_end() {
    let mut app = start_at::<Basic>(800.0, true);
    open(&mut app);
    let panel = panel(&app);
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert_eq!(cancel.origin.y, save.origin.y, "one row");
    assert!(cancel.origin.x < save.origin.x, "in order");
    let end = panel.origin.x.0 + panel.size.width.0 - 25.0;
    assert!(
        (save.origin.x.0 + save.size.width.0 - end).abs() < 0.5,
        "at the end"
    );
}

/// A controlled dialog whose app keeps it open on the first request.
#[component]
fn Controlled() -> impl IntoElement {
    let open = signal(true);
    let declined = signal(false);
    view()
        .child(text(move || format!("open:{}", open.get())))
        .child(
            dialog()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(next, _) = e {
                        if !*next && !declined.get_untracked() {
                            declined.set(true);
                        } else {
                            open.set(*next);
                        }
                    }
                })
                .child(dialog_content().child(dialog_title().child("Kept"))),
        )
}

/// The app owns `open`: a request it declines leaves the dialog open; the
/// next, followed, closes it.
#[test]
fn a_controlled_dialog_waits_for_the_app() {
    let mut app = start::<Controlled>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Kept"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Kept"), "declined: still open");
    // A headless step settles the app, its exit included.
    app.press_key("Escape").unwrap();
    assert!(!app.shows("Kept"));
    app.wait_for("text:open:false").unwrap();
}

/// `dialog-animate: 0` shows and removes it in one frame.
#[component]
fn Still() -> impl IntoElement {
    let open = signal(true);
    theme_scope()
        .tokens(ScopeTokens::new().set("dialog-animate", 0))
        .child(
            text("page")
                .test_id("page")
                .on_press(move || open.set(false)),
        )
        .child(
            dialog()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                })
                .child(dialog_content().child(dialog_title().child("Still"))),
        )
}

#[test]
fn without_motion_it_goes_at_once() {
    let mut app = start::<Still>(true);
    app.run_for(Duration::from_millis(16)).unwrap();
    assert!(app.shows("Still"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(16)).unwrap();
    assert!(!app.shows("Still"));
}

/// From TSX, a library `Button` as the trigger (it takes the press before
/// the trigger slot's view) opens it; its `DialogClose` closes it.
#[test]
fn from_tsx_a_button_trigger_opens_it() {
    let mut app = common::start_tsx("tests/tsx/dialog.tsx", true);
    for _ in 0..2 {
        open(&mut app);
        app.press("role:button[Cancel]").unwrap();
        gone(&mut app);
    }
}

/// From TSX the content is made a commit after the dialog: each opening,
/// the first included, the dialog is named by its title and its first
/// control has the focus (Return presses its `DialogClose`).
#[test]
fn from_tsx_it_opens_named_with_its_first_control_focused() {
    let mut app = common::start_tsx("tests/tsx/dialog.tsx", true);
    for _ in 0..2 {
        open(&mut app);
        assert!(
            app.screen().matches("role:dialog[Profile]").unwrap(),
            "named by its title"
        );
        app.press_key("Enter").unwrap();
        gone(&mut app);
    }
}

/// What the commits said about the animation graph: each view's last
/// style and bindings, and each interpolation's outputs.
#[derive(Default)]
struct Graph {
    styles: HashMap<NodeId, ViewStyle>,
    bindings: HashMap<NodeId, Vec<(AnimationProp, nsh_core::animation::NodeId)>>,
    outputs: HashMap<nsh_core::animation::NodeId, Vec<f32>>,
}

impl Graph {
    /// The outputs of the interpolations bound to `view`'s transform
    /// entries of `kind`.
    fn transform(&self, view: NodeId, kind: TransformKind) -> Vec<Vec<f32>> {
        let ops = self.styles[&view].transform;
        self.bindings
            .get(&view)
            .into_iter()
            .flatten()
            .filter_map(|(prop, node)| match prop {
                AnimationProp::Transform(n) if ops.ops()[*n as usize].kind == kind => {
                    self.outputs.get(node).cloned()
                }
                _ => None,
            })
            .collect()
    }
}

fn watch_graph(app: &mut Headless) -> Arc<Mutex<Graph>> {
    let graph = Arc::new(Mutex::new(Graph::default()));
    let seen = graph.clone();
    app.observe(move |_, batch| {
        let mut g = seen.lock().unwrap();
        for item in &batch.items {
            match item {
                MountItem::ViewStyle { id, style } => {
                    g.styles.insert(*id, (**style).clone());
                }
                MountItem::AnimationBindings { id, bindings } => {
                    g.bindings.insert(*id, bindings.clone());
                }
                MountItem::Animation(AnimationOp::CreateInterpolate {
                    node,
                    output: Output::Numbers(numbers),
                    ..
                }) => {
                    g.outputs.insert(*node, numbers.clone());
                }
                _ => {}
            }
        }
    });
    graph
}

/// Pressed open, the panel's center starts at the point pressed (in an
/// 800 × 600 window whose middle is its place) at
/// `dialog-from-press-scale` (0.2), and moves to its place as it grows.
#[test]
fn pressed_open_it_grows_out_of_the_point_pressed() {
    grows_out_of_the_point_pressed(start::<Basic>(true));
}

/// From TSX, with a library `Button` as the trigger, the panel grows out
/// of the point pressed too: the trigger slot hears the pointer go down on
/// the `Button` as it does on a plain view.
#[test]
fn from_tsx_pressed_open_it_grows_out_of_the_point_pressed() {
    grows_out_of_the_point_pressed(common::start_tsx("tests/tsx/dialog.tsx", true));
}

/// Presses `app`'s "Edit profile" trigger off its center and checks that
/// the panel grows out of that point.
fn grows_out_of_the_point_pressed(mut app: Headless) {
    let graph = watch_graph(&mut app);
    let trigger = bounds(&app, "role:button[Edit profile]");
    // Toward its end, off its center.
    let at = point(px(trigger.size.width.0 - 6.0), px(5.0));
    app.press_at("role:button[Edit profile]", at).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    let dx = trigger.origin.x.0 + at.x.0 - 400.0;
    let dy = trigger.origin.y.0 + at.y.0 - 300.0;
    assert_eq!(
        g.transform(panel, TransformKind::TranslateX),
        [vec![dx, 0.0]]
    );
    assert_eq!(
        g.transform(panel, TransformKind::TranslateY),
        [vec![dy, 0.0]]
    );
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.2, 1.0]]);
    // Moved before it is scaled: the move is in the window's points.
    let kinds: Vec<_> = g.styles[&panel]
        .transform
        .ops()
        .iter()
        .map(|op| op.kind)
        .collect();
    let at = |kind| kinds.iter().position(|k| *k == kind).unwrap();
    assert!(
        at(TransformKind::TranslateX) < at(TransformKind::Scale),
        "{kinds:?}"
    );
}

/// Opened from the keyboard, or with `dialog-from-press: 0`, it zooms from
/// 95% in place.
#[test]
fn opened_from_the_keyboard_it_zooms_in_place() {
    let mut app = start::<Basic>(true);
    let graph = watch_graph(&mut app);
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Make changes to your profile here."));
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
}

/// A pointer that went down on the trigger and came up off it pressed
/// nothing, and leaves no point: the Return that opens the dialog soon
/// after (within the second a press takes the point in) zooms it from 95%
/// in place, not out of where that pointer went down.
#[test]
fn a_press_dragged_off_the_trigger_leaves_no_point() {
    let mut app = start::<Basic>(true);
    let graph = watch_graph(&mut app);
    app.touch(&[TouchPointer::new(
        1,
        vec![
            TouchAction::Down {
                target: "role:button[Edit profile]".into(),
                position: Some(point(px(6.0), px(5.0))),
            },
            TouchAction::Move {
                position: point(px(400.0), px(300.0)),
            },
            TouchAction::Up,
        ],
    )])
    .unwrap();
    assert!(
        !app.shows("Make changes to your profile here."),
        "released off the trigger: no press"
    );
    // A moment later, within the second: a click focuses no button on
    // macOS, so Tab reaches the trigger, and Return opens it.
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Make changes to your profile here."));
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
}

/// The "×" shows it is held (the pressed state the platform reports): opacity
/// 1 (from `dialog-close-opacity`, 0.7) and sunk to `scale-active-sm` (0.9),
/// a small control's press, which a touch screen, with no hover to light it first, shows too.
#[test]
fn the_close_button_sinks_while_held() {
    let mut app = start::<Basic>(true);
    let graph = watch_graph(&mut app);
    open(&mut app);
    let close = app.screen().id("role:button[Close]").unwrap();
    let look = |app: &Headless| {
        let opacity = app
            .screen()
            .view_style("role:button[Close]")
            .unwrap()
            .unwrap()
            .opacity;
        let g = graph.lock().unwrap();
        let scale = g.styles[&close]
            .transform
            .ops()
            .iter()
            .find(|op| op.kind == TransformKind::Scale)
            .map(|op| op.value);
        (opacity, scale)
    };
    assert_eq!(look(&app), (0.7, None), "at rest");
    app.engine().control().set_states(close, state::PRESSED);
    app.run_for(Duration::from_millis(50)).unwrap();
    let (opacity, scale) = look(&app);
    assert_eq!(opacity, 1.0, "held");
    assert!((scale.unwrap() - 0.9).abs() < 1e-4, "held: {scale:?}");
    app.engine().control().set_states(close, 0);
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(look(&app).0, 0.7, "let go");
}

/// `dialog-from-press: 0`: pressed open, it zooms from 95% in place.
#[component]
fn InPlace() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("dialog-from-press", 0))
        .child(
            dialog().trigger(button().child("Open")).child(
                dialog_content().child(
                    dialog_header()
                        .test_id("header")
                        .child(dialog_title().child("In place")),
                ),
            ),
        )
}

#[test]
fn without_from_press_it_zooms_in_place() {
    let mut app = start::<InPlace>(true);
    let graph = watch_graph(&mut app);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
}

/// A dialog whose panel is at the top, or fills the window (`placement`).
fn placed(placement: DialogPlacement) -> impl IntoElement {
    view().pt(px(300.0)).pl(px(40.0)).items_start().child(
        dialog().trigger(button().child("Edit profile")).child(
            dialog_content().placement(placement).child(
                dialog_header()
                    .test_id("header")
                    .child(dialog_title().child("Search"))
                    .child(dialog_description().child("Make changes to your profile here.")),
            ),
        ),
    )
}

#[component]
fn AtTop() -> impl IntoElement {
    placed(DialogPlacement::Top)
}

#[component]
fn FullScreen() -> impl IntoElement {
    placed(DialogPlacement::FullScreen)
}

/// `placement="top"`: the panel's top is `dialog-top-offset` (96) below
/// the window's top, centered across and `dialog-max-width` wide.
#[test]
fn at_the_top_the_panel_is_96_below_the_windows_top() {
    let mut app = start::<AtTop>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.origin.y.0, 96.0, "{panel:?}");
    assert_eq!(panel.size.width.0, 512.0, "{panel:?}");
    assert!((panel.origin.x.0 - 144.0).abs() < 0.5, "{panel:?}");
}

/// At the top, pressed open, the panel zooms from 95% in place: it does
/// not travel from the press.
#[test]
fn at_the_top_it_zooms_in_place() {
    let mut app = start::<AtTop>(true);
    let graph = watch_graph(&mut app);
    open(&mut app);
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
}

/// `placement="fullScreen"`: the panel is the window's box, with no corners and no
/// border, and it only fades in.
#[test]
fn full_screen_the_panel_fills_the_window() {
    let mut app = start::<FullScreen>(true);
    let graph = watch_graph(&mut app);
    open(&mut app);
    let selector = panel_selector(&app);
    let panel = panel(&app);
    assert_eq!(
        (
            panel.origin.x.0,
            panel.origin.y.0,
            panel.size.width.0,
            panel.size.height.0
        ),
        (0.0, 0.0, 800.0, 600.0)
    );
    let id = app.screen().id(&selector).unwrap();
    let g = graph.lock().unwrap();
    let style = &g.styles[&id];
    assert_eq!(style.border_radius.0, 0.0, "no corners");
    assert_eq!(style.borders.widths.top.0, 0.0, "no border");
    assert!(
        style
            .effects
            .as_ref()
            .is_none_or(|e| e.box_shadows.is_empty()),
        "no shadow"
    );
    assert!(g.transform(id, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(id, TransformKind::Scale), [vec![1.0, 1.0]]);
}

/// A dialog at `placement` whose body (20 buttons, 36 apart: 720 high) is
/// longer than the window, in a `Scroll` with `flex-auto`.
fn long_dialog(placement: DialogPlacement) -> impl IntoElement {
    dialog().default_open(true).child(
        dialog_content()
            .placement(placement)
            .child(
                dialog_header()
                    .test_id("header")
                    .child(dialog_title().child("Shipping address"))
                    .child(dialog_description().child("Make changes to your profile here.")),
            )
            .child(
                scroll()
                    .test_id("body")
                    .flex_auto()
                    .child(view().flex_col().children((0..20).map(|i| {
                        view()
                            .h(px(36.0))
                            .child(button().child(format!("Field {i}")))
                            .into_element()
                    }))),
            )
            .child(
                dialog_footer()
                    .test_id("footer")
                    .child(dialog_close().child("Cancel")),
            ),
    )
}

#[component]
fn Long() -> impl IntoElement {
    long_dialog(DialogPlacement::Center)
}

#[component]
fn LongAtTop() -> impl IntoElement {
    long_dialog(DialogPlacement::Top)
}

fn bottom_of(b: nsh_core::geometry::Bounds<Points>) -> f32 {
    b.origin.y.0 + b.size.height.0
}

/// The header, the "×" and the footer inside the panel, which runs from
/// `top` to `bottom`; the body between them, shorter than its content.
fn assert_fits(app: &Headless, top: f32, bottom: f32) {
    let panel = panel(app);
    assert_eq!(
        (panel.origin.y.0, bottom_of(panel)),
        (top, bottom),
        "{panel:?}"
    );
    let header = bounds(app, "id:header");
    let close = bounds(app, "role:button[Close]");
    let body = bounds(app, "id:body");
    let footer = bounds(app, "id:footer");
    assert!(close.origin.y.0 >= top, "{close:?}");
    assert!(
        body.size.height.0 > 0.0 && body.size.height.0 < 720.0,
        "{body:?}"
    );
    assert!(bottom_of(header) <= body.origin.y.0);
    assert!(bottom_of(body) <= footer.origin.y.0);
    // The panel's padding (24) and edge (1) under the footer.
    assert_eq!(bottom_of(footer), bottom - 25.0, "{footer:?}");
}

/// A panel taller than the window keeps `dialog-margin` (16) from its top
/// and bottom: the header and the footer stay on the screen, the body
/// scrolls between them, and Tab brings a field it cuts into view.
#[test]
fn a_long_panel_stays_in_the_window_and_its_body_scrolls() {
    let mut app = start::<Long>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_fits(&app, 16.0, 584.0);
    let clipped = |app: &Headless, field: &str| {
        app.screen()
            .layout(&format!("role:button[{field}]"))
            .unwrap()
            .unwrap()
            .clipped
    };
    assert!(clipped(&app, "Field 19"), "past the body's end at first");
    // The first field has the focus as it opens (NSH's); Tab walks on.
    for _ in 0..19 {
        app.press_key("Tab").unwrap();
    }
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!clipped(&app, "Field 19"), "Tab brought it into view");
    assert_fits(&app, 16.0, 584.0);
}

/// At the top the panel starts `dialog-top-offset` (96) down and ends
/// `dialog-margin` (16) above the window's bottom.
#[test]
fn a_long_panel_at_the_top_ends_above_the_windows_bottom() {
    let mut app = start::<LongAtTop>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_fits(&app, 96.0, 584.0);
}

/// `C` on an iPhone: 390 × 844, its status bar 47 and home indicator 34.
fn phone<C: Component<Props = ()>>() -> Headless {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(390.0), px(844.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = nsh_core::platform::Os::Ios;
    config.environment.safe_area.top = px(47.0);
    config.environment.safe_area.bottom = px(34.0);
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// On a phone the panel keeps `dialog-margin` beyond the status bar at
/// its top and beyond the home indicator at its bottom, centered as it is
/// (in the window's middle: twice the shorter half, 359 above it); with a
/// software keyboard up, beyond the keyboard, centered above it.
#[test]
fn a_long_panel_keeps_clear_of_the_safe_area_and_the_keyboard() {
    let mut app = phone::<Long>();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_fits(&app, 63.0, 781.0);
    app.set_environment("keyboard", |e| e.keyboard_height = px(336.0))
        .unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // Centered in the 508 above it (at 254): 191 each way.
    assert_fits(&app, 63.0, 445.0);
}

/// A dialog with no control focused as it opens, logging the focus its
/// trigger and buttons take and the presses of its "Open" action.
#[component]
fn Unfocused() -> impl IntoElement {
    let presses = signal(0);
    let log = signal(String::from("focus"));
    let note = move |what: &'static str| log.update(|l| *l = format!("{l} {what}"));
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(text(move || format!("presses:{}", presses.get())))
        .child(text(move || log.get()))
        .child(
            dialog()
                .auto_focus(false)
                .trigger(
                    button()
                        .on_focus(move || note("trigger"))
                        .child("Open link"),
                )
                .child(
                    dialog_content()
                        .show_close_button(false)
                        .child(dialog_header().child(dialog_title().child("Open this link?")))
                        .child(
                            dialog_footer()
                                .child(
                                    dialog_close()
                                        .on_focus(move || note("cancel"))
                                        .child("Cancel"),
                                )
                                .child(
                                    button()
                                        .on_focus(move || note("open"))
                                        .on_press(move |_: &_| presses.update(|n| *n += 1))
                                        .child("Open"),
                                ),
                        ),
                ),
        )
}

/// `autoFocus={false}`: no control has the focus as it opens, so Return
/// again presses nothing; Tab moves in and goes round it, and closing gives
/// the focus back to the trigger.
#[test]
fn without_auto_focus_it_waits_for_tab() {
    let mut app = start::<Unfocused>(true);
    app.press_key("Tab").unwrap();
    app.wait_for("text:focus trigger").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Open this link?"));
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("presses:0"));
    assert!(
        app.shows("focus trigger"),
        "no control of the dialog is focused"
    );
    assert!(app.shows("Open this link?"));
    for _ in 0..3 {
        app.press_key("Tab").unwrap();
    }
    app.wait_for("text:focus trigger cancel open cancel")
        .unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Open this link?"));
    app.wait_for("text:focus trigger cancel open cancel trigger")
        .unwrap();
}

/// A dialog whose only control is its `DialogClose` ("Done", counting its
/// presses), or with `close_button` its "×" alone, writing down its events.
fn counted(close_button: bool) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let content = dialog_content()
        .show_close_button(close_button)
        .child(dialog_header().child(dialog_title().child("Counted")));
    let content = if close_button {
        content
    } else {
        content.child(
            dialog_footer().child(
                dialog_close()
                    .on_press(move |_: &_| log.update(|l| l.push("press".into())))
                    .child("Done"),
            ),
        )
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            dialog()
                .trigger(button().child("Open"))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(open, reason) = e {
                        let entry = format!("change:{open}:{reason:?}");
                        log.update(|l| l.push(entry));
                    }
                })
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .on_close(move || log.update(|l| l.push("close".into())))
                .child(content),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[component]
fn CountedClose() -> impl IntoElement {
    counted(false)
}

#[component]
fn CountedX() -> impl IntoElement {
    counted(true)
}

/// Opens a counted dialog, its one control focused.
fn open_counted(app: &mut Headless) {
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Counted"));
}

/// Return pressed again while the dialog goes (its exit runs 200) does
/// not reach `DialogClose` again: its `onPress` hears one press.
#[test]
fn on_its_way_out_dialog_close_takes_no_keys() {
    let mut app = start::<CountedClose>(true);
    open_counted(&mut app);
    app.press_keys(&["Enter", "Enter"]).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Counted"));
    app.wait_for("text:log:change:true:TriggerPress,change:false:Select,press,close")
        .unwrap();
}

/// Return pressed again on the "×" while the dialog goes cancels nothing
/// twice.
#[test]
fn on_its_way_out_the_close_button_takes_no_keys() {
    let mut app = start::<CountedX>(true);
    open_counted(&mut app);
    app.press_keys(&["Enter", "Enter"]).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Counted"));
    app.wait_for("text:log:change:true:TriggerPress,cancel,change:false:Cancel,close")
        .unwrap();
}

/// Escape pressed again while the dialog goes is not another `onCancel`.
#[test]
fn escape_on_its_way_out_is_not_another_cancel() {
    let mut app = start::<CountedClose>(true);
    open_counted(&mut app);
    escape_twice(&mut app, "role:dialog[Counted]");
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Counted"));
    app.wait_for("text:log:change:true:TriggerPress,cancel,change:false:Cancel,close")
        .unwrap();
}

/// Escape pressed twice faster than the modal `selector` goes: two close
/// requests, the second while it is on its way out (a test step finishes
/// the exit's motion before the next, and ends a batch of keys typed ahead
/// at an Escape that closes a modal).
fn escape_twice(app: &mut Headless, selector: &str) {
    let modal = app.screen().id(selector).unwrap();
    let control = app.engine().control();
    let reason = nsh_core::EventPayload::Map(vec![(
        "reason",
        nsh_core::PayloadValue::Str("cancel".into()),
    )]);
    control.dispatch_event(modal, nsh_core::EventKind::RequestClose, reason.clone());
    control.dispatch_event(modal, nsh_core::EventKind::RequestClose, reason);
    app.settle();
}

/// The field a dialog holds in the Escape tests.
#[derive(Clone, Copy)]
enum Field {
    Input,
    Textarea,
    /// A `Select` before an `Input`.
    Select,
    /// A `Combobox`.
    Combobox,
}

/// A dialog holding `field`, writing down the field's keys and blur and
/// the dialog's events; `close_on_escape` its `closeOnEscape`.
fn holding(field: Field, close_on_escape: bool) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |s: String| log.update(|l| l.push(s));
    let body = match field {
        Field::Input => input()
            .accessibility_label("Name")
            .on_key_press(move |key: &String| note(format!("key:{key}")))
            .on_blur(move || note("blur".into()))
            .into_element(),
        Field::Textarea => textarea()
            .accessibility_label("Name")
            .on_key_press(move |key: &String| note(format!("key:{key}")))
            .on_blur(move || note("blur".into()))
            .into_element(),
        Field::Select => view()
            .gap(px(8.0))
            .child(
                select()
                    .items(vec![
                        SelectItem::new("apple", "Apple"),
                        SelectItem::new("banana", "Banana"),
                    ])
                    .accessibility_label("Fruit"),
            )
            .child(input().accessibility_label("Name"))
            .into_element(),
        Field::Combobox => combobox()
            .items(vec![
                SelectItem::new("next", "Next.js"),
                SelectItem::new("remix", "Remix"),
            ])
            .accessibility_label("Name")
            .into_element(),
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            dialog()
                .trigger(button().child("Open"))
                .close_on_escape(close_on_escape)
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(open, reason) = e {
                        note(format!("change:{open}:{reason:?}"));
                    }
                })
                .on_cancel(move || note("cancel".into()))
                .on_close(move || note("close".into()))
                .child(
                    dialog_content()
                        .child(dialog_header().child(dialog_title().child("Rename")))
                        .child(body),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[component]
fn WithField() -> impl IntoElement {
    holding(Field::Input, true)
}

#[component]
fn WithTextarea() -> impl IntoElement {
    holding(Field::Textarea, true)
}

#[component]
fn KeptWithField() -> impl IntoElement {
    holding(Field::Input, false)
}

#[component]
fn WithSelect() -> impl IntoElement {
    holding(Field::Select, true)
}

#[component]
fn WithCombobox() -> impl IntoElement {
    holding(Field::Combobox, true)
}

/// Opens the dialog and types into its field `selector`, which has the
/// focus.
fn open_and_type(app: &mut Headless, selector: &str) {
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.type_text(selector, "Ada").unwrap();
}

/// With the focus in an `Input`, one Escape closes the dialog, one
/// `onCancel`: the field does not take it (dialog.md "Dismissal").
#[test]
fn one_escape_in_an_input_closes_the_dialog() {
    let mut app = start::<WithField>(true);
    open_and_type(&mut app, "label:Name");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"), "the first Escape closes it");
    app.wait_for(
        "text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel,change:false:Cancel,close",
    )
    .unwrap();
}

/// The same from a `Textarea`.
#[test]
fn one_escape_in_a_textarea_closes_the_dialog() {
    let mut app = start::<WithTextarea>(true);
    open_and_type(&mut app, "label:Name");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"), "the first Escape closes it");
    app.wait_for(
        "text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel,change:false:Cancel,close",
    )
    .unwrap();
}

/// With `closeOnEscape` false, Escape in the field is reported in
/// `onCancel` and the dialog stays, the field keeping the focus.
#[test]
fn escape_in_a_field_of_a_dialog_kept_open_only_reports_it() {
    let mut app = start::<KeptWithField>(true);
    open_and_type(&mut app, "label:Name");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Rename"), "it stays open");
    // The field heard no Escape and kept the focus (no blur).
    app.wait_for("text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel")
        .unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Rename"));
    app.wait_for("text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel,cancel")
        .unwrap();
}

/// A `Select`'s list open in the dialog takes the first Escape; the next,
/// from the dialog's field, closes the dialog.
#[test]
fn escape_closes_a_select_in_the_dialog_first() {
    let mut app = start::<WithSelect>(true);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.press("label:Fruit").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.screen().matches("role:option[Banana]").unwrap());
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.screen().matches("role:option[Banana]").unwrap(),
        "the list closed"
    );
    assert!(app.shows("Rename"), "the dialog stays");
    app.type_text("label:Name", "Ada").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"), "the next Escape closes the dialog");
    app.wait_for("text:log:change:true:TriggerPress,cancel,change:false:Cancel,close")
        .unwrap();
}

/// A `Combobox`'s list open in the dialog takes the first Escape, the
/// focus staying in its field; the next closes the dialog.
#[test]
fn escape_closes_a_combobox_list_in_the_dialog_first() {
    let mut app = start::<WithCombobox>(true);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.type_text("role:combobox[Name]", "re").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        app.screen().matches("role:listbox").unwrap(),
        "the list opened"
    );
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.screen().matches("role:listbox").unwrap(),
        "the list closed"
    );
    assert!(app.shows("Rename"), "the dialog stays");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename"), "the next Escape closes the dialog");
    app.wait_for("text:log:change:true:TriggerPress,cancel,change:false:Cancel,close")
        .unwrap();
}

/// An open dialog whose button takes its page away (a router's page
/// change): its title and description leave it alone once it is gone.
#[test]
fn a_page_taken_down_with_its_open_dialog_leaves_no_panic() {
    use std::sync::atomic::Ordering;
    let disposed = common::disposed_reads();
    let mut app = common::start_tsx("tests/tsx/dialog_page.tsx", true);
    for _ in 0..2 {
        app.press("role:button[Edit profile]").unwrap();
        app.run_for(std::time::Duration::from_millis(400)).unwrap();
        assert!(app.shows("Profile"));
        app.press("id:leave-dialog").unwrap();
        app.run_for(std::time::Duration::from_millis(400)).unwrap();
        assert!(app.shows("Another page"));
        app.press("id:back").unwrap();
        app.run_for(std::time::Duration::from_millis(100)).unwrap();
    }
    assert_eq!(disposed.load(Ordering::SeqCst), 0);
}

/// From TSX: a dialog opening with the focus in its field closes on one
/// Escape.
#[test]
fn from_tsx_one_escape_in_its_field_closes_it() {
    let mut app = common::start_tsx("tests/tsx/escape_from_field.tsx", true);
    app.press("role:button[Edit profile]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Profile"));
    app.type_text("label:Name", "Ada").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Profile"), "one Escape closes it");
}

/// A dialog the app opens from a button outside it ("Rename"), passing
/// where a pointer pressed that button as `pressPosition` (none from the
/// keyboard). With `trigger`, it also has an "Edit profile" trigger whose
/// requests the app declines.
fn opened_elsewhere(trigger: bool) -> impl IntoElement {
    let open = signal(false);
    let at = signal(None::<Point<Points>>);
    let d = dialog()
        .open(move || Some(open.get()))
        .press_position(move || at.get())
        .on_open_change(move |e: &DialogEvent| {
            // Only closing is followed: the trigger's requests to open are
            // declined.
            if let DialogEvent::OpenChange(false, _) = e {
                open.set(false);
            }
        })
        .child(
            dialog_content().child(
                dialog_header()
                    .test_id("header")
                    .child(dialog_title().child("Rename file")),
            ),
        );
    let d = if trigger {
        d.trigger(button().child("Edit profile"))
    } else {
        d
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .gap(px(8.0))
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .on_press(move |e: &PressEvent| {
                    at.set(e.pointer_type.map(|_| e.page_position));
                    open.set(true);
                })
                .child("Rename"),
        )
        .child(d)
}

#[component]
fn FromElsewhere() -> impl IntoElement {
    opened_elsewhere(false)
}

#[component]
fn FromElsewhereDeclined() -> impl IntoElement {
    opened_elsewhere(true)
}

/// Presses "Rename" off its center and checks that the panel grows out
/// of that point, the app's `pressPosition`.
fn grows_out_of_press_position(app: &mut Headless) {
    let graph = watch_graph(app);
    let rename = bounds(app, "role:button[Rename]");
    let at = point(px(rename.size.width.0 - 4.0), px(6.0));
    app.press_at("role:button[Rename]", at).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Rename file"));
    let panel = app.screen().id(&panel_selector(app)).unwrap();
    let g = graph.lock().unwrap();
    let dx = rename.origin.x.0 + at.x.0 - 400.0;
    let dy = rename.origin.y.0 + at.y.0 - 300.0;
    assert_eq!(
        g.transform(panel, TransformKind::TranslateX),
        [vec![dx, 0.0]]
    );
    assert_eq!(
        g.transform(panel, TransformKind::TranslateY),
        [vec![dy, 0.0]]
    );
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.2, 1.0]]);
}

/// Opened by the app from a press elsewhere, the panel grows out of the
/// `pressPosition` the app gives, as from its trigger's press.
#[test]
fn opened_by_the_app_it_grows_out_of_press_position() {
    let mut app = start::<FromElsewhere>(true);
    grows_out_of_press_position(&mut app);
}

/// Opened by the app from the keyboard, the app gives no point: the panel
/// zooms from 95% in place.
#[test]
fn opened_by_the_app_without_press_position_it_zooms_in_place() {
    let mut app = start::<FromElsewhere>(true);
    let graph = watch_graph(&mut app);
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Rename file"));
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
    assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
}

/// A trigger's request the app declined is forgotten once it answered:
/// the app's own opening after it grows out of `pressPosition`, not out
/// of where the trigger was pressed.
#[test]
fn a_declined_trigger_press_leaves_press_position_to_the_app() {
    let mut app = start::<FromElsewhereDeclined>(true);
    app.press("role:button[Edit profile]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Rename file"), "declined");
    grows_out_of_press_position(&mut app);
}

/// A dialog its trigger opens, with a `pressPosition` the app left set.
#[component]
fn TriggerWithPressPosition() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        dialog()
            .trigger(button().child("Edit profile"))
            .press_position(Some(point(px(700.0), px(500.0))))
            .child(
                dialog_content().child(
                    dialog_header()
                        .test_id("header")
                        .child(dialog_title().child("Profile")),
                ),
            ),
    )
}

/// Its trigger's openings never use `pressPosition`: from the keyboard it
/// zooms in place, and pressed by a pointer it grows out of that press.
#[test]
fn the_triggers_openings_do_not_use_press_position() {
    let mut app = start::<TriggerWithPressPosition>(true);
    let graph = watch_graph(&mut app);
    app.press_key("Tab").unwrap();
    app.press_key("Enter").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Profile"));
    {
        let panel = app.screen().id(&panel_selector(&app)).unwrap();
        let g = graph.lock().unwrap();
        assert!(g.transform(panel, TransformKind::TranslateX).is_empty());
        assert_eq!(g.transform(panel, TransformKind::Scale), [vec![0.95, 1.0]]);
    }
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Profile"));

    let trigger = bounds(&app, "role:button[Edit profile]");
    let at = point(px(6.0), px(5.0));
    app.press_at("role:button[Edit profile]", at).unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    let panel = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    assert_eq!(
        g.transform(panel, TransformKind::TranslateX),
        [vec![trigger.origin.x.0 + at.x.0 - 400.0, 0.0]]
    );
}

/// `Basic`'s dialog, open, in a scope setting a host's conventions.
fn hosted(tokens: &'static [(&'static str, &'static str)]) -> impl IntoElement {
    let scope = tokens
        .iter()
        .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, *value));
    view().items_start().child(
        theme_scope().tokens(scope).child(
            dialog().default_open(true).child(
                dialog_content()
                    .child(
                        dialog_header()
                            .test_id("header")
                            .child(dialog_title().test_id("title").child("Edit profile")),
                    )
                    .child(
                        dialog_footer()
                            .child(dialog_close().child("Cancel"))
                            .child(button().child("Save changes")),
                    ),
            ),
        ),
    )
}

#[component]
fn Reversed() -> impl IntoElement {
    hosted(&[("dialog-footer-order", "1")])
}

#[component]
fn Shared() -> impl IntoElement {
    hosted(&[("dialog-footer-layout", "2"), ("dialog-footer-order", "1")])
}

#[component]
fn Column() -> impl IntoElement {
    hosted(&[("dialog-footer-layout", "3")])
}

#[component]
fn ColumnReversed() -> impl IntoElement {
    hosted(&[("dialog-footer-layout", "3"), ("dialog-footer-order", "1")])
}

#[component]
fn RowStart() -> impl IntoElement {
    hosted(&[("dialog-footer-layout", "1"), ("dialog-header-align", "1")])
}

#[component]
fn CenteredBare() -> impl IntoElement {
    hosted(&[
        ("dialog-header-align", "2"),
        ("dialog-close-button-visible", "0"),
    ])
}

/// The panel's start and end, inside its padding (24) and edge (1).
fn inner(app: &Headless) -> (f32, f32) {
    let panel = panel(app);
    (
        panel.origin.x.0 + 25.0,
        panel.origin.x.0 + panel.size.width.0 - 25.0,
    )
}

/// `dialog-footer-order` 1 (Windows): the confirming button first, the
/// row still at the end.
#[test]
fn footer_order_1_puts_the_confirming_button_first() {
    let mut app = start_at::<Reversed>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert_eq!(cancel.origin.y, save.origin.y, "one row");
    assert!(save.origin.x < cancel.origin.x, "Save first");
    let (_, end) = inner(&app);
    assert!((cancel.origin.x.0 + cancel.size.width.0 - end).abs() < 0.5);
}

/// `dialog-footer-layout` 2: the buttons share the panel's width.
#[test]
fn footer_layout_2_shares_the_width() {
    let mut app = start_at::<Shared>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    let (start, end) = inner(&app);
    assert_eq!(cancel.origin.y, save.origin.y, "one row");
    assert_eq!(cancel.size.width, save.size.width, "as wide");
    assert!((save.origin.x.0 - start).abs() < 0.5, "Save at the start");
    assert!((cancel.origin.x.0 + cancel.size.width.0 - end).abs() < 0.5);
}

/// `dialog-footer-layout` 3, even on a wide window: a column of buttons as
/// wide as the panel, the confirming one at the top; with
/// `dialog-footer-order` 1, at the bottom.
#[test]
fn footer_layout_3_stacks_the_buttons_and_order_1_turns_the_stack() {
    for (reversed, start) in [
        (false, start_at::<Column> as fn(f32, bool) -> Headless),
        (true, start_at::<ColumnReversed>),
    ] {
        let mut app = start(800.0, true);
        app.run_for(Duration::from_millis(400)).unwrap();
        let cancel = bounds(&app, "role:button[Cancel]");
        let save = bounds(&app, "role:button[Save changes]");
        let (left, right) = inner(&app);
        for b in [cancel, save] {
            assert!((b.origin.x.0 - left).abs() < 0.5, "{reversed}: {b:?}");
            assert!((b.origin.x.0 + b.size.width.0 - right).abs() < 0.5);
        }
        assert_eq!(save.origin.y < cancel.origin.y, !reversed, "{reversed}");
    }
}

/// On a narrow window, `dialog-footer-layout` 1 keeps the row and
/// `dialog-header-align` 1 the title at the start.
#[test]
fn a_hosts_tokens_override_the_narrow_windows_layout() {
    let mut app = start_at::<RowStart>(390.0, false);
    app.run_for(Duration::from_millis(400)).unwrap();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert_eq!(cancel.origin.y, save.origin.y, "one row");
    assert!(cancel.origin.x < save.origin.x, "in order");
    let (start, _) = inner(&app);
    let title = bounds(&app, "id:title");
    assert!((title.origin.x.0 - start).abs() < 0.5, "start: {title:?}");
}

/// On a wide window, `dialog-header-align` 2 centers the title and
/// `dialog-close-button-visible` 0 leaves the "×" out.
#[test]
fn a_hosts_tokens_center_the_title_and_drop_the_close_button() {
    let mut app = start_at::<CenteredBare>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:button[Close]").unwrap());
    let (start, end) = inner(&app);
    let title = bounds(&app, "id:title");
    let middle = title.origin.x.0 + title.size.width.0 / 2.0;
    assert!(
        (middle - (start + end) / 2.0).abs() < 0.5,
        "centered: {title:?}"
    );
}

/// A dialog under `dialog-close-button-visible` `token`, its content's
/// `showCloseButton` `prop` (left out for `None`).
fn close_case(token: &'static str, prop: Option<bool>) -> impl IntoElement {
    let content = dialog_content().child(dialog_title().child("Edit profile"));
    let content = match prop {
        Some(p) => content.show_close_button(p),
        None => content,
    };
    theme_scope()
        .tokens(ScopeTokens::new().set("dialog-close-button-visible", token))
        .child(dialog().default_open(true).child(content))
}

#[component]
fn HostShowsPropLeftOut() -> impl IntoElement {
    close_case("1", None)
}

#[component]
fn HostShowsPropFalse() -> impl IntoElement {
    close_case("1", Some(false))
}

#[component]
fn HostHidesPropTrue() -> impl IntoElement {
    close_case("0", Some(true))
}

fn shows_close<C: Component<Props = ()>>() -> bool {
    let mut app = start_at::<C>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Edit profile"));
    app.screen().matches("role:button[Close]").unwrap()
}

/// The "×" is the host's convention: `showCloseButton` left out follows
/// `dialog-close-button-visible`, `false` takes the "×" away, and `true`
/// cannot add one the host leaves out.
#[test]
fn the_close_button_shows_where_the_host_and_the_content_both_allow_it() {
    assert!(
        shows_close::<HostShowsPropLeftOut>(),
        "left out: as the token"
    );
    assert!(!shows_close::<HostShowsPropFalse>(), "false wins over 1");
    assert!(
        !shows_close::<HostHidesPropTrue>(),
        "true does not force it"
    );
}

/// `Basic`'s dialog, open, its footer's classes and Cancel's the app's.
fn classed(
    tokens: &'static [(&'static str, &'static str)],
    footer: &'static str,
    cancel: &'static str,
) -> impl IntoElement {
    let scope = tokens
        .iter()
        .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, *value));
    view().items_start().child(
        theme_scope().tokens(scope).child(
            dialog().default_open(true).child(
                dialog_content()
                    .child(
                        dialog_header()
                            .test_id("header")
                            .child(dialog_title().child("Edit profile")),
                    )
                    .child(
                        dialog_footer()
                            .app_class(Some(footer.into()))
                            .child(
                                dialog_close()
                                    .app_class(Some(cancel.into()))
                                    .child("Cancel"),
                            )
                            .child(button().child("Save changes")),
                    ),
            ),
        ),
    )
}

#[component]
fn CancelApart() -> impl IntoElement {
    classed(&[], "", "mr-auto")
}

#[component]
fn ReversedAtStart() -> impl IntoElement {
    classed(&[("dialog-footer-order", "1")], "justify-start", "")
}

/// Under the default tokens the footer's buttons are its own children, as
/// before the host conventions: a button's `mr-auto` takes it to the start
/// of the row.
#[test]
fn a_buttons_own_classes_place_it_in_the_default_footer() {
    let mut app = start_at::<CancelApart>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    let (start, end) = inner(&app);
    assert!(
        (cancel.origin.x.0 - start).abs() < 0.5,
        "Cancel at the start: {cancel:?}"
    );
    assert!(
        (save.origin.x.0 + save.size.width.0 - end).abs() < 0.5,
        "Save at the end: {save:?}"
    );
}

/// `dialog-footer-order` 1 keeps what the footer's `justify-start` means:
/// the reversed buttons at the start of the row.
#[test]
fn a_reversed_footers_justify_start_keeps_the_buttons_at_the_start() {
    let mut app = start_at::<ReversedAtStart>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    let (start, _) = inner(&app);
    assert!(save.origin.x < cancel.origin.x, "Save first");
    assert!(
        (save.origin.x.0 - start).abs() < 0.5,
        "at the start: {save:?}"
    );
}

// `dialog-presentation`: a centered dialog presented as a bottom sheet.

/// A dialog, open, under `tokens`, swiped closed or not, with a grabber
/// asked for or not, writing down its events.
fn presented(
    tokens: &'static [(&'static str, &'static str)],
    close_on_swipe: bool,
    grabber: bool,
) -> impl IntoElement {
    let scope = tokens
        .iter()
        .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, *value));
    let log = signal(Vec::<String>::new());
    let open = signal(true);
    theme_scope()
        .tokens(scope)
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(
            dialog()
                .open(move || Some(open.get()))
                .close_on_swipe(close_on_swipe)
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(next, reason) = e {
                        let entry = format!("change:{next}:{reason:?}");
                        log.update(|l| l.push(entry));
                        open.set(*next);
                    }
                })
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .child(
                    dialog_content()
                        .grabber(grabber)
                        .child(
                            dialog_header()
                                .test_id("header")
                                .child(dialog_title().test_id("title").child("Delete draft"))
                                .child(dialog_description().child("It cannot be restored.")),
                        )
                        .child(
                            dialog_footer()
                                .test_id("footer")
                                .child(dialog_close().child("Cancel"))
                                .child(button().child("Save changes")),
                        ),
                ),
        )
}

const SHEET: &[(&str, &str)] = &[("dialog-presentation", "1"), ("sheet-radius", "20")];
const AUTO: &[(&str, &str)] = &[("dialog-presentation", "2")];

#[component]
fn PresentedDefault() -> impl IntoElement {
    presented(&[], false, false)
}

#[component]
fn PresentedCenter() -> impl IntoElement {
    presented(&[("dialog-presentation", "0")], false, false)
}

#[component]
fn PresentedSheet() -> impl IntoElement {
    presented(SHEET, false, false)
}

#[component]
fn PresentedAuto() -> impl IntoElement {
    presented(AUTO, false, false)
}

#[component]
fn SheetSwiped() -> impl IntoElement {
    presented(SHEET, true, true)
}

#[component]
fn SheetSwipedNoGrabber() -> impl IntoElement {
    presented(SHEET, true, false)
}

#[component]
fn CenterSwiped() -> impl IntoElement {
    presented(&[], true, true)
}

#[component]
fn SheetFill() -> impl IntoElement {
    presented(
        &[("dialog-presentation", "1"), ("sheet-footer-layout", "2")],
        false,
        false,
    )
}

#[component]
fn SheetCentered() -> impl IntoElement {
    presented(
        &[("dialog-presentation", "1"), ("dialog-header-align", "2")],
        false,
        false,
    )
}

/// `C` on a `width` × `height` window of `os`, its bottom safe area
/// `bottom`, open, keeping every style it sends.
fn device<C: Component<Props = ()>>(
    width: f32,
    height: f32,
    os: nsh_core::platform::Os,
    bottom: f32,
) -> (Headless, common::Styles) {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(width), px(height)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = os;
    config.environment.safe_area.bottom = px(bottom);
    let mut app = Headless::start(config).unwrap();
    let styles = common::watch_styles(&mut app);
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Delete draft"));
    (app, styles)
}

fn mac<C: Component<Props = ()>>() -> (Headless, common::Styles) {
    device::<C>(800.0, 600.0, Os::MacOs, 0.0)
}

fn iphone<C: Component<Props = ()>>() -> (Headless, common::Styles) {
    device::<C>(390.0, 844.0, Os::Ios, 34.0)
}

/// Whether the panel stands on the window's bottom edge, as wide as it.
fn docked(app: &Headless, width: f32, height: f32) -> bool {
    let p = panel(app);
    p.origin.x.0 == 0.0 && p.size.width.0 == width && bottom_of(p) == height
}

/// The panel's corners as the host last got them: top left, top right,
/// bottom right, bottom left (the plain radius where a corner has none).
fn panel_corners(app: &Headless, styles: &common::Styles) -> [f32; 4] {
    let style = common::style(app, styles, &panel_selector(app));
    let c = style.corner_radius;
    let r = |v: Option<Points>| v.map_or(style.border_radius.0, |p| p.0);
    [
        r(c.top_left),
        r(c.top_right),
        r(c.bottom_right),
        r(c.bottom_left),
    ]
}

/// By default, and with `dialog-presentation` 0, a phone's dialog is the
/// centered panel: 16 from the window's sides, all four corners rounded,
/// its header centered.
#[test]
fn the_default_presentation_keeps_the_centered_panel() {
    for (app, styles) in [iphone::<PresentedDefault>(), iphone::<PresentedCenter>()] {
        let p = panel(&app);
        assert_eq!((p.origin.x.0, p.size.width.0), (16.0, 390.0 - 32.0));
        assert!(!docked(&app, 390.0, 844.0));
        assert_eq!(panel_corners(&app, &styles), [10.0; 4]);
        let title = bounds(&app, "id:title");
        let middle = title.origin.x.0 + title.size.width.0 / 2.0;
        assert!((middle - 195.0).abs() < 0.5, "centered: {title:?}");
    }
}

/// `dialog-presentation` 1 docks the panel at the window's bottom, as wide
/// as it, its top corners `sheet-radius` and its bottom ones square, even
/// on a desktop; its header starts at its padding (no side edge), the "×"
/// keeps `dialog-close-offset` from its right edge.
#[test]
fn sheet_presentation_docks_the_panel_at_the_bottom() {
    let (app, styles) = mac::<PresentedSheet>();
    assert!(docked(&app, 800.0, 600.0), "{:?}", panel(&app));
    assert_eq!(panel_corners(&app, &styles), [20.0, 20.0, 0.0, 0.0]);
    let p = panel(&app);
    let title = bounds(&app, "id:title");
    assert_eq!(title.origin.x.0, 24.0, "start-aligned: {title:?}");
    assert_eq!(
        title.origin.y.0 - p.origin.y.0,
        1.0 + 24.0,
        "below the edge"
    );
    let close = bounds(&app, "role:button[Close]");
    assert_eq!(800.0 - (close.origin.x.0 + 16.0), 24.0);
}

/// On a phone, the docked panel pads its content past the home
/// indicator: the last button ends `dialog-padding` above it.
#[test]
fn a_docked_panel_keeps_inside_the_safe_area() {
    let (app, _) = iphone::<PresentedSheet>();
    assert!(docked(&app, 390.0, 844.0));
    let cancel = bounds(&app, "role:button[Cancel]");
    assert_eq!(bottom_of(cancel), 844.0 - 34.0 - 24.0);
}

/// `dialog-presentation` 2: a bottom sheet on a phone (iOS's compact width,
/// Android's narrow window), the centered panel on a tablet in a regular
/// width and on a desktop.
#[test]
fn auto_presentation_docks_on_phones_only() {
    let (app, _) = iphone::<PresentedAuto>();
    assert!(docked(&app, 390.0, 844.0), "iPhone");
    let (app, _) = device::<PresentedAuto>(390.0, 844.0, Os::Android, 0.0);
    assert!(docked(&app, 390.0, 844.0), "Android phone");
    let (app, _) = device::<PresentedAuto>(1024.0, 768.0, Os::Ios, 20.0);
    assert!(!docked(&app, 1024.0, 768.0), "tablet");
    assert_eq!(panel(&app).size.width.0, 512.0, "tablet: centered");
    let (app, _) = mac::<PresentedAuto>();
    assert!(!docked(&app, 800.0, 600.0), "desktop");
    assert_eq!(panel(&app).size.width.0, 512.0, "desktop: centered");
}

/// The grabber's bounds: the 36 × 4 view, if there is one.
fn grabber_bar(app: &Headless) -> Option<nsh_core::geometry::Bounds<Points>> {
    app.screen()
        .layout_nodes()
        .iter()
        .find(|n| n.bounds.size.width.0 == 36.0 && n.bounds.size.height.0 == 4.0)
        .map(|n| bounds(app, &format!("view:{}", n.id)))
}

fn drag_down(app: &mut Headless, by: f32) {
    app.drag(
        "id:header",
        point(px(0.0), px(by)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
}

/// Presented as a bottom sheet, `grabber` draws a 36 × 4 bar centered in
/// the panel's top padding (10 below its edge), the header where it was;
/// with `closeOnSwipe` a swipe down past 30% closes it (`onCancel`, then
/// `"swipe"`), a short one puts it back.
#[test]
fn a_bottom_sheet_dialog_shows_its_grabber_and_swipes_closed() {
    let (app, _) = mac::<SheetSwipedNoGrabber>();
    assert!(grabber_bar(&app).is_none(), "not asked for");
    let header_without = bounds(&app, "id:header").origin.y.0 - panel(&app).origin.y.0;

    let (mut app, _) = mac::<SheetSwiped>();
    let p = panel(&app);
    let bar = grabber_bar(&app).expect("a grabber");
    assert_eq!(bar.origin.x.0, (800.0 - 36.0) / 2.0);
    assert_eq!(bar.origin.y.0 - p.origin.y.0, 1.0 + 10.0);
    assert_eq!(
        bounds(&app, "id:header").origin.y.0 - p.origin.y.0,
        header_without
    );
    drag_down(&mut app, 10.0);
    assert!(app.shows("Delete draft"), "a short drag");
    app.wait_for("text:log:").unwrap();
    drag_down(&mut app, 250.0);
    assert!(!app.shows("Delete draft"));
    app.wait_for("text:log:cancel,change:false:Swipe").unwrap();
}

/// A centered panel ignores `closeOnSwipe` and `grabber`: no grabber, and
/// a drag closes nothing.
#[test]
fn a_centered_dialog_neither_shows_a_grabber_nor_swipes() {
    let (mut app, _) = mac::<CenterSwiped>();
    assert!(grabber_bar(&app).is_none());
    drag_down(&mut app, 250.0);
    assert!(app.shows("Delete draft"));
    app.wait_for("text:log:").unwrap();
}

/// A bottom sheet's footer is laid out by `sheet-footer-layout`: by
/// default (3) a column of buttons as wide as the panel inside its
/// padding, the confirming one (written last) on top; 2, one row of
/// buttons sharing the width, in the order written.
#[test]
fn a_bottom_sheets_footer_follows_sheet_footer_layout() {
    let (app, _) = mac::<PresentedSheet>();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    for b in [cancel, save] {
        assert_eq!((b.origin.x.0, b.size.width.0), (24.0, 800.0 - 48.0));
    }
    assert!(save.origin.y < cancel.origin.y, "Save on top");

    let (app, _) = mac::<SheetFill>();
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert_eq!(cancel.origin.y, save.origin.y, "one row");
    assert_eq!(cancel.size.width, save.size.width, "as wide");
    assert!(cancel.origin.x < save.origin.x, "in order");
    assert_eq!(cancel.origin.x.0, 24.0);
    assert_eq!(save.origin.x.0 + save.size.width.0, 800.0 - 24.0);
}

/// `dialog-header-align` 2 still centers a bottom sheet's header.
#[test]
fn a_hosts_header_align_still_centers_a_bottom_sheets_header() {
    let (app, _) = mac::<SheetCentered>();
    assert!(docked(&app, 800.0, 600.0));
    let title = bounds(&app, "id:title");
    let middle = title.origin.x.0 + title.size.width.0 / 2.0;
    assert!((middle - 400.0).abs() < 0.5, "centered: {title:?}");
}

/// Under `dialog-presentation` 1, a dialog at `placement="top"` opened
/// from a bottom sheet dialog's panel.
#[component]
fn NestedTop() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("dialog-presentation", "1"))
        .child(
            dialog().default_open(true).child(
                dialog_content().child(dialog_title().child("Outer")).child(
                    dialog().default_open(true).child(
                        dialog_content()
                            .placement(DialogPlacement::Top)
                            .child(
                                dialog_header()
                                    .test_id("header")
                                    .child(dialog_title().test_id("title").child("Inner")),
                            )
                            .child(
                                dialog_footer()
                                    .child(dialog_close().child("Cancel"))
                                    .child(button().child("Save changes")),
                            ),
                    ),
                ),
            ),
        )
}

/// A panel at the top keeps its layout under `dialog-presentation` 1, and
/// opened from a bottom sheet's panel it takes none of the sheet's header
/// and footer: on a wide window its footer is a row at the end.
#[test]
fn a_top_panel_inside_a_bottom_sheet_keeps_its_own_layout() {
    let mut app = start_at::<NestedTop>(800.0, true);
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Inner"));
    let p = panel(&app);
    assert_eq!((p.origin.y.0, p.size.width.0), (96.0, 512.0), "{p:?}");
    let cancel = bounds(&app, "role:button[Cancel]");
    let save = bounds(&app, "role:button[Save changes]");
    assert_eq!(cancel.origin.y, save.origin.y, "a row");
    assert!(cancel.origin.x < save.origin.x, "in order");
}
