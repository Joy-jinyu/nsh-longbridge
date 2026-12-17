//! `Sheet` in a headless engine: its trigger, the overlay, Escape, the "×"
//! and `SheetClose` close it with their reasons; it is a `dialog` named by
//! its title and described by its description; the panel at each edge and
//! its width on wide and narrow windows, and widened by the app; inside a
//! phone's safe area and above its software keyboard; a long body scrolling
//! between the header and the footer, a top or bottom panel no taller than
//! the room it has; physical edges in a right-to-left layout; the side
//! changed while open; the header's room for the "×"; the slide from beyond
//! its edge by its own size; a controlled sheet waits for its app;
//! `sheet-animate: 0`; a scope around it reaches its panel; from TSX, a
//! `Button` trigger; one Escape in a field closes the sheet, or only
//! reports it with `closeOnEscape` false, after a list open in it;
//! `sheet-radius` on the corners away from each edge; the grabber only at
//! the bottom of a sheet that can be swiped closed; the "×"'s size and
//! color tokens; `sheet-footer-layout` as a row of equal buttons; a
//! bottom sheet floating on a touch screen in a regular width; a swipe
//! down closing a bottom sheet with `closeOnSwipe`.
//!
//! Not here: a sheet opened again on its way out sliding back from where it
//! is. The headless engine ends an exit's animation at once (as for
//! `Dialog`), so there is no "on its way out" to open it in.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, light, start};
use nsh_core::{
    MountItem, NodeId, TransformKind, ViewStyle,
    animation::{AnimationOp, AnimationProp, MathOp, NodeId as AnimNode, Operand, Output},
    prelude::*,
};
use nsh_longbridge::{
    ButtonVariant, ScopeTokens, SheetEvent, ThemeAppearance, button, components::sheet::SHEET,
    input, sheet, sheet_close, sheet_content, sheet_description, sheet_footer, sheet_header,
    sheet_title, theme_scope,
};
use nsh_longbridge::{SelectItem, select, textarea};
use nsh_testing::Headless;

/// A sheet at `side` opened by its trigger, writing down its events.
fn basic(side: Placement) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            sheet()
                .trigger(
                    button()
                        .variant(ButtonVariant::Outline)
                        .child("Edit profile"),
                )
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(open, reason) = e {
                        let entry = format!("change:{open}:{reason:?}");
                        log.update(|l| l.push(entry));
                    }
                })
                .on_open(move || log.update(|l| l.push("open".into())))
                .on_close(move || log.update(|l| l.push("close".into())))
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .child(
                    sheet_content()
                        .side(side)
                        .child(
                            sheet_header()
                                .test_id("header")
                                .child(sheet_title().test_id("title").child("Edit profile"))
                                .child(
                                    sheet_description().child("Make changes to your profile here."),
                                ),
                        )
                        .child(
                            sheet_footer()
                                .test_id("footer")
                                .child(button().child("Save changes"))
                                .child(sheet_close().child("Cancel")),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[component]
fn Right() -> impl IntoElement {
    basic(Placement::Right)
}

#[component]
fn Left() -> impl IntoElement {
    basic(Placement::Left)
}

#[component]
fn Top() -> impl IntoElement {
    basic(Placement::Top)
}

#[component]
fn Bottom() -> impl IntoElement {
    basic(Placement::Bottom)
}

/// Presses the overlay at `at`: the view as large as the window there
/// that hears presses.
fn press_overlay(app: &mut Headless, at: Point<Points>) {
    let size = app.screen().layout_nodes()[0].bounds.size;
    let candidates: Vec<String> = app
        .screen()
        .layout_nodes()
        .iter()
        .filter(|n| n.bounds.size == size)
        .map(|n| format!("view:{}", n.id))
        .collect();
    for candidate in candidates.iter().rev() {
        if app.press_at(candidate, at).is_ok() {
            return;
        }
    }
    panic!("no overlay to press among {candidates:?}");
}

/// The panel's view, as a selector: the view around its header.
fn panel_selector(app: &Headless) -> String {
    let header = app.screen().id("id:header").unwrap();
    let nodes = app.screen().layout_nodes();
    format!(
        "view:{}",
        nodes.iter().find(|n| n.id == header).unwrap().parent
    )
}

fn panel(app: &Headless) -> nsh_core::geometry::Bounds<Points> {
    bounds(app, &panel_selector(app))
}

fn open(app: &mut Headless) {
    app.press("role:button[Edit profile]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Make changes to your profile here."));
}

fn gone(app: &mut Headless) {
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("Make changes to your profile here."));
}

#[test]
fn the_trigger_opens_it_and_escape_closes_it() {
    let mut app = start::<Right>(true);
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
fn sheet_close_closes_it_as_a_choice() {
    let mut app = start::<Right>(true);
    open(&mut app);
    app.press("role:button[Cancel]").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,change:false:Select,close")
        .unwrap();
}

#[test]
fn the_close_button_cancels() {
    let mut app = start::<Right>(true);
    open(&mut app);
    app.press("role:button[Close]").unwrap();
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:Cancel,close")
        .unwrap();
}

#[test]
fn a_press_on_the_overlay_closes_it() {
    let mut app = start::<Right>(true);
    open(&mut app);
    press_overlay(&mut app, point(px(10.0), px(300.0)));
    gone(&mut app);
    app.wait_for("text:log:change:true:TriggerPress,open,cancel,change:false:BackdropPress,close")
        .unwrap();
}

#[test]
fn screen_readers_get_a_named_described_dialog() {
    let mut app = start::<Right>(true);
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

/// At the right of an 800 × 600 window: as tall as it, `sheet-max-width`
/// (384) wide, with the `sheet` fill; the "×" 16 inside its right edge and
/// centered on the title's 24 point line; the footer at the bottom, its
/// buttons as wide as the panel less its padding, the first on top.
#[test]
fn at_the_right_it_is_as_tall_as_the_window_and_384_wide() {
    let mut app = start::<Right>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(
        (
            panel.origin.x.0,
            panel.origin.y.0,
            panel.size.width.0,
            panel.size.height.0
        ),
        (416.0, 0.0, 384.0, 600.0),
    );
    assert_eq!(common::fill(&app, &panel_selector(&app)), light(SHEET));
    let close = bounds(&app, "role:button[Close]");
    assert_eq!((close.size.width.0, close.size.height.0), (16.0, 16.0));
    assert_eq!(close.origin.y.0, 20.0);
    assert_eq!(800.0 - (close.origin.x.0 + 16.0), 16.0);
    let footer = bounds(&app, "id:footer");
    assert_eq!(footer.origin.y.0 + footer.size.height.0, 600.0);
    let save = bounds(&app, "role:button[Save changes]");
    let cancel = bounds(&app, "role:button[Cancel]");
    assert!(save.origin.y < cancel.origin.y, "the first on top");
    // The panel's width less its left edge (1) and the footer's padding.
    assert_eq!(save.size.width.0, 384.0 - 1.0 - 32.0);
    // The header leaves the "×" its room.
    let header = bounds(&app, "id:header");
    let title = bounds(&app, "id:title");
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        close.origin.x.0 - 8.0
    );
    assert_eq!(header.origin.y.0, 0.0);
}

#[test]
fn at_the_left_it_starts_at_the_windows_left() {
    let mut app = start::<Left>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(
        (
            panel.origin.x.0,
            panel.origin.y.0,
            panel.size.width.0,
            panel.size.height.0
        ),
        (0.0, 0.0, 384.0, 600.0),
    );
}

#[test]
fn at_the_top_it_is_as_wide_as_the_window_and_as_tall_as_its_content() {
    let mut app = start::<Top>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!((panel.origin.x.0, panel.origin.y.0), (0.0, 0.0));
    assert_eq!(panel.size.width.0, 800.0);
    assert!(panel.size.height.0 < 300.0, "{panel:?}");
}

#[test]
fn at_the_bottom_it_ends_at_the_windows_bottom() {
    let mut app = start::<Bottom>(true);
    open(&mut app);
    let panel = panel(&app);
    assert_eq!(panel.origin.x.0, 0.0);
    assert_eq!(panel.size.width.0, 800.0);
    assert_eq!(panel.origin.y.0 + panel.size.height.0, 600.0);
    assert!(panel.size.height.0 < 300.0, "{panel:?}");
}

/// Narrower than 640 (a phone): a side panel is three quarters of the
/// window wide, with no `sheet-max-width`.
#[test]
fn on_a_narrow_window_a_side_panel_is_three_quarters_of_it() {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(400.0), px(700.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<Right>())
    };
    config.environment.os = nsh_core::platform::Os::Ios;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    open(&mut app);
    let panel = panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (100.0, 300.0));
    assert_eq!(panel.size.height.0, 700.0);
}

/// What the commits said about the animation graph: each view's last style
/// and bindings, each value's last value, each math node and each
/// interpolation's outputs.
#[derive(Default)]
struct Graph {
    styles: HashMap<NodeId, ViewStyle>,
    bindings: HashMap<NodeId, Vec<(AnimationProp, AnimNode)>>,
    values: HashMap<AnimNode, f32>,
    math: HashMap<AnimNode, (MathOp, Operand, Operand)>,
    outputs: HashMap<AnimNode, Vec<f32>>,
}

impl Graph {
    /// The node bound to `view`'s transform entry of `kind`.
    fn transform(&self, view: NodeId, kind: TransformKind) -> Option<AnimNode> {
        let ops = self.styles[&view].transform;
        self.bindings
            .get(&view)
            .into_iter()
            .flatten()
            .find_map(|(prop, node)| match prop {
                AnimationProp::Transform(n) if ops.ops()[*n as usize].kind == kind => Some(*node),
                _ => None,
            })
    }

    /// A translation made as `distance × remaining`: the distance's last
    /// value and the interpolation's outputs.
    fn slide(&self, node: AnimNode) -> (f32, Vec<f32>) {
        let (mut op, mut a, mut b) = self.math[&node];
        // The vertical one adds a swipe's pull to the slide.
        if let (MathOp::Add, Operand::Node(slide)) = (op, a) {
            (op, a, b) = self.math[&slide];
        }
        assert!(matches!(op, MathOp::Mul), "{op:?}");
        let (Operand::Node(distance), Operand::Node(remaining)) = (a, b) else {
            panic!("{a:?} × {b:?}");
        };
        (self.values[&distance], self.outputs[&remaining].clone())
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
                MountItem::Animation(AnimationOp::CreateValue { node, value })
                | MountItem::Animation(AnimationOp::Set { node, value }) => {
                    g.values.insert(*node, *value);
                }
                MountItem::Animation(AnimationOp::CreateMath { node, op, a, b }) => {
                    g.math.insert(*node, (*op, *a, *b));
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

/// The panel slides in from beyond its edge by its own size: at the right
/// by its width (384) across, not down; at the top by its height, up.
#[test]
fn it_slides_in_from_its_edge_by_its_own_size() {
    let mut app = start::<Right>(true);
    let graph = watch_graph(&mut app);
    open(&mut app);
    let id = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    let x = g.transform(id, TransformKind::TranslateX).unwrap();
    let y = g.transform(id, TransformKind::TranslateY).unwrap();
    assert_eq!(g.slide(x), (384.0, vec![1.0, 0.0]));
    assert_eq!(g.slide(y).0, 0.0);
    assert!(
        g.transform(id, TransformKind::Scale).is_none(),
        "no zoom: it slides"
    );
    drop(g);

    let mut app = start::<Top>(true);
    let graph = watch_graph(&mut app);
    open(&mut app);
    let id = app.screen().id(&panel_selector(&app)).unwrap();
    let height = panel(&app).size.height.0;
    let g = graph.lock().unwrap();
    let x = g.transform(id, TransformKind::TranslateX).unwrap();
    let y = g.transform(id, TransformKind::TranslateY).unwrap();
    assert_eq!(g.slide(x).0, 0.0);
    assert_eq!(g.slide(y), (-height, vec![1.0, 0.0]));
}

/// A controlled sheet whose app keeps it open on the first request.
#[component]
fn Controlled() -> impl IntoElement {
    let open = signal(true);
    let declined = signal(false);
    view()
        .child(text(move || format!("open:{}", open.get())))
        .child(
            sheet()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(next, _) = e {
                        if !*next && !declined.get_untracked() {
                            declined.set(true);
                        } else {
                            open.set(*next);
                        }
                    }
                })
                .child(sheet_content().child(sheet_title().child("Kept"))),
        )
}

#[test]
fn a_controlled_sheet_waits_for_the_app() {
    let mut app = start::<Controlled>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Kept"));
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Kept"), "declined: still open");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.shows("Kept"));
    app.wait_for("text:open:false").unwrap();
}

/// `sheet-animate: 0` shows and removes it in one frame.
#[component]
fn Still() -> impl IntoElement {
    let open = signal(true);
    theme_scope()
        .tokens(ScopeTokens::new().set("sheet-animate", 0))
        .child(text("page"))
        .child(
            sheet()
                .open(move || Some(open.get()))
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(next, _) = e {
                        open.set(*next);
                    }
                })
                .child(sheet_content().child(sheet_title().child("Still"))),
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

/// A sheet in a dark scope that changes `sheet`: the scope reaches the
/// panel drawn in the modal.
#[component]
fn Scoped() -> impl IntoElement {
    view().items_start().child(
        theme_scope()
            .tokens(ScopeTokens::new().set("sheet", "#2563eb"))
            .appearance(ThemeAppearance::Dark)
            .child(
                sheet().default_open(true).child(
                    sheet_content().child(
                        sheet_header()
                            .test_id("header")
                            .child(sheet_title().child("Scoped")),
                    ),
                ),
            ),
    )
}

#[test]
fn a_scope_around_the_sheet_reaches_its_panel() {
    let mut app = start::<Scoped>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Scoped"));
    let blue = nsh_core::Color::parse("#2563eb").unwrap().0;
    assert_eq!(common::fill(&app, &panel_selector(&app)), Some(blue));
}

/// `showCloseButton={false}`: no "×", and the header keeps no room for it.
#[component]
fn NoClose() -> impl IntoElement {
    sheet().default_open(true).child(
        sheet_content().show_close_button(false).child(
            sheet_header()
                .test_id("header")
                .child(sheet_title().test_id("title").child("Plain")),
        ),
    )
}

#[test]
fn without_the_close_button_there_is_no_x() {
    let mut app = start::<NoClose>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Plain"));
    assert!(!app.screen().matches("role:button[Close]").unwrap());
    let header = bounds(&app, "id:header");
    let title = bounds(&app, "id:title");
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        header.origin.x.0 + header.size.width.0 - 16.0,
        "its padding only"
    );
}

/// From TSX, a library `Button` as the trigger opens it; its `SheetClose`
/// closes it.
#[test]
fn from_tsx_a_button_trigger_opens_it() {
    let mut app = common::start_tsx("tests/tsx/sheet.tsx", true);
    for _ in 0..2 {
        open(&mut app);
        app.press("role:button[Cancel]").unwrap();
        gone(&mut app);
    }
}

/// From TSX the content is made a commit after the sheet: opened by a
/// press (the first time and again) or by the keyboard, it is named
/// by its title and its first control has the focus (Return presses its
/// `SheetClose`).
#[test]
fn from_tsx_it_opens_named_with_its_first_control_focused() {
    for by_keyboard in [false, true] {
        let mut app = common::start_tsx("tests/tsx/sheet.tsx", true);
        for _ in 0..if by_keyboard { 1 } else { 2 } {
            if by_keyboard {
                app.press_key("Tab").unwrap();
                app.press_key("Enter").unwrap();
                app.run_for(Duration::from_millis(500)).unwrap();
                assert!(app.shows("Make changes to your profile here."));
            } else {
                open(&mut app);
            }
            assert!(
                app.screen().matches("role:dialog[Profile]").unwrap(),
                "named by its title (by keyboard: {by_keyboard})"
            );
            app.press_key("Enter").unwrap();
            gone(&mut app);
        }
    }
}

/// A 390 × 844 phone with a status bar (47) and a home indicator (34).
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

/// Shows a software keyboard 336 high: its top at 508 on the phone.
fn keyboard(app: &mut Headless) {
    app.set_environment("keyboard", |e| e.keyboard_height = px(336.0))
        .unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
}

fn bottom_of(b: nsh_core::geometry::Bounds<Points>) -> f32 {
    b.origin.y.0 + b.size.height.0
}

/// On a phone, a side panel keeps its content inside the safe area: the
/// header below the status bar, the "×" on the title's line there, the
/// footer above the home indicator. With the keyboard up its content ends
/// right above the keyboard, with no home indicator's room left between.
#[test]
fn on_a_phone_it_keeps_inside_the_safe_area_and_above_the_keyboard() {
    let mut app = phone::<Right>();
    open(&mut app);
    let panel = panel(&app);
    assert_eq!((panel.origin.y.0, panel.size.height.0), (0.0, 844.0));
    assert_eq!(bounds(&app, "id:header").origin.y.0, 47.0);
    assert_eq!(bounds(&app, "role:button[Close]").origin.y.0, 47.0 + 20.0);
    assert_eq!(
        bottom_of(bounds(&app, "role:button[Cancel]")),
        844.0 - 34.0 - 16.0
    );
    keyboard(&mut app);
    assert_eq!(bottom_of(bounds(&app, "role:button[Cancel]")), 508.0 - 16.0);
    assert_eq!(bounds(&app, "id:header").origin.y.0, 47.0);
}

#[test]
fn at_the_bottom_of_a_phone_it_stands_on_the_keyboard() {
    let mut app = phone::<Bottom>();
    open(&mut app);
    assert_eq!(bottom_of(panel(&app)), 844.0);
    assert_eq!(
        bottom_of(bounds(&app, "role:button[Cancel]")),
        844.0 - 34.0 - 16.0
    );
    keyboard(&mut app);
    assert_eq!(bottom_of(bounds(&app, "role:button[Cancel]")), 508.0 - 16.0);
}

/// A sheet at `side` whose body (900 high) is longer than the window, in a
/// `Scroll` with `flex-auto`.
fn long(side: Placement) -> impl IntoElement {
    sheet().default_open(true).child(
        sheet_content()
            .side(side)
            .child(
                sheet_header()
                    .test_id("header")
                    .child(sheet_title().child("Long"))
                    .child(sheet_description().child("Make changes to your profile here.")),
            )
            .child(
                scroll()
                    .test_id("body")
                    .flex_auto()
                    .child(view().h(px(900.0))),
            )
            .child(
                sheet_footer()
                    .test_id("footer")
                    .child(sheet_close().child("Done")),
            ),
    )
}

#[component]
fn LongRight() -> impl IntoElement {
    long(Placement::Right)
}

#[component]
fn LongTop() -> impl IntoElement {
    long(Placement::Top)
}

#[component]
fn LongBottom() -> impl IntoElement {
    long(Placement::Bottom)
}

/// The header, the "×" and the footer on the screen, the body between
/// them scrolling.
fn assert_fits(app: &Headless, top: f32, bottom: f32) {
    let header = bounds(app, "id:header");
    let close = bounds(app, "role:button[Close]");
    let body = bounds(app, "id:body");
    let footer = bounds(app, "id:footer");
    assert!(header.origin.y.0 >= top, "{header:?}");
    assert!(close.origin.y.0 >= top, "{close:?}");
    assert!(
        body.size.height.0 > 0.0 && body.size.height.0 < 900.0,
        "{body:?}"
    );
    assert!(bottom_of(header) <= body.origin.y.0);
    assert!(bottom_of(body) <= footer.origin.y.0);
    assert!(bottom_of(footer) <= bottom, "{footer:?}");
}

#[test]
fn a_long_body_scrolls_between_the_header_and_the_footer() {
    let mut app = start::<LongRight>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_fits(&app, 0.0, 600.0);
    assert_eq!(bottom_of(bounds(&app, "id:footer")), 600.0);
}

/// A bottom panel is no taller than the window below its status bar and
/// above the keyboard; a top one no taller than the window above the
/// keyboard, its content below the status bar.
#[test]
fn a_long_top_or_bottom_panel_keeps_its_header_on_the_screen() {
    let mut app = phone::<LongBottom>();
    app.run_for(Duration::from_millis(500)).unwrap();
    let panel = panel(&app);
    assert_eq!((panel.origin.y.0, bottom_of(panel)), (47.0, 844.0));
    assert_fits(&app, 47.0, 844.0 - 34.0);
    keyboard(&mut app);
    let panel = self::panel(&app);
    assert_eq!((panel.origin.y.0, bottom_of(panel)), (47.0, 508.0 + 34.0));
    assert_fits(&app, 47.0, 508.0);

    let mut app = phone::<LongTop>();
    app.run_for(Duration::from_millis(500)).unwrap();
    let panel = self::panel(&app);
    assert_eq!((panel.origin.y.0, bottom_of(panel)), (0.0, 844.0));
    assert_fits(&app, 47.0, 844.0);
    keyboard(&mut app);
    assert_eq!(bottom_of(self::panel(&app)), 508.0);
    assert_fits(&app, 47.0, 508.0);
}

/// The edges are physical: in a right-to-left layout a `right` sheet is
/// still at the right, its "×" at its top right; a `left` one at the left.
#[test]
fn in_a_right_to_left_layout_the_edges_stay() {
    let mut app = common::start_rtl::<Right>();
    open(&mut app);
    let panel = panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (416.0, 384.0));
    let close = bounds(&app, "role:button[Close]");
    assert_eq!(800.0 - (close.origin.x.0 + 16.0), 16.0);
    assert_eq!(close.origin.y.0, 20.0);

    let mut app = common::start_rtl::<Left>();
    open(&mut app);
    let panel = self::panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (0.0, 384.0));
}

/// A sheet whose app moves it from the right to the bottom while open.
#[component]
fn Moving() -> impl IntoElement {
    let side = signal(Placement::Right);
    sheet().trigger(button().child("Open")).child(
        sheet_content()
            .side(move || side.get())
            .child(
                sheet_header()
                    .test_id("header")
                    .child(sheet_title().child("Moving")),
            )
            .child(
                button()
                    .on_press(move |_: &_| side.set(Placement::Bottom))
                    .child("To the bottom"),
            ),
    )
}

/// The side is read as the panel is laid out: changed while open, the
/// panel moves to the new edge and its slide follows it.
#[test]
fn the_side_can_change_while_it_is_open() {
    let mut app = start::<Moving>(true);
    let graph = watch_graph(&mut app);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert_eq!(panel(&app).origin.x.0, 416.0);
    app.press("role:button[To the bottom]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    let panel = panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (0.0, 800.0));
    assert_eq!(bottom_of(panel), 600.0);
    let id = app.screen().id(&panel_selector(&app)).unwrap();
    let g = graph.lock().unwrap();
    let x = g.transform(id, TransformKind::TranslateX).unwrap();
    let y = g.transform(id, TransformKind::TranslateY).unwrap();
    assert_eq!(g.slide(x).0, 0.0);
    assert_eq!(g.slide(y).0, panel.size.height.0);
}

/// A wider sheet: a fixed width with the maximum lifted.
#[component]
fn Wide() -> impl IntoElement {
    sheet().default_open(true).child(
        sheet_content().class("w-[480px] sm:max-w-none").child(
            sheet_header()
                .test_id("header")
                .child(sheet_title().child("Wide")),
        ),
    )
}

#[test]
fn a_fixed_width_with_no_maximum_widens_it() {
    let mut app = start::<Wide>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    let panel = panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (320.0, 480.0));
}

/// A theme that moves the "×" further in (`sheet-close-offset: 32`): the
/// header's end follows it.
#[component]
fn FarClose() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("sheet-close-offset", 32))
        .child(
            sheet().default_open(true).child(
                sheet_content().child(
                    sheet_header().test_id("header").child(
                        sheet_title()
                            .test_id("title")
                            .child("A title long enough to reach the close button and wrap"),
                    ),
                ),
            ),
        )
}

#[test]
fn the_header_leaves_room_for_the_close_button_where_it_is() {
    let mut app = start::<FarClose>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    let close = bounds(&app, "role:button[Close]");
    assert_eq!(800.0 - (close.origin.x.0 + 16.0), 32.0);
    let title = bounds(&app, "id:title");
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        close.origin.x.0 - 8.0
    );
}

/// The field a sheet holds in the Escape tests.
#[derive(Clone, Copy)]
enum Field {
    Input,
    Textarea,
    /// A `Select` before an `Input`.
    Select,
}

/// A sheet holding `field`, writing down the field's keys and blur and the
/// sheet's events; `close_on_escape` its `closeOnEscape`.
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
    };
    view()
        .pt(px(40.0))
        .pl(px(40.0))
        .items_start()
        .child(
            sheet()
                .trigger(button().child("Open"))
                .close_on_escape(close_on_escape)
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(open, reason) = e {
                        note(format!("change:{open}:{reason:?}"));
                    }
                })
                .on_cancel(move || note("cancel".into()))
                .on_close(move || note("close".into()))
                .child(
                    sheet_content()
                        .child(sheet_header().child(sheet_title().child("Rename")))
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

/// Opens the sheet and types into its field.
fn open_and_type(app: &mut Headless) {
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    app.type_text("label:Name", "Ada").unwrap();
}

/// With the focus in an `Input`, one Escape closes the sheet, one
/// `onCancel`: the field does not take it (Dialog's "Dismissal").
#[test]
fn one_escape_in_an_input_closes_the_sheet() {
    let mut app = start::<WithField>(true);
    open_and_type(&mut app);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Rename"), "the first Escape closes it");
    app.wait_for(
        "text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel,change:false:Cancel,close",
    )
    .unwrap();
}

/// The same from a `Textarea`.
#[test]
fn one_escape_in_a_textarea_closes_the_sheet() {
    let mut app = start::<WithTextarea>(true);
    open_and_type(&mut app);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Rename"), "the first Escape closes it");
    app.wait_for(
        "text:log:change:true:TriggerPress,key:A,key:d,key:a,cancel,change:false:Cancel,close",
    )
    .unwrap();
}

/// With `closeOnEscape` false, Escape in the field is reported in
/// `onCancel` and the sheet stays, the field keeping the focus.
#[test]
fn escape_in_a_field_of_a_sheet_kept_open_only_reports_it() {
    let mut app = start::<KeptWithField>(true);
    open_and_type(&mut app);
    for log in ["cancel", "cancel,cancel"] {
        app.press_key("Escape").unwrap();
        app.run_for(Duration::from_millis(600)).unwrap();
        assert!(app.shows("Rename"), "it stays open");
        // The field heard no Escape and kept the focus (no blur).
        app.wait_for(&format!(
            "text:log:change:true:TriggerPress,key:A,key:d,key:a,{log}"
        ))
        .unwrap();
    }
}

/// A `Select`'s list open in the sheet takes the first Escape; the next,
/// from the sheet's field, closes the sheet.
#[test]
fn escape_closes_a_select_in_the_sheet_first() {
    let mut app = start::<WithSelect>(true);
    app.press("role:button[Open]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    app.press("label:Fruit").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.screen().matches("role:option[Banana]").unwrap());
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.screen().matches("role:option[Banana]").unwrap(),
        "the list closed"
    );
    assert!(app.shows("Rename"), "the sheet stays");
    app.type_text("label:Name", "Ada").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Rename"), "the next Escape closes the sheet");
    app.wait_for("text:log:change:true:TriggerPress,cancel,change:false:Cancel,close")
        .unwrap();
}

/// From TSX: one Escape in a sheet's `Textarea` closes it.
#[test]
fn from_tsx_one_escape_in_its_field_closes_it() {
    let mut app = common::start_tsx("tests/tsx/escape_from_field.tsx", true);
    app.press("role:button[Edit notes]").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(app.shows("Notes"));
    app.type_text("label:Note", "Ada").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(600)).unwrap();
    assert!(!app.shows("Notes"), "one Escape closes it");
}

/// `sheet-close-button-visible` 0 leaves the "×" out of a sheet whose
/// `showCloseButton` is left out.
#[component]
fn HostNoClose() -> impl IntoElement {
    theme_scope()
        .tokens(ScopeTokens::new().set("sheet-close-button-visible", 0))
        .child(
            sheet().default_open(true).child(
                sheet_content().child(
                    sheet_header()
                        .test_id("header")
                        .child(sheet_title().test_id("title").child("Plain")),
                ),
            ),
        )
}

#[test]
fn sheet_close_button_0_leaves_the_x_out() {
    let mut app = start::<HostNoClose>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Plain"));
    assert!(!app.screen().matches("role:button[Close]").unwrap());
}

/// A sheet under `sheet-close-button-visible` `token`, its content's
/// `showCloseButton` `prop` (left out for `None`).
fn close_case(token: &'static str, prop: Option<bool>) -> impl IntoElement {
    let content = sheet_content().child(sheet_title().child("Plain"));
    let content = match prop {
        Some(p) => content.show_close_button(p),
        None => content,
    };
    theme_scope()
        .tokens(ScopeTokens::new().set("sheet-close-button-visible", token))
        .child(sheet().default_open(true).child(content))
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
    let mut app = start::<C>(true);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Plain"));
    app.screen().matches("role:button[Close]").unwrap()
}

/// The "×" is the host's convention: `showCloseButton` left out follows
/// `sheet-close-button-visible`, `false` takes the "×" away, and `true`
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

/// A sheet at `side`, open, under `tokens`, swiped closed or not, with a
/// grabber asked for or not, writing down its events.
fn new_look(
    side: Placement,
    tokens: ScopeTokens,
    close_on_swipe: bool,
    grabber: bool,
) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let open = signal(true);
    theme_scope()
        .tokens(tokens)
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(
            sheet()
                .open(move || Some(open.get()))
                .close_on_swipe(close_on_swipe)
                .on_open_change(move |e: &SheetEvent| {
                    if let SheetEvent::OpenChange(next, reason) = e {
                        let entry = format!("change:{next}:{reason:?}");
                        log.update(|l| l.push(entry));
                        open.set(*next);
                    }
                })
                .on_cancel(move || log.update(|l| l.push("cancel".into())))
                .child(
                    sheet_content()
                        .side(side)
                        .grabber(grabber)
                        .child(
                            sheet_header()
                                .test_id("header")
                                .child(sheet_title().test_id("title").child("Pick one")),
                        )
                        .child(view().h(px(120.0)).child(text("List")))
                        .child(
                            sheet_footer()
                                .test_id("footer")
                                .child(button().child("Confirm"))
                                .child(sheet_close().child("Cancel")),
                        ),
                ),
        )
}

fn rounded() -> ScopeTokens {
    ScopeTokens::new().set("sheet-radius", 20)
}

#[component]
fn RoundBottom() -> impl IntoElement {
    new_look(Placement::Bottom, rounded(), false, false)
}

#[component]
fn RoundTop() -> impl IntoElement {
    new_look(Placement::Top, rounded(), false, false)
}

#[component]
fn RoundLeft() -> impl IntoElement {
    new_look(Placement::Left, rounded(), false, false)
}

#[component]
fn RoundRight() -> impl IntoElement {
    new_look(Placement::Right, rounded(), false, false)
}

#[component]
fn SquareBottom() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), false, false)
}

/// The panel's corners as the host last got them: top left, top right,
/// bottom right, bottom left (the plain radius where a corner has none).
fn corners<C: Component<Props = ()>>(desktop: bool) -> [f32; 4] {
    let (mut app, styles) = common::start_styled::<C>(desktop);
    app.run_for(Duration::from_millis(500)).unwrap();
    let style = common::style(&app, &styles, &panel_selector(&app));
    let c = style.corner_radius;
    let r = |v: Option<Points>| v.map_or(style.border_radius.0, |p| p.0);
    [
        r(c.top_left),
        r(c.top_right),
        r(c.bottom_right),
        r(c.bottom_left),
    ]
}

/// `sheet-radius` rounds the corners away from the panel's edge (a bottom
/// panel's top ones, a top one's bottom ones, a side panel's inner ones);
/// by default (0) they stay square.
#[test]
fn sheet_radius_rounds_the_corners_away_from_the_edge() {
    assert_eq!(corners::<SquareBottom>(true), [0.0; 4]);
    assert_eq!(corners::<RoundBottom>(true), [20.0, 20.0, 0.0, 0.0]);
    assert_eq!(corners::<RoundTop>(true), [0.0, 0.0, 20.0, 20.0]);
    assert_eq!(corners::<RoundLeft>(true), [0.0, 20.0, 20.0, 0.0]);
    assert_eq!(corners::<RoundRight>(true), [20.0, 0.0, 0.0, 20.0]);
}

#[component]
fn GrabberSwipe() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), true, true)
}

#[component]
fn GrabberNoSwipe() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), false, true)
}

#[component]
fn GrabberRight() -> impl IntoElement {
    new_look(Placement::Right, ScopeTokens::new(), true, true)
}

#[component]
fn SwipeNoGrabber() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), true, false)
}

/// The grabber's bounds: the 36 × 4 view, if there is one.
fn grabber_bar(app: &Headless) -> Option<nsh_core::geometry::Bounds<Points>> {
    app.screen()
        .layout_nodes()
        .iter()
        .find(|n| n.bounds.size.width.0 == 36.0 && n.bounds.size.height.0 == 4.0)
        .map(|n| bounds(app, &format!("view:{}", n.id)))
}

fn opened<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut app = start::<C>(desktop);
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.shows("Pick one"));
    app
}

/// `grabber` draws a 36 × 4 bar in `sheet-grabber`, centered 6 below the
/// panel's top in a band as tall as `sheet-padding` that takes the panel's
/// gap's place: the header starts 16 lower, and the "×" moves down with
/// its title. Only at the bottom of a sheet that `closeOnSwipe` lets the
/// user swipe closed.
#[test]
fn the_grabber_shows_only_on_a_bottom_sheet_that_swipes_closed() {
    let app = opened::<SwipeNoGrabber>(true);
    assert!(grabber_bar(&app).is_none(), "not asked for");
    let panel_top = panel(&app).origin.y.0;
    let header_without = bounds(&app, "id:header").origin.y.0 - panel_top;
    let close_without = bounds(&app, "role:button[Close]").origin.y.0 - panel_top;

    let app = opened::<GrabberSwipe>(true);
    let panel = panel(&app);
    let bar = grabber_bar(&app).expect("a grabber");
    assert_eq!(bar.origin.x.0, (800.0 - 36.0) / 2.0);
    assert_eq!(
        bar.origin.y.0 - panel.origin.y.0,
        1.0 + 6.0,
        "below the 1 edge"
    );
    assert_eq!(
        bounds(&app, "id:header").origin.y.0 - panel.origin.y.0,
        header_without + 16.0
    );
    assert_eq!(
        bounds(&app, "role:button[Close]").origin.y.0 - panel.origin.y.0,
        close_without + 16.0
    );

    assert!(
        grabber_bar(&opened::<GrabberNoSwipe>(true)).is_none(),
        "no swipe"
    );
    assert!(
        grabber_bar(&opened::<GrabberRight>(true)).is_none(),
        "not at the bottom"
    );
}

#[component]
fn GrabberColored() -> impl IntoElement {
    new_look(
        Placement::Bottom,
        ScopeTokens::new().set("sheet-grabber", "#ff0000"),
        true,
        true,
    )
}

#[test]
fn the_grabber_takes_its_color_from_sheet_grabber() {
    let app = opened::<GrabberColored>(true);
    let bar = app
        .screen()
        .layout_nodes()
        .iter()
        .find(|n| n.bounds.size.width.0 == 36.0 && n.bounds.size.height.0 == 4.0)
        .map(|n| n.id)
        .unwrap();
    assert_eq!(
        common::fill(&app, &format!("view:{bar}")),
        common::css("#ff0000")
    );
}

#[component]
fn BigClose() -> impl IntoElement {
    new_look(
        Placement::Right,
        ScopeTokens::new()
            .set("sheet-close-icon-size", 20)
            .set("sheet-close-foreground", "#ff0000"),
        false,
        false,
    )
}

/// `sheet-close-icon-size` sizes the "×" (16 by default: `icon-size-md`),
/// still centered on the title's line and the header leaving it its room;
/// `sheet-close-foreground` colors its icon.
#[test]
fn the_close_buttons_size_and_color_are_tokens() {
    let (mut app, strokes) = common::start_dark::<BigClose>();
    app.run_for(Duration::from_millis(500)).unwrap();
    let close = bounds(&app, "role:button[Close]");
    assert_eq!((close.size.width.0, close.size.height.0), (20.0, 20.0));
    // The title's line is 24: (24 − 20) / 2 below the 16 offset.
    assert_eq!(close.origin.y.0, 18.0);
    assert_eq!(800.0 - (close.origin.x.0 + 20.0), 16.0);
    let title = bounds(&app, "id:title");
    assert_eq!(
        title.origin.x.0 + title.size.width.0,
        close.origin.x.0 - 8.0
    );
    let red = nsh_core::Color::parse("#ff0000").unwrap();
    assert!(
        strokes.lock().unwrap().values().any(|s| *s == Some(red)),
        "the icon strokes in sheet-close-foreground"
    );
}

#[component]
fn FillFooter() -> impl IntoElement {
    new_look(
        Placement::Bottom,
        ScopeTokens::new()
            .set("sheet-footer-layout", 2)
            .set("sheet-footer-gap", 12),
        false,
        false,
    )
}

/// `sheet-footer-layout: 2` lays the footer's buttons in one row sharing
/// the panel's width, `sheet-footer-gap` apart, in their written order.
#[test]
fn a_fill_footer_is_one_row_of_equal_buttons() {
    let app = opened::<FillFooter>(true);
    let confirm = bounds(&app, "role:button[Confirm]");
    let cancel = bounds(&app, "role:button[Cancel]");
    assert_eq!(confirm.origin.y, cancel.origin.y, "one row");
    assert_eq!(confirm.size.width, cancel.size.width, "equal widths");
    assert_eq!(confirm.origin.x.0, 16.0);
    assert_eq!(
        cancel.origin.x.0 - (confirm.origin.x.0 + confirm.size.width.0),
        12.0
    );
    assert_eq!(cancel.origin.x.0 + cancel.size.width.0, 800.0 - 16.0);
}

fn float_tokens() -> ScopeTokens {
    ScopeTokens::new()
        .set("sheet-radius", 20)
        .set("sheet-float-max-width", 560)
}

#[component]
fn Floating() -> impl IntoElement {
    new_look(Placement::Bottom, float_tokens(), false, false)
}

#[component]
fn FloatingRight() -> impl IntoElement {
    new_look(Placement::Right, float_tokens(), false, false)
}

/// A touch screen of `width` × `height`, its bottom safe area 20, keeping
/// every style it sends.
fn touch<C: Component<Props = ()>>(width: f32, height: f32) -> (Headless, common::Styles) {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(width), px(height)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = nsh_core::platform::Os::Ios;
    config.environment.safe_area.bottom = px(20.0);
    let mut app = Headless::start(config).unwrap();
    let styles = common::watch_styles(&mut app);
    app.first_render().unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    (app, styles)
}

/// With `sheet-float-max-width`, on a touch screen in a regular width (a
/// 1024 wide tablet) a bottom panel floats: 560 wide and centered,
/// `sheet-float-gap` (16) above the bottom safe area, every corner
/// `sheet-radius`, an edge all round. Not on a compact phone, nor on a
/// desktop, nor at another edge.
#[test]
fn a_bottom_sheet_floats_on_a_regular_touch_screen() {
    let (app, styles) = touch::<Floating>(1024.0, 768.0);
    let panel = panel(&app);
    assert_eq!(
        (panel.origin.x.0, panel.size.width.0, bottom_of(panel)),
        (232.0, 560.0, 768.0 - 20.0 - 16.0)
    );
    let style = common::style(&app, &styles, &panel_selector(&app));
    assert_eq!(style.border_radius.0, 20.0);
    assert_eq!(style.corner_radius.bottom_left, None);
    // The "×" 16 inside its right edge (1), with no safe area to clear.
    let close = bounds(&app, "role:button[Close]");
    assert_eq!(232.0 + 560.0 - (close.origin.x.0 + 16.0), 1.0 + 16.0);

    let (app, _) = touch::<Floating>(390.0, 844.0);
    let panel = self::panel(&app);
    assert_eq!((panel.origin.x.0, panel.size.width.0), (0.0, 390.0));
    assert_eq!(bottom_of(panel), 844.0, "compact: at the edge");

    let app = opened::<Floating>(true);
    assert_eq!(
        self::panel(&app).size.width.0,
        800.0,
        "desktop: at the edge"
    );

    let (app, _) = touch::<FloatingRight>(1024.0, 768.0);
    let panel = self::panel(&app);
    assert_eq!(
        panel.origin.x.0 + panel.size.width.0,
        1024.0,
        "a side panel stays"
    );
}

#[component]
fn Swiped() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), true, true)
}

#[component]
fn NotSwiped() -> impl IntoElement {
    new_look(Placement::Bottom, ScopeTokens::new(), false, false)
}

#[component]
fn SwipedRight() -> impl IntoElement {
    new_look(Placement::Right, ScopeTokens::new(), true, false)
}

fn drag_down(app: &mut Headless, by: f32) {
    app.drag(
        "id:header",
        point(px(0.0), px(by)),
        nsh_testing::DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
}

/// `closeOnSwipe`: a bottom sheet dragged down past 30% of its height
/// closes (`onCancel`, then `"swipe"`); a short drag puts it back. Without
/// it, or at another edge, a drag closes nothing.
#[test]
fn a_swipe_down_closes_a_bottom_sheet_that_allows_it() {
    let mut app = start::<Swiped>(false);
    app.run_for(Duration::from_millis(500)).unwrap();
    drag_down(&mut app, 10.0);
    assert!(app.shows("Pick one"), "a short drag");
    app.wait_for("text:log:").unwrap();
    drag_down(&mut app, 250.0);
    assert!(!app.shows("Pick one"));
    app.wait_for("text:log:cancel,change:false:Swipe").unwrap();

    for mut app in [start::<NotSwiped>(false), start::<SwipedRight>(false)] {
        app.run_for(Duration::from_millis(500)).unwrap();
        drag_down(&mut app, 250.0);
        assert!(app.shows("Pick one"));
        app.wait_for("text:log:").unwrap();
    }
}
