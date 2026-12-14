//! `FilterChip` in a headless engine: its look applied and not, its size,
//! what screen readers get, the clear button (shown under the pointer on
//! desktops, always on touch screens) and its event, and the chip as a
//! popover's trigger: a press opens the popover, the clear button does
//! not.

mod common;

use std::time::Duration;

use common::{bounds, css, fill, light, size, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    ScopeTokens,
    components::filter_chip::{FILTER_CHIP, FILTER_CHIP_APPLIED, FILTER_CHIP_HOVER},
    filter_chip, popover, theme_scope,
};

/// A chip not applied, one applied in a popover's trigger slot that the
/// app clears, and a disabled one, each writing down its events.
#[component]
fn Chips() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let status = signal(Some(SharedString::from("Approved")));
    view()
        .items_start()
        .gap(px(8.0))
        .p(px(40.0))
        .child(
            filter_chip()
                .test_id("owner")
                .label("Owner")
                .on_press(move |_: &_| log.update(|l| l.push("press:owner".into()))),
        )
        .child(
            popover()
                .trigger(
                    filter_chip()
                        .test_id("status")
                        .label("Status")
                        .value_text(move || status.get())
                        .on_clear(move || {
                            log.update(|l| l.push("clear".into()));
                            status.set(None);
                        }),
                )
                .child(text("Choices")),
        )
        .child(
            filter_chip()
                .test_id("off")
                .label("Region")
                .value_text(Some(SharedString::from("EU")))
                .disabled(true)
                .on_press(move |_: &_| log.update(|l| l.push("disabled".into()))),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

#[test]
fn a_chip_is_a_control_high_and_applied_takes_the_neutral_fill() {
    for desktop in [true, false] {
        let app = start::<Chips>(desktop);
        let height = if desktop { 32.0 } else { 40.0 };
        assert_eq!(size(&app, "id:owner").1, height, "desktop {desktop}");
        assert_eq!(size(&app, "id:status").1, height, "desktop {desktop}");
    }
    let app = start::<Chips>(true);
    assert_eq!(fill(&app, "id:owner"), light(FILTER_CHIP));
    assert_eq!(fill(&app, "id:status"), light(FILTER_CHIP_APPLIED));
    assert!(app.shows("Approved"));
}

#[test]
fn screen_readers_hear_the_label_and_the_value() {
    let app = start::<Chips>(true);
    assert!(app.screen().matches("role:button[Owner]").unwrap());
    assert!(
        app.screen()
            .matches("role:button[Status: Approved]")
            .unwrap()
    );
    let state = app
        .screen()
        .accessibility_state("role:button[Status: Approved]")
        .unwrap();
    assert_eq!(state.expanded, Some(false), "a trigger, closed");
}

#[test]
fn hovering_does_not_move_the_clear_target_or_resize_the_chip() {
    let mut app = start::<Chips>(true);
    let chip = bounds(&app, "id:status");
    let clear = bounds(&app, "role:button[Clear]");
    assert_eq!(
        clear.origin.x + clear.size.width,
        chip.origin.x + chip.size.width - px(1.0)
    );
    assert_eq!(clear.size.height, chip.size.height - px(2.0));
    app.hover("id:status").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:status"), light(FILTER_CHIP_HOVER));
    assert_eq!(bounds(&app, "id:status"), chip);
    assert_eq!(bounds(&app, "role:button[Clear]"), clear);
}

#[test]
fn on_touch_screens_the_clear_button_always_shows() {
    let app = start::<Chips>(false);
    assert!(app.screen().matches("role:button[Clear]").unwrap());
}

#[test]
fn the_chip_opens_its_popover_and_the_clear_button_clears_without_opening() {
    let mut app = start::<Chips>(false);
    app.press("role:button[Clear]").unwrap();
    app.wait_for("text:log:clear").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.shows("Choices"), "clearing opens nothing");
    // Cleared: the app left out the value.
    assert!(app.screen().matches("role:button[Status]").unwrap());
    assert!(!app.screen().matches("role:button[Clear]").unwrap());
    assert_eq!(fill(&app, "id:status"), light(FILTER_CHIP));

    app.press("role:button[Status]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Choices"));
    let state = app
        .screen()
        .accessibility_state("role:button[Status]")
        .unwrap();
    assert_eq!(state.expanded, Some(true));
}

#[test]
fn a_lone_chip_reports_its_press() {
    let mut app = start::<Chips>(true);
    let _ = app.press("role:button[Region: EU]");
    app.press("role:button[Owner]").unwrap();
    app.wait_for("text:log:press:owner").unwrap();
}

#[component]
fn KeyboardChip() -> impl IntoElement {
    let value = signal(Some(SharedString::from("Open")));
    let log = signal(String::new());
    view()
        .child(
            filter_chip()
                .label("Status")
                .value_text(move || value.get())
                .clear_button_accessibility_label(Some("Clear status".into()))
                .on_clear(move || {
                    log.update(|s| s.push('C'));
                    value.set(None);
                })
                .on_press(move |_: &_| log.update(|s| s.push('P'))),
        )
        .child(text(move || format!("events:{}", log.get())))
}

#[test]
fn tab_reaches_clear_without_hover_and_clearing_returns_focus() {
    let mut app = start::<KeyboardChip>(true);
    assert!(app.screen().matches("role:button[Clear status]").unwrap());
    app.press_keys(&["Tab", "Tab", "Enter"]).unwrap();
    app.wait_for("text:events:C").unwrap();
    assert!(!app.screen().matches("role:button[Clear status]").unwrap());
    app.press_key("Enter").unwrap();
    app.wait_for("text:events:CP").unwrap();
}

#[component]
fn ConstrainedChips() -> impl IntoElement {
    theme_scope()
        .w(px(170.0))
        .tokens(ScopeTokens::new().set("filter-chip-height-md", 36))
        .child(filter_chip().test_id("short").label("Team"))
        .child(
            filter_chip()
                .test_id("tags")
                .label("Tags")
                .value_text(Some("Billing, Refunds, Escalated".into()))
                .value_class(Some("text-[#e11d48]".into()))
                .cleanable(false),
        )
        .child(
            filter_chip()
                .test_id("disabled")
                .label("Region")
                .disabled(true)
                .value_text(Some("EU".into())),
        )
}

#[test]
fn chips_fit_their_content_and_long_values_yield_to_the_icon() {
    let app = start::<ConstrainedChips>(true);
    assert_eq!(size(&app, "id:short").1, 36.0);
    assert!(size(&app, "id:short").0 < 170.0);
    assert!(!app.screen().matches("role:button[Clear]").unwrap());
    let value = "text:Billing, Refunds, Escalated";
    assert_eq!(
        Some(app.screen().span_style(value).unwrap().color.0),
        css("#e11d48")
    );
    let words = bounds(&app, value);
    let chip = bounds(&app, "id:tags");
    assert!(chip.size.width <= px(170.0));
    assert!(words.origin.x + words.size.width <= chip.origin.x + chip.size.width - px(30.0));
    assert!(
        app.screen()
            .accessibility_state("role:button[Region: EU]")
            .unwrap()
            .disabled
    );
}

#[test]
fn a_menu_trigger_from_tsx_keeps_clear_and_press_separate() {
    let mut app = common::start_tsx("tests/tsx/filter_chip.tsx", true);
    app.hover("role:button[Status: Open]").unwrap();
    app.press("role:button[Clear status]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.shows("Closed"));
    assert!(app.shows("Presses: 0"));
    app.press("role:button[Status]").unwrap();
    app.wait_for("text:Closed").unwrap();
    assert!(app.shows("Presses: 1"));
    app.press("text:Closed").unwrap();
    app.wait_for("role:button[Status: Closed]").unwrap();
    assert!(app.screen().matches("role:button[Clear status]").unwrap());
}
