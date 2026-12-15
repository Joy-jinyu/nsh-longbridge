//! `Accordion` in a headless engine: one item open at a time or several,
//! an open item closing again, disabled items and accordions, the keyboard,
//! what screen readers get, the reveal on `accordion-duration`'s spring and
//! none with reduced motion or `accordion-animate: 0`, the panel's clip
//! (only while it springs), the chevron's turn,
//! the dividers (none on the last item, the app's class removing one, a
//! scope's color reaching them), the trigger's height and the app's class
//! over it, the content's padding, and the TSX face.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, css, light, size, start_tsx};
use nsh_core::{
    LayoutCurve, MountItem, NodeId, Size as Viewport, ViewStyle, element::Spring, platform::Os,
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ScopeTokens, accordion, accordion_item, accordion_panel, accordion_trigger,
    components::accordion::ACCORDION_BORDER, theme_scope,
};
use nsh_testing::Headless;

#[derive(Clone, PartialEq, Props)]
struct HarnessProps {
    multiple: bool,
    disabled: bool,
    /// Scoped tokens around the accordion, as `name=value`.
    tokens: Vec<String>,
    /// The first item's trigger class.
    trigger_class: Option<String>,
    /// The second item's class.
    item_class: Option<String>,
}

const ITEMS: [(&str, &str, bool); 3] = [
    ("shipping", "Shipping", false),
    ("returns", "Returns", false),
    ("billing", "Billing", true),
];

/// A button, an accordion of three items (the third disabled), each a
/// trigger over a 30-point panel, and a button after it; the app's value
/// as `open:…` and the number of changes as `changes:…`.
#[component]
fn Harness(props: HarnessProps) -> impl IntoElement {
    let value = signal(Vec::<SharedString>::new());
    let changes = signal(0u32);
    let pressed = signal("none");
    let (trigger_class, item_class) = (props.trigger_class.clone(), props.item_class.clone());
    let item = move |(id, title, disabled): (&'static str, &'static str, bool)| {
        let trigger = accordion_trigger()
            .test_id(format!("trigger-{id}"))
            .child(title);
        let trigger = match (id, &trigger_class) {
            ("shipping", Some(class)) => trigger.class(Some(SharedString::from(class.clone()))),
            _ => trigger,
        };
        let item = accordion_item()
            .test_id(&format!("item-{id}"))
            .value(id)
            .disabled(disabled)
            .child(trigger)
            .child(
                accordion_panel().test_id(&format!("panel-{id}")).child(
                    view()
                        .test_id(&format!("content-{id}"))
                        .h(px(30.0))
                        .child(text(format!("{title} details"))),
                ),
            );
        match (id, &item_class) {
            ("returns", Some(class)) => item.app_class(Some(SharedString::from(class.clone()))),
            _ => item,
        }
    };
    let accordion = accordion()
        .test_id("accordion")
        .value(value)
        .multiple(props.multiple)
        .disabled(props.disabled)
        .on_change(move |next: &Vec<SharedString>| {
            changes.update(|n| *n += 1);
            value.set(next.clone());
        })
        .w(px(320.0))
        .child(item(ITEMS[0]))
        .child(item(ITEMS[1]))
        .child(item(ITEMS[2]));
    let tokens = props
        .tokens
        .iter()
        .fold(ScopeTokens::new(), |tokens, entry| {
            let (name, value) = entry.split_once('=').unwrap();
            tokens.set(name, value.to_owned())
        });
    let scoped = !props.tokens.is_empty();
    view()
        .items_start()
        .child(
            view()
                .on_press(move || pressed.set("before"))
                .child(text("Before")),
        )
        .child(if !scoped {
            accordion.into_element()
        } else {
            theme_scope().tokens(tokens).child(accordion).into_element()
        })
        .child(
            view()
                .h(px(20.0))
                .on_press(move || pressed.set("after"))
                .child(text("After")),
        )
        .child(text(move || format!("open:{}", value.get().join(","))))
        .child(text(move || format!("changes:{}", changes.get())))
        .child(text(move || format!("pressed:{}", pressed.get())))
}

/// The items of each step's batches, and every view's last style.
#[derive(Clone, Default)]
struct Seen {
    items: Arc<Mutex<Vec<MountItem>>>,
    styles: Arc<Mutex<HashMap<NodeId, ViewStyle>>>,
}

struct App {
    app: Headless,
    seen: Seen,
}

impl std::ops::Deref for App {
    type Target = Headless;
    fn deref(&self) -> &Headless {
        &self.app
    }
}

impl std::ops::DerefMut for App {
    fn deref_mut(&mut self) -> &mut Headless {
        &mut self.app
    }
}

impl App {
    /// The items that came since the last call.
    fn take(&self) -> Vec<MountItem> {
        std::mem::take(&mut *self.seen.items.lock().unwrap())
    }

    /// Presses the trigger titled `title` and returns the items that came.
    fn toggle(&mut self, title: &str) -> Vec<MountItem> {
        self.take();
        self.app.press(&format!("role:button[{title}]")).unwrap();
        self.take()
    }

    /// The style the host last got for `selector`.
    fn style(&self, selector: &str) -> ViewStyle {
        let id = self.app.screen().id(selector).unwrap();
        self.seen.styles.lock().unwrap()[&id].clone()
    }

    /// Whether the view with the test id `id` clips its children, as the
    /// host last got its style (a view whose style never came does not).
    fn clips(&self, id: &str) -> bool {
        let node = self
            .app
            .screen()
            .layout_nodes()
            .into_iter()
            .find(|n| n.test_id.as_deref() == Some(id))
            .unwrap_or_else(|| panic!("no view `{id}`"))
            .id;
        self.seen
            .styles
            .lock()
            .unwrap()
            .get(&node)
            .is_some_and(|s| s.overflow_hidden)
    }

    /// How many views are turned half a turn (an open item's chevron).
    fn turned(&self) -> usize {
        self.seen
            .styles
            .lock()
            .unwrap()
            .values()
            .filter(|s| format!("{:?}", s.transform).contains("180"))
            .count()
    }
}

fn start_with(props: HarnessProps, reduce_motion: bool) -> App {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root_with::<Harness>(move || {
            props.clone()
        }))
    };
    config.environment.os = Os::MacOs;
    config.environment.reduce_motion = reduce_motion;
    let mut app = Headless::start(config).unwrap();
    let seen = Seen::default();
    let into = seen.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::ViewStyle { id, style } = item {
                into.styles.lock().unwrap().insert(*id, (**style).clone());
            }
        }
        into.items
            .lock()
            .unwrap()
            .extend(batch.items.iter().cloned());
    });
    app.first_render().unwrap();
    app.wait_for("Shipping").unwrap();
    App { app, seen }
}

fn start(props: HarnessProps) -> App {
    start_with(props, false)
}

/// Whether `items` animate the commit's frames on `spring`.
fn reveals_on(items: &[MountItem], spring: Spring) -> bool {
    items.iter().any(|i| {
        matches!(i, MountItem::LayoutAnimation(a)
            if a.update.is_some_and(|u| u.curve == LayoutCurve::Spring(spring)))
    })
}

fn any_layout_animation(items: &[MountItem]) -> bool {
    items
        .iter()
        .any(|i| matches!(i, MountItem::LayoutAnimation(_)))
}

fn removes(items: &[MountItem]) -> bool {
    items
        .iter()
        .any(|i| matches!(i, MountItem::Remove { .. } | MountItem::Delete { .. }))
}

#[test]
fn one_item_opens_at_a_time_and_an_open_one_closes() {
    let mut app = start(HarnessProps::default());
    assert!(!app.shows("Shipping details"), "closed at first");
    app.toggle("Shipping");
    app.wait_for("text:open:shipping").unwrap();
    assert!(app.shows("Shipping details"));
    app.toggle("Returns");
    app.wait_for("text:open:returns").unwrap();
    assert!(app.shows("Returns details"));
    app.toggle("Returns");
    app.wait_for("text:open:").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.shows("Returns details"));
    assert!(!app.shows("Shipping details"));
    app.wait_for("text:changes:3").unwrap();
}

#[test]
fn with_multiple_several_items_stay_open() {
    let mut app = start(HarnessProps {
        multiple: true,
        ..HarnessProps::default()
    });
    app.toggle("Returns");
    app.toggle("Shipping");
    app.wait_for("text:open:returns,shipping").unwrap();
    assert!(app.shows("Shipping details"));
    assert!(app.shows("Returns details"));
}

#[test]
fn disabled_items_and_accordions_take_no_presses() {
    let mut app = start(HarnessProps::default());
    assert!(!app.screen().enabled("role:button[Billing]").unwrap());
    assert!(app.screen().enabled("role:button[Shipping]").unwrap());
    let _ = app.press("role:button[Billing]");
    app.run_for(Duration::from_millis(50)).unwrap();
    app.wait_for("text:changes:0").unwrap();
    // Dimmed.
    assert!(app.style("role:button[Billing]").opacity < 1.0);
    assert_eq!(app.style("role:button[Shipping]").opacity, 1.0);

    let app = start(HarnessProps {
        disabled: true,
        ..HarnessProps::default()
    });
    for (_, title, _) in ITEMS {
        assert!(
            !app.screen()
                .enabled(&format!("role:button[{title}]"))
                .unwrap()
        );
    }
}

#[test]
fn screen_readers_hear_a_group_of_headings_buttons_and_regions() {
    let mut app = start(HarnessProps::default());
    let screen = app.screen();
    assert_eq!(screen.count("role:group").unwrap(), 1);
    assert_eq!(screen.count("role:header").unwrap(), 3);
    assert_eq!(
        screen.accessibility_level("role:header >> nth=0").unwrap(),
        Some(3)
    );
    assert!(
        screen
            .matches("role:header >> role:button[Shipping]")
            .unwrap()
    );
    let state = screen.accessibility_state("role:button[Shipping]").unwrap();
    assert_eq!(state.expanded, Some(false));
    assert_eq!(screen.count("role:region").unwrap(), 0);
    app.toggle("Shipping");
    app.wait_for("text:open:shipping").unwrap();
    let screen = app.screen();
    let state = screen.accessibility_state("role:button[Shipping]").unwrap();
    assert_eq!(state.expanded, Some(true));
    assert_eq!(screen.count("role:region").unwrap(), 1);
}

#[test]
fn tab_reaches_each_trigger_and_space_or_return_presses_it() {
    let mut app = start(HarnessProps::default());
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:pressed:before").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:open:shipping").unwrap();
    app.press_key("tab").unwrap();
    app.press_key("space").unwrap();
    app.wait_for("text:open:returns").unwrap();
    // The disabled third is no stop.
    app.press_key("tab").unwrap();
    app.press_key("enter").unwrap();
    app.wait_for("text:pressed:after").unwrap();
}

#[test]
fn the_content_springs_on_the_accordion_duration_and_stays_until_closed() {
    let mut app = start(HarnessProps::default());
    // `accordion-duration`: `duration` × 4/3.
    let spring = Spring::new(200.0);
    let opened = app.toggle("Shipping");
    assert!(reveals_on(&opened, spring), "{opened:#?}");
    assert!(app.shows("Shipping details"));
    let closed = app.toggle("Shipping");
    assert!(reveals_on(&closed, spring));
    assert!(!removes(&closed), "kept while its panel closes");
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(removes(&app.take()), "out once closed");
}

#[test]
fn an_open_panel_clips_only_while_it_springs() {
    let mut app = start(HarnessProps::default());
    app.toggle("Shipping");
    assert!(app.clips("panel-shipping"), "clipped while it opens");
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(
        !app.clips("panel-shipping"),
        "a line drawn past its box shows once open"
    );
    app.toggle("Shipping");
    assert!(app.clips("panel-shipping"), "clipped again as it closes");
    // Opened again before the last opening settled: unclipped only once
    // the latest one has.
    app.toggle("Shipping");
    app.run_for(Duration::from_millis(100)).unwrap();
    app.toggle("Shipping");
    app.toggle("Shipping");
    app.run_for(Duration::from_millis(200)).unwrap();
    assert!(app.clips("panel-shipping"));
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.clips("panel-shipping"));
}

#[test]
fn with_reduced_motion_an_open_panel_does_not_clip() {
    let mut app = start_with(HarnessProps::default(), true);
    app.toggle("Shipping");
    assert!(!app.clips("panel-shipping"));
}

#[test]
fn with_reduced_motion_the_content_comes_and_goes_at_once() {
    let mut app = start_with(HarnessProps::default(), true);
    let opened = app.toggle("Shipping");
    assert!(app.shows("Shipping details"));
    assert!(!any_layout_animation(&opened));
    let closed = app.toggle("Shipping");
    assert!(!any_layout_animation(&closed));
    assert!(removes(&closed), "out at once");
}

#[test]
fn accordion_animate_0_turns_the_reveal_off() {
    let mut app = start(HarnessProps {
        tokens: vec!["accordion-animate=0".into()],
        ..HarnessProps::default()
    });
    let opened = app.toggle("Shipping");
    assert!(app.shows("Shipping details"));
    assert!(!any_layout_animation(&opened));
    let closed = app.toggle("Shipping");
    assert!(removes(&closed), "out at once");
}

#[test]
fn the_chevron_turns_up_while_its_item_is_open() {
    let mut app = start(HarnessProps {
        multiple: true,
        ..HarnessProps::default()
    });
    assert_eq!(app.turned(), 0);
    app.toggle("Shipping");
    app.wait_for("text:open:shipping").unwrap();
    assert_eq!(app.turned(), 1);
    app.toggle("Returns");
    app.wait_for("text:open:shipping,returns").unwrap();
    assert_eq!(app.turned(), 2);
    app.toggle("Shipping");
    app.wait_for("text:open:returns").unwrap();
    assert_eq!(app.turned(), 1);
}

#[test]
fn a_divider_parts_the_items_but_the_last() {
    let app = start(HarnessProps::default());
    for id in ["shipping", "returns"] {
        let s = app.style(&format!("id:item-{id}"));
        assert_eq!(s.borders.widths.bottom.0, 1.0, "{id}");
        assert_eq!(Some(s.borders.colors[2].0), light(ACCORDION_BORDER), "{id}");
    }
    assert_eq!(app.style("id:item-billing").borders.widths.bottom.0, 0.0);
}

#[test]
fn the_apps_class_removes_an_items_divider() {
    let app = start(HarnessProps {
        item_class: Some("border-b-0".into()),
        ..HarnessProps::default()
    });
    assert_eq!(app.style("id:item-shipping").borders.widths.bottom.0, 1.0);
    assert_eq!(app.style("id:item-returns").borders.widths.bottom.0, 0.0);
}

#[test]
fn a_scope_colors_the_dividers() {
    let app = start(HarnessProps {
        tokens: vec!["accordion-border=#2563eb".into()],
        ..HarnessProps::default()
    });
    let s = app.style("id:item-shipping");
    assert_eq!(Some(s.borders.colors[2].0), css("#2563eb"));
}

#[test]
fn a_trigger_is_its_line_and_padding_high_and_the_apps_class_changes_it() {
    let app = start(HarnessProps::default());
    // A 20-point line, 16 above and below.
    assert_eq!(size(&app, "role:button[Shipping]"), (320.0, 52.0));
    let app = start(HarnessProps {
        trigger_class: Some("py-2".into()),
        ..HarnessProps::default()
    });
    assert_eq!(size(&app, "role:button[Shipping]").1, 36.0);
    assert_eq!(size(&app, "role:button[Returns]").1, 52.0);
}

#[test]
fn the_content_is_padded_below() {
    let mut app = start(HarnessProps::default());
    app.toggle("Shipping");
    app.wait_for("text:open:shipping").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    let content = bounds(&app, "id:content-shipping");
    let returns = bounds(&app, "role:button[Returns]");
    // The 30-point content, 16 below it, then the divider.
    assert_eq!(
        returns.origin.y.0 - (content.origin.y.0 + content.size.height.0),
        17.0
    );
}

#[test]
fn from_tsx_strings_are_titles_and_a_press_opens_an_item() {
    let mut app = start_tsx("tests/tsx/accordion.tsx", true);
    app.wait_for("text:open:").unwrap();
    assert!(
        app.screen()
            .matches("role:button[Is it accessible?]")
            .unwrap()
    );
    app.press("role:button[Is it accessible?]").unwrap();
    app.wait_for("text:open:a11y").unwrap();
    assert!(app.shows("Yes. It has the heading and button roles."));
}

#[test]
fn the_triggers_test_id_and_label_reach_the_pressable_row() {
    let mut app = start(HarnessProps::default());
    let screen = app.screen();
    // The id finds the button, not the heading around it.
    assert_eq!(
        screen.id("id:trigger-returns").unwrap(),
        screen.id("role:button[Returns]").unwrap()
    );
    app.press("id:trigger-returns").unwrap();
    app.wait_for("text:open:returns").unwrap();
    let app = start_tsx("tests/tsx/accordion.tsx", true);
    let screen = app.screen();
    assert_eq!(
        screen.id("role:button[Styling]").unwrap(),
        screen.id("id:styled").unwrap()
    );
    assert!(!screen.matches("role:header[Styling]").unwrap());
}

/// Whether the title `words` is underlined.
fn underlined(app: &App, words: &str) -> bool {
    app.screen()
        .span_style(&format!("text:{words}"))
        .unwrap()
        .decoration
        .underline
}

/// A trigger's title underlines under the pointer;
/// `accordion-trigger-hover-underline` 0 leaves it plain.
#[test]
fn the_titles_hover_underline_follows_its_token() {
    for (tokens, expected) in [
        (vec![], true),
        (
            vec!["accordion-trigger-hover-underline=0".to_string()],
            false,
        ),
    ] {
        let mut app = start(HarnessProps {
            tokens,
            ..HarnessProps::default()
        });
        assert!(!underlined(&app, "Shipping"), "plain at rest");
        app.hover("id:trigger-shipping").unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        assert_eq!(underlined(&app, "Shipping"), expected);
    }
}

/// Two accordions, the second under `accordion-trigger-icon-side` 1.
#[component]
fn IconSides() -> impl IntoElement {
    let one = |id: &'static str| {
        accordion().child(
            accordion_item()
                .value(id)
                .child(accordion_trigger().test_id(id).child("Shipping"))
                .child(accordion_panel().child("Two days")),
        )
    };
    view().w(px(320.0)).child(one("end")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("accordion-trigger-icon-side", "1"))
            .child(one("start"))
            .child(
                accordion().child(
                    accordion_item()
                        .value("gapped")
                        .child(
                            accordion_trigger()
                                .test_id("gapped")
                                .class("gap-6")
                                .icon_class("flex")
                                .child("Shipping"),
                        )
                        .child(accordion_panel().child("Two days")),
                ),
            ),
    )
}

/// The laid-out views directly in the trigger `id`, left to right: their x
/// and width.
fn trigger_parts(app: &Headless, id: &str) -> Vec<(f32, f32)> {
    let screen = app.screen();
    let trigger = screen.id(&format!("id:{id}")).unwrap();
    let mut row: Vec<_> = screen
        .layout_nodes()
        .iter()
        .filter(|n| n.parent == trigger && n.bounds.size.width.0 > 0.0)
        .map(|n| (n.bounds.origin.x.0, n.bounds.size.width.0))
        .collect();
    row.sort_by(|a, b| a.0.total_cmp(&b.0));
    row
}

#[test]
fn the_chevron_takes_the_side_accordion_trigger_icon_side_says() {
    let app = common::start::<IconSides>(true);
    let end = trigger_parts(&app, "end");
    let start = trigger_parts(&app, "start");
    assert_eq!((end.len(), start.len()), (2, 2));
    // The chevron, 16 wide, after the title by default; before it with 1,
    // 8 from it.
    assert_eq!(end[1].1, 16.0);
    assert_eq!(start[0].1, 16.0);
    assert_eq!(start[1].0 - (start[0].0 + start[0].1), 8.0);
    // The app's gap is the space between them, as at the end.
    let gapped = trigger_parts(&app, "gapped");
    // The app's `iconClass` (`flex` here) does not show the other side's.
    assert_eq!(gapped.len(), 2, "{gapped:?}");
    assert_eq!(
        gapped[1].0 - (gapped[0].0 + gapped[0].1),
        24.0,
        "{gapped:?}"
    );
}

/// An accordion in a scope whose tokens two buttons change: one a token the
/// chevron does not follow, the other `accordion-trigger-icon-side`.
#[component]
fn LiveSide() -> impl IntoElement {
    let tinted = signal(false);
    let start = signal(false);
    view()
        .w(px(320.0))
        .child(
            theme_scope()
                .tokens(move || {
                    let mut t = ScopeTokens::new();
                    if tinted.get() {
                        t = t.set("primary", "#2563eb");
                    }
                    if start.get() {
                        t = t.set("accordion-trigger-icon-side", "1");
                    }
                    t
                })
                .child(
                    accordion().child(
                        accordion_item()
                            .value("one")
                            .child(accordion_trigger().test_id("live").child("Shipping"))
                            .child(accordion_panel().child("Two days")),
                    ),
                ),
        )
        .child(
            view()
                .test_id("tint")
                .on_press(move || tinted.set(true))
                .w(px(20.0))
                .h(px(20.0)),
        )
        .child(text(move || format!("tinted:{}", tinted.get())))
        .child(
            view()
                .test_id("flip")
                .on_press(move || start.set(true))
                .w(px(20.0))
                .h(px(20.0)),
        )
}

/// The chevron of the trigger `id`: its node and x.
fn chevron(app: &Headless, id: &str) -> (NodeId, f32) {
    let screen = app.screen();
    let trigger = screen.id(&format!("id:{id}")).unwrap();
    screen
        .layout_nodes()
        .iter()
        .find(|n| n.parent == trigger && n.bounds.size.width.0 == 16.0)
        .map(|n| (n.id, n.bounds.origin.x.0))
        .unwrap()
}

/// A theme change that leaves the side alone keeps the chevron the trigger
/// made; one that flips the side makes the other side's.
#[test]
fn the_chevron_is_made_again_only_when_its_side_flips() {
    let mut app = common::start::<LiveSide>(true);
    // The views the host is told to make.
    let made = Arc::new(Mutex::new(0usize));
    let count = made.clone();
    app.observe(move |_, batch| {
        *count.lock().unwrap() += batch
            .items
            .iter()
            .filter(|i| matches!(i, MountItem::Create { .. }))
            .count();
    });
    let (first, _) = chevron(&app, "live");
    app.press("id:tint").unwrap();
    app.wait_for("text:tinted:true").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    // Nothing made: the chevron is kept.
    assert_eq!(*made.lock().unwrap(), 0, "kept");
    assert_eq!(chevron(&app, "live").0, first);
    app.press("id:flip").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(*made.lock().unwrap() > 0, "the start's made");
    assert_eq!(chevron(&app, "live").1, 0.0, "at the start");
}
