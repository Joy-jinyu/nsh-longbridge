//! `Toggle` in a headless engine: a press reports the next value and the
//! toggle shows the one passed back, disabled, what screen readers get,
//! pointer and touch sizes, the pressed and hover fills from the tokens,
//! the outline edge and shadow, an icon alone in a square in both variants,
//! a scoped token reaching the look, and how a press was made and the
//! focus reported.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{fill, light, size, start};
use nsh_core::{Checked, MountItem, NodeId, ViewStyle, prelude::*};
use nsh_longbridge::{
    IconName, PressEvent, ScopeTokens, Size, ToggleVariant,
    components::toggle::{TOGGLE_HOVER, TOGGLE_OUTLINE_HOVER, TOGGLE_PRESSED},
    icon, theme_scope, toggle,
};
use nsh_testing::Headless;

/// A controlled toggle, an outline one, a disabled pressed one and one
/// with a word, each size.
#[component]
fn Toggles() -> impl IntoElement {
    let bold = signal(false);
    let log = signal(Vec::<String>::new());
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .p(px(20.0))
        .child(
            toggle()
                .pressed(bold)
                .on_change(move |p: &bool| {
                    log.update(|l| l.push(format!("change:{p}")));
                    bold.set(*p);
                })
                .accessibility_label("Bold")
                .child(text("B")),
        )
        .child(
            toggle()
                .variant(ToggleVariant::Outline)
                .accessibility_label("Italic")
                .child(text("I")),
        )
        .child(
            toggle()
                .pressed(true)
                .disabled(true)
                .on_change(move |p: &bool| log.update(|l| l.push(format!("locked:{p}"))))
                .accessibility_label("Locked")
                .child(text("L")),
        )
        .child(toggle().child(text("Bookmark")))
        .child(
            toggle()
                .size(Size::Xs)
                .accessibility_label("Xs")
                .child(text("x")),
        )
        .child(
            toggle()
                .size(Size::Lg)
                .accessibility_label("Lg")
                .child(text("x")),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

fn watch_styles(app: &mut Headless) -> Arc<Mutex<HashMap<NodeId, ViewStyle>>> {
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

#[test]
fn a_press_reports_the_next_value_and_shows_the_one_passed_back() {
    let mut app = start::<Toggles>(true);
    app.press("role:button[Bold]").unwrap();
    app.wait_for("text:log:change:true").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:button[Bold]")
            .unwrap()
            .pressed,
        Some(Checked::True)
    );
    app.press("role:button[Bold]").unwrap();
    app.wait_for("text:log:change:true,change:false").unwrap();
}

#[test]
fn space_presses_the_focused_toggle() {
    let mut app = start::<Toggles>(true);
    app.press_key("Tab").unwrap();
    app.press_key("Space").unwrap();
    app.wait_for("text:log:change:true").unwrap();
}

#[test]
fn a_disabled_toggle_reports_nothing_and_keeps_its_on_look() {
    let mut app = start::<Toggles>(true);
    assert!(!app.screen().enabled("role:button[Locked]").unwrap());
    let _ = app.press("role:button[Locked]");
    app.run_for(Duration::from_millis(50)).unwrap();
    assert!(app.shows("log:"));
    assert!(!app.shows("log:locked:false"));
    assert_eq!(fill(&app, "role:button[Locked]"), light(TOGGLE_PRESSED));
}

#[test]
fn screen_readers_get_a_toggle_button() {
    let app = start::<Toggles>(true);
    let screen = app.screen();
    let state = screen.accessibility_state("role:button[Italic]").unwrap();
    assert_eq!(state.pressed, Some(Checked::False));
    // A word names it without a label.
    assert!(screen.matches("role:button[Bookmark]").unwrap());
}

#[test]
fn on_it_takes_the_pressed_fill_and_off_none() {
    let mut app = start::<Toggles>(true);
    assert_eq!(fill(&app, "role:button[Bold]"), None);
    app.press("role:button[Bold]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:button[Bold]"), light(TOGGLE_PRESSED));
}

#[test]
fn the_pointer_over_an_off_toggle_shows_the_hover_fill() {
    let mut app = start::<Toggles>(true);
    app.hover("role:button[Bold]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:button[Bold]"), light(TOGGLE_HOVER));
}

/// Off under the pointer reads lighter than on, in both variants: the
/// hover fills are `muted` / `accent` at 50 %, and the on fill is `accent`,
/// which every preset gives `muted`'s value.
#[test]
fn an_off_toggle_under_the_pointer_does_not_look_on() {
    let mut app = start::<Toggles>(true);
    for name in ["Bold", "Italic"] {
        app.hover(&format!("role:button[{name}]")).unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
        let hover = fill(&app, &format!("role:button[{name}]"));
        assert!(hover.is_some(), "{name}: a hover fill");
        assert_ne!(hover, light(TOGGLE_PRESSED), "{name}");
    }
    assert_eq!(light(TOGGLE_HOVER).map(|c| c & 0xff), Some(0x80));
    assert_eq!(light(TOGGLE_OUTLINE_HOVER).map(|c| c & 0xff), Some(0x80));
}

#[test]
fn sizes_with_a_pointer_and_on_touch_screens() {
    let app = start::<Toggles>(true);
    // A square at least as wide as tall.
    assert_eq!(size(&app, "role:button[Bold]"), (32.0, 32.0));
    assert_eq!(size(&app, "role:button[Xs]").1, 24.0);
    assert_eq!(size(&app, "role:button[Lg]").1, 36.0);
    assert!(size(&app, "role:button[Bookmark]").0 > 32.0);
    let touch = start::<Toggles>(false);
    assert_eq!(size(&touch, "role:button[Bold]"), (40.0, 40.0));
    assert_eq!(size(&touch, "role:button[Xs]").1, 32.0);
    assert_eq!(size(&touch, "role:button[Lg]").1, 48.0);
}

#[test]
fn the_outline_variant_has_an_edge_and_a_shadow() {
    let mut app = start::<Toggles>(true);
    let styles = watch_styles(&mut app);
    // Make its style go out again.
    app.hover("role:button[Italic]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let id = app.screen().id("role:button[Italic]").unwrap();
    let style = styles.lock().unwrap().get(&id).cloned().unwrap();
    assert_eq!(style.border_radius.0, 8.0);
    assert_eq!(style.borders.widths.top.0, 1.0);
    let shadows = style
        .effects
        .as_ref()
        .map(|e| e.box_shadows.len())
        .unwrap_or(0);
    assert_eq!(shadows, 1, "{style:?}");
}

/// An icon alone in a toggle of each variant, at `md` and `lg`. The
/// headless engine does not measure a view inside a text (the label holding
/// the icon), so the label is given the icon's width (16).
#[component]
fn IconToggles() -> impl IntoElement {
    let one = |variant: ToggleVariant, size: Size, label: &'static str| {
        toggle()
            .variant(variant)
            .size(size)
            .accessibility_label(label)
            .label_class(Some("w-4".into()))
            .child(icon().name(IconName::Plus))
    };
    view()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .child(one(ToggleVariant::Default, Size::Md, "Default md"))
        .child(one(ToggleVariant::Outline, Size::Md, "Outline md"))
        .child(one(ToggleVariant::Default, Size::Lg, "Default lg"))
        .child(one(ToggleVariant::Outline, Size::Lg, "Outline lg"))
}

/// The edge of an outline toggle counts in its padding, so an icon alone
/// is as square as in the default variant.
#[test]
fn an_icon_only_outline_toggle_is_a_square_at_md_and_lg() {
    let app = start::<IconToggles>(true);
    assert_eq!(size(&app, "role:button[Default md]"), (32.0, 32.0));
    assert_eq!(size(&app, "role:button[Outline md]"), (32.0, 32.0));
    assert_eq!(size(&app, "role:button[Default lg]"), (36.0, 36.0));
    assert_eq!(size(&app, "role:button[Outline lg]"), (36.0, 36.0));
}

/// A pressed toggle outside and inside a scope that changes
/// `toggle-pressed`.
#[component]
fn Scoped() -> impl IntoElement {
    view()
        .child(
            toggle()
                .pressed(true)
                .accessibility_label("Outside")
                .child(text("O")),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("toggle-pressed", "#2563eb"))
                .child(
                    toggle()
                        .pressed(true)
                        .accessibility_label("Inside")
                        .child(text("I")),
                ),
        )
}

#[test]
fn a_scope_toggle_pressed_reaches_the_fill() {
    let app = start::<Scoped>(true);
    assert_eq!(fill(&app, "role:button[Inside]"), common::css("#2563eb"));
    assert_eq!(fill(&app, "role:button[Outside]"), light(TOGGLE_PRESSED));
}

/// A toggle reporting its presses' data and its focus.
#[component]
fn Reporting() -> impl IntoElement {
    let on = signal(false);
    let seen = signal(String::from("none"));
    let focus = signal(String::from("idle"));
    view()
        .items_start()
        .child(
            toggle()
                .pressed(on)
                .on_change(move |p: &bool| on.set(*p))
                .on_press(move |e: &PressEvent| {
                    seen.set(format!("{:?}:{}", e.pointer_type, e.click_count))
                })
                .on_focus(move || focus.set("focused".into()))
                .on_blur(move || focus.set("blurred".into()))
                .accessibility_label("Bold")
                .child(text("B")),
        )
        .child(toggle().accessibility_label("Italic").child(text("I")))
        .child(text(move || {
            format!("on:{} seen:{} focus:{}", on.get(), seen.get(), focus.get())
        }))
}

#[test]
fn a_press_carries_its_event_and_the_focus_is_reported() {
    let mut app = start::<Reporting>(true);
    app.press("role:button[Bold]").unwrap();
    app.wait_for("text:on:true seen:Some(Mouse):1 focus:idle")
        .unwrap();
    app.run_for(Duration::from_secs(2)).unwrap();
    app.press_key("Tab").unwrap();
    app.wait_for("text:on:true seen:Some(Mouse):1 focus:focused")
        .unwrap();
    app.press_key("Space").unwrap();
    app.wait_for("text:on:false seen:None:0 focus:focused")
        .unwrap();
    app.press_key("Tab").unwrap();
    app.wait_for("text:on:false seen:None:0 focus:blurred")
        .unwrap();
}

/// A toggle with an icon element and a label.
#[component]
fn WithIcon() -> impl IntoElement {
    view().items_start().child(
        toggle()
            .child(icon().test_id("glyph").name(IconName::Tag))
            .child("Bold"),
    )
}

#[test]
fn an_icon_child_sits_beside_the_label_not_in_it() {
    let app = start::<WithIcon>(true);
    common::assert_beside_words(&app, "id:glyph", "Bold");
    common::assert_strut_fits_words(&app, "Bold");
}

/// An off toggle in a disabled `nsh/base` `Toolbar`, and one in an enabled
/// one: the toolbar disables its items, whatever their own `disabled`.
#[component]
fn InToolbars() -> impl IntoElement {
    view()
        .p(px(20.0))
        .child(
            nsh_base::toolbar()
                .accessibility_label("Edit")
                .child(toggle().accessibility_label("Wrap").child(text("W"))),
        )
        .child(
            nsh_base::toolbar()
                .disabled(true)
                .accessibility_label("Format")
                .child(toggle().accessibility_label("Underline").child(text("U"))),
        )
}

/// Disabled by its toolbar, a toggle shows no hover fill, as one disabled
/// by its own prop (NSH matches no `hover:` style on a disabled view).
#[test]
fn a_toggle_disabled_by_its_toolbar_shows_no_hover() {
    let mut app = start::<InToolbars>(true);
    app.hover("role:button[Wrap]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:button[Wrap]"), light(TOGGLE_HOVER));
    assert!(
        app.screen()
            .accessibility_state("role:button[Underline]")
            .unwrap()
            .disabled
    );
    app.hover("role:button[Underline]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "role:button[Underline]"), None);
}

/// Outline toggles, off and on, at the default look and in a scope that
/// fills the off one and colors the on one's edge.
#[component]
fn OutlineStates() -> impl IntoElement {
    let pair = |prefix: &'static str| {
        view()
            .flex_row()
            .gap(px(8.0))
            .child(
                toggle()
                    .variant(ToggleVariant::Outline)
                    .accessibility_label(format!("{prefix}off"))
                    .child(text("O")),
            )
            .child(
                toggle()
                    .variant(ToggleVariant::Outline)
                    .pressed(true)
                    .accessibility_label(format!("{prefix}on"))
                    .child(text("N")),
            )
    };
    view().gap(px(8.0)).child(pair("")).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("toggle-outline", "#f5f5f5")
                    .set("toggle-pressed-border", "#2563eb"),
            )
            .child(pair("Scoped ")),
    )
}

/// The top edge's color of the toggle `label` names.
fn edge(app: &Headless, label: &str) -> u32 {
    app.screen()
        .view_style(&format!("role:button[{label}]"))
        .unwrap()
        .unwrap()
        .border_colors[0]
}

#[test]
fn the_outline_fill_and_the_pressed_edge_are_tokens() {
    use nsh_longbridge::components::toggle::TOGGLE_OUTLINE_BORDER;
    let app = start::<OutlineStates>(true);
    // As before the tokens: no fill while off, the outline edge either way.
    assert_eq!(fill(&app, "role:button[off]"), None);
    assert_eq!(fill(&app, "role:button[on]"), light(TOGGLE_PRESSED));
    assert_eq!(Some(edge(&app, "off")), light(TOGGLE_OUTLINE_BORDER));
    assert_eq!(Some(edge(&app, "on")), light(TOGGLE_OUTLINE_BORDER));
    assert_eq!(
        fill(&app, "role:button[Scoped off]"),
        common::css("#f5f5f5")
    );
    assert_eq!(fill(&app, "role:button[Scoped on]"), light(TOGGLE_PRESSED));
    assert_eq!(Some(edge(&app, "Scoped off")), light(TOGGLE_OUTLINE_BORDER));
    assert_eq!(Some(edge(&app, "Scoped on")), common::css("#2563eb"));
}
