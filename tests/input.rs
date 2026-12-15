//! `Input` in a headless engine: controlled and uncontrolled values, the
//! events, the host field's own events passed on (keys, a paste, the
//! selection, a composition, the text's size), the disabled, read-only and
//! invalid states, what screen readers get, pointer and touch sizes, and a
//! scope's tokens reaching its look.

mod common;

use nsh_core::{Color, Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    InputApi, InputEvent, InputPasteEvent, InputVariant, ScopeTokens, Size,
    components::input::font_size_token, input, theme::resolve_number_in, theme_scope,
};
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

/// A controlled input that reports its value, its submits and its focus,
/// an uncontrolled one, a disabled, a read-only and an invalid one.
#[component]
fn Fields() -> impl IntoElement {
    let email = signal(String::from("ada@"));
    let submitted = signal(String::new());
    let focuses = signal(0u32);
    let blurs = signal(0u32);
    let disabled_edits = signal(0u32);
    view()
        .child(
            input()
                .value(move || Some(email.get().into()))
                .on_change(move |value: &String| email.set(value.clone()))
                .on_submit(move |value: &String| submitted.set(value.clone()))
                .on_focus(move || focuses.update(|n| *n += 1))
                .on_blur(move || blurs.update(|n| *n += 1))
                .accessibility_label("Email"),
        )
        .child(
            input()
                .default_value("draft")
                .placeholder("Notes")
                .accessibility_label("Notes"),
        )
        .child(
            input()
                .disabled(true)
                .default_value("locked")
                .on_change(move |_: &String| disabled_edits.update(|n| *n += 1))
                .accessibility_label("Disabled"),
        )
        .child(
            input()
                .readonly(true)
                .default_value("ACC-1")
                .accessibility_label("Account"),
        )
        .child(
            input()
                .invalid(true)
                .default_value("x")
                .accessibility_label("Invalid"),
        )
        .child(text(move || {
            format!(
                "email:{} submitted:{} focus:{} blur:{} disabled:{}",
                email.get(),
                submitted.get(),
                focuses.get(),
                blurs.get(),
                disabled_edits.get()
            )
        }))
}

#[test]
fn a_controlled_input_reports_edits_and_submits() {
    let mut app = start::<Fields>(true);
    app.type_text("label:Email", "lovelace.dev").unwrap();
    app.wait_for("text:/email:ada@lovelace.dev submitted: focus:1/")
        .unwrap();
    app.submit("label:Email").unwrap();
    app.wait_for("text:/submitted:ada@lovelace.dev focus:1 blur:1/")
        .unwrap();
}

/// An input whose Return adds an entry and keeps the focus for the next.
#[component]
fn Entries() -> impl IntoElement {
    let draft = signal(String::new());
    let entries = signal(Vec::<String>::new());
    let blurs = signal(0u32);
    view()
        .child(
            input()
                .value(move || Some(draft.get().into()))
                .on_change(move |value: &String| draft.set(value.clone()))
                .submit_behavior(SubmitBehavior::Submit)
                .on_submit(move |value: &String| {
                    entries.update(|e| e.push(value.clone()));
                    draft.set(String::new());
                })
                .on_blur(move || blurs.update(|n| *n += 1))
                .accessibility_label("Tag"),
        )
        .child(text(move || {
            format!("entries:{} blur:{}", entries.get().join(","), blurs.get())
        }))
}

#[test]
fn submit_keeps_the_focus_when_asked() {
    let mut app = start::<Entries>(true);
    app.type_text("label:Tag", "red").unwrap();
    app.submit("label:Tag").unwrap();
    app.wait_for("text:entries:red blur:0").unwrap();
    // Still focused: the next entry is typed straight in.
    app.type_text("label:Tag", "blue").unwrap();
    app.submit("label:Tag").unwrap();
    app.wait_for("text:entries:red,blue blur:0").unwrap();
}

#[test]
fn an_uncontrolled_input_keeps_its_own_text() {
    let mut app = start::<Fields>(true);
    assert_eq!(
        app.screen().input_text("label:Notes").unwrap(),
        Some("draft")
    );
    app.type_text("label:Notes", "!").unwrap();
    assert_eq!(
        app.screen().input_text("label:Notes").unwrap(),
        Some("draft!")
    );
}

#[test]
fn a_disabled_input_takes_no_edits() {
    let mut app = start::<Fields>(true);
    let _ = app.type_text("label:Disabled", "x");
    assert_eq!(
        app.screen().input_text("label:Disabled").unwrap(),
        Some("locked")
    );
    app.wait_for("text:/disabled:0/").unwrap();
}

#[test]
fn screen_readers_get_the_states() {
    let app = start::<Fields>(true);
    let screen = app.screen();
    assert!(
        screen
            .accessibility_state("label:Disabled")
            .unwrap()
            .disabled
    );
    let invalid = screen.accessibility_state("label:Invalid").unwrap();
    assert!(invalid.invalid && !invalid.disabled);
    let account = screen.accessibility_state("label:Account").unwrap();
    assert!(!account.disabled && !account.invalid);
    assert!(!screen.accessibility_state("label:Email").unwrap().invalid);
}

/// The four sizes.
#[component]
fn Sizes() -> impl IntoElement {
    view()
        .child(input().size(Size::Xs).accessibility_label("xs"))
        .child(input().size(Size::Sm).accessibility_label("sm"))
        .child(input().accessibility_label("md"))
        .child(input().size(Size::Lg).accessibility_label("lg"))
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
fn sizes_follow_pointer_and_touch() {
    let desktop = start::<Sizes>(true);
    let touch = start::<Sizes>(false);
    let app = nsh_base::Theme::default().into_tokens();
    for (size, pointer_h, touch_h, pointer_text, touch_text) in [
        (Size::Xs, 24.0, 32.0, 12.0, 14.0),
        (Size::Sm, 28.0, 36.0, 14.0, 14.0),
        (Size::Md, 32.0, 40.0, 14.0, 16.0),
        (Size::Lg, 36.0, 48.0, 16.0, 16.0),
    ] {
        let selector = format!("label:{}", size.as_str());
        assert_eq!(height(&desktop, &selector), pointer_h, "{size:?}");
        assert_eq!(height(&touch, &selector), touch_h, "{size:?}");
        // The headless screen reads no input's text style: its text size
        // token, as the field reads it.
        let token = font_size_token(size);
        assert_eq!(resolve_number_in(&app, &[], true, token), pointer_text);
        assert_eq!(resolve_number_in(&app, &[], false, token), touch_text);
    }
}

/// An input whose ref focuses it.
#[component]
fn WithRef() -> impl IntoElement {
    let field = component_ref::<nsh_longbridge::Input>();
    let focuses = signal(0u32);
    view()
        .child(
            input()
                .component_ref(&field)
                .on_focus(move || focuses.update(|n| *n += 1))
                .accessibility_label("Name"),
        )
        .child(
            view()
                .on_press(move || {
                    if let Some(api) = field.api::<InputApi>() {
                        api.focus();
                    }
                })
                .child(text("Focus it")),
        )
        .child(text(move || format!("focus:{}", focuses.get())))
}

#[test]
fn the_ref_focuses_the_field() {
    let mut app = start::<WithRef>(true);
    app.press("text:Focus it").unwrap();
    app.wait_for("text:focus:1").unwrap();
}

/// The same input outside and inside a scope that changes
/// `input-background`.
#[component]
fn Scoped() -> impl IntoElement {
    view().child(input().accessibility_label("Outside")).child(
        theme_scope()
            .tokens(ScopeTokens::new().set("input-background", "#2563eb"))
            .child(input().accessibility_label("Inside")),
    )
}

fn fill(app: &Headless, selector: &str) -> Option<u32> {
    app.screen()
        .view_style(selector)
        .unwrap()
        .unwrap_or_else(|| panic!("no {selector}"))
        .background_color
}

#[test]
fn a_scope_input_background_reaches_the_field() {
    let app = start::<Scoped>(true);
    let blue = Some(Color::parse("#2563eb").unwrap().0);
    assert_eq!(fill(&app, "label:Inside"), blue);
    assert_ne!(fill(&app, "label:Outside"), blue);
}

/// A field that drives a list of results the app draws: the combobox
/// role and whether the list is shown.
#[component]
fn Search() -> impl IntoElement {
    let open = signal(false);
    view()
        .child(
            input()
                .accessibility_label("Search")
                .role(AccessibilityRole::Combobox)
                .expanded(move || Some(open.get()))
                .on_change(move |value: &String| open.set(!value.is_empty())),
        )
        .child(input().accessibility_label("Plain"))
}

#[test]
fn a_field_that_drives_a_list_says_whether_it_is_shown() {
    let mut app = start::<Search>(true);
    let screen = app.screen();
    let state = screen.accessibility_state("role:combobox").unwrap();
    assert_eq!(state.expanded, Some(false));
    assert!(state.has_popup);
    // A plain field says nothing of a list.
    let plain = screen.accessibility_state("label:Plain").unwrap();
    assert_eq!(plain.expanded, None);
    assert!(!plain.has_popup);

    app.type_text("role:combobox", "a").unwrap();
    assert_eq!(
        app.screen()
            .accessibility_state("role:combobox")
            .unwrap()
            .expanded,
        Some(true)
    );
}

/// The list a field drives and its highlighted row are the host field's
/// own props, which reach it as they are: `Input` does not declare them,
/// so TSX takes them with the host's names and types (its root is the
/// field).
#[test]
fn the_list_and_its_highlighted_row_pass_through_to_the_field() {
    let specs = nsh_longbridge::registry().specs();
    let spec = specs.iter().find(|c| c.export == "Input").unwrap();
    let host: Vec<_> = spec.host_props().collect();
    for name in ["accessibilityControls", "accessibilityActiveDescendant"] {
        assert!(host.contains(&name), "{name} is a host prop of `Input`");
        assert!(spec.props.iter().all(|p| p.name != name));
    }
}

/// A search field that notes what its host field reports, and one whose
/// pastes are only reported.
#[component]
fn Reporting() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |line: String| log.update(|l| l.push(line));
    let pasted = move |p: &InputPasteEvent| {
        note(format!(
            "paste {} files:{} bytes:{} large:{}",
            p.text,
            p.files.len(),
            p.files.iter().map(|f| f.data.len()).sum::<usize>(),
            p.too_large.len()
        ))
    };
    view()
        .gap(px(8.0))
        .child(
            input()
                .accessibility_label("Search")
                .on_key_press(move |key: &String| note(format!("press {key}")))
                .on_selection_change(move |e: &InputEvent| {
                    if let InputEvent::SelectionChange { start, end } = e {
                        note(format!("select {start}-{end}"))
                    }
                })
                .on_composition_change(move |e: &InputEvent| {
                    if let InputEvent::CompositionChange { composing, text } = e {
                        note(format!("compose {composing} {text}"))
                    }
                })
                .on_content_size_change(move |size: &Viewport<Points>| {
                    note(format!("size {}", size.height.0 > 0.0))
                })
                .on_paste(pasted),
        )
        .child(
            input()
                .accessibility_label("Reported")
                .paste_behavior(PasteBehavior::Report)
                .on_paste(pasted),
        )
        .child(text(move || log.get().join("|")))
}

#[test]
fn it_passes_on_the_keys_and_the_selection() {
    let mut app = start::<Reporting>(true);
    app.type_text("label:Search", "ab").unwrap();
    app.wait_for("text:/press a/").unwrap();
    app.wait_for("text:/press b/").unwrap();
    app.wait_for("text:/select 2-2/").unwrap();
    app.wait_for("text:/size true/").unwrap();
}

#[test]
fn it_passes_on_a_composition() {
    let mut app = start::<Reporting>(true);
    app.compose("label:Search", "ni").unwrap();
    app.wait_for("text:/compose true ni/").unwrap();
    app.compose("label:Search", "").unwrap();
    app.wait_for("text:/compose false /").unwrap();
}

/// A paste is reported with its text and its files' bytes; `report` leaves
/// the text to the app.
#[test]
fn it_passes_on_a_paste_and_report_inserts_nothing() {
    let mut app = start::<Reporting>(true);
    let mut content = PasteEvent::default();
    content.text = "hello".into();
    content
        .files
        .push(PastedFile::new("shot.png", "image/png", vec![1, 2, 3]));
    app.paste("label:Search", &content).unwrap();
    app.wait_for("text:/paste hello files:1 bytes:3 large:0/")
        .unwrap();
    assert_eq!(
        app.screen().input_text("label:Search").unwrap(),
        Some("hello")
    );
    app.paste("label:Reported", &content).unwrap();
    assert_eq!(app.screen().input_text("label:Reported").unwrap(), Some(""));
}

/// TSX apps' declarations: the host field's events and props under its
/// names, on `Input` and `Textarea`.
#[test]
fn tsx_gets_the_host_fields_events() {
    let registry = nsh_longbridge::registry();
    assert_eq!(registry.undocumented(), Vec::<String>::new());
    let ts = nsh_core::element::declarations(&registry, &[]);
    for name in ["InputProps", "TextareaProps"] {
        let start = ts
            .find(&format!("export interface {name}"))
            .unwrap_or_else(|| panic!("{name}"));
        let props = &ts[start..start + ts[start..].find("\n}").unwrap()];
        for wanted in [
            "pasteBehavior?:",
            "pasteMaxSize?: number",
            "onKeyPress?: (event: { key: string }) => void;",
            "onPaste?: (event: InputPasteEvent) => void;",
            "onSelectionChange?: (event: { start: number; end: number }) => void;",
            "onCompositionChange?: (event: { composing: boolean; text: string }) => void;",
            "onContentSizeChange?: (event: { size:",
        ] {
            assert!(props.contains(wanted), "{name}: {wanted} in:\n{props}");
        }
    }
    assert!(
        ts.contains("tooLarge: (InputUnreadFile)[];"),
        "InputPasteEvent"
    );
    assert!(ts.contains("data: Uint8Array;"), "InputPastedFile");
}

/// A field with the look and one without.
#[component]
fn Looks() -> impl IntoElement {
    view()
        .w(px(300.0))
        .gap(px(8.0))
        .child(input().accessibility_label("Framed"))
        .child(
            input()
                .variant(InputVariant::Unstyled)
                .accessibility_label("Bare"),
        )
}

/// An unstyled field leaves its frame to what is around it: no fill, no
/// corners, no padding; it keeps its height and takes text.
#[test]
fn an_unstyled_input_draws_no_frame() {
    let (mut app, styles) = common::start_styled::<Looks>(true);
    let framed = common::style(&app, &styles, "label:Framed");
    assert_eq!(framed.border_radius.0, 8.0);
    // Nothing of a frame reaches the host: no style at all, or one
    // without corners and edges.
    let bare = app.screen().id("label:Bare").unwrap();
    let bare = styles.lock().unwrap().get(&bare).cloned();
    assert!(
        bare.is_none_or(|s| s.border_radius.0 == 0.0 && s.borders != framed.borders),
        "an unstyled field has no edge and no corners"
    );
    assert_eq!(common::fill(&app, "label:Bare"), None);
    assert_eq!(common::size(&app, "label:Bare"), (300.0, 32.0));
    app.type_text("label:Bare", "query").unwrap();
    assert_eq!(
        app.screen().input_text("label:Bare").unwrap(),
        Some("query")
    );
}

/// Two of them: one as it is, one with `ring-inset` in its class (which
/// draws its focus ring inside its edge).
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(input().accessibility_label("Outside"))
        .child(
            input()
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

/// An input made without `value` (uncontrolled), and one made with it,
/// whose `value` the app gives or takes away later (`Load`).
#[component]
fn LateValue() -> impl IntoElement {
    let loaded = signal(None::<SharedString>);
    let dropped = signal(Some(SharedString::from("kept")));
    view()
        .child(
            input()
                .value(move || loaded.get())
                .accessibility_label("Late"),
        )
        .child(
            input()
                .value(move || dropped.get())
                .accessibility_label("Dropped"),
        )
        .child(
            nsh_longbridge::button()
                .on_press(move |_: &_| {
                    loaded.set(Some("Ada".into()));
                    dropped.set(None);
                })
                .child("Load"),
        )
}

/// Whether a field is controlled is read when it is made: a `value`
/// given or taken away later is not followed, and debug builds say so.
#[test]
fn a_value_given_or_taken_later_is_warned_about() {
    common::warnings();
    let mut app = common::start::<LateValue>(true);
    assert!(!common::warned(
        "an `Input`'s `value` went from unset to set"
    ));
    app.press("text:Load").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(common::warned(
        "an `Input`'s `value` went from unset to set"
    ));
}

/// Fields with a clear button: a controlled one asking for it, an
/// uncontrolled one under `input-clear-button-visible` 1, and one there
/// saying no.
#[component]
fn Cleanable() -> impl IntoElement {
    let city = signal(String::from("Lisbon"));
    view()
        .w(px(320.0))
        .child(
            input()
                .cleanable(true)
                .test_id("city")
                .input_test_id("city-input")
                .value(move || Some(city.get().into()))
                .on_change(move |value: &String| city.set(value.clone()))
                .accessibility_label("City"),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("input-clear-button-visible", "1"))
                .child(input().default_value("draft").accessibility_label("Host"))
                .child(
                    input()
                        .cleanable(false)
                        .default_value("kept")
                        .accessibility_label("Plain"),
                ),
        )
        .child(text(move || format!("city:{}", city.get())))
}

#[test]
fn a_clear_button_empties_the_field_and_reports_the_edit() {
    let mut app = start::<Cleanable>(true);
    // The controlled field's and the host's; none where `cleanable` is
    // false.
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 2);
    // In the field's end, as a select's clear button: the root is the
    // frame that draws the look, the text input inside it ends before the
    // button.
    let field = app.screen().layout("id:city").unwrap().unwrap().bounds;
    let text = app
        .screen()
        .layout("id:city-input")
        .unwrap()
        .unwrap()
        .bounds;
    let button = app
        .screen()
        .layout("role:button[Clear] >> nth=0")
        .unwrap()
        .unwrap()
        .bounds;
    let field_end = field.origin.x.0 + field.size.width.0;
    let button_end = button.origin.x.0 + button.size.width.0;
    // As far from the field's end as from its top and bottom (`SPACING`,
    // 4), as a combobox's buttons: concentric with its corners.
    assert_eq!(field_end - button_end, 4.0, "{field:?} {button:?}");
    assert_eq!(
        button.origin.y.0 - field.origin.y.0,
        4.0,
        "{field:?} {button:?}"
    );
    assert!(
        text.origin.x.0 + text.size.width.0 <= button.origin.x.0,
        "{field:?} {text:?} {button:?}"
    );
    app.press("role:button[Clear] >> nth=0").unwrap();
    app.wait_for("text:city:").unwrap();
    assert_eq!(app.screen().input_text("label:City").unwrap(), Some(""));
    // Empty, it goes; the host's stays.
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 1);
}

#[test]
fn an_uncontrolled_field_clears_its_own_text() {
    let mut app = start::<Cleanable>(false);
    app.press("role:button[Clear] >> nth=1").unwrap();
    app.wait_until(
        "the host's field empty",
        std::time::Duration::from_secs(1),
        |s| s.input_text("label:Host") == Ok(Some("")),
    )
    .unwrap();
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 1);
    app.type_text("label:Host", "a").unwrap();
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 2);
}

/// Fields without a clear button: one that leaves `cleanable` out under the
/// default `input-clear-button-visible` (0), and one with
/// `cleanable={false}` under a host that turns it on. Each has a `testID`
/// and a width class.
#[component]
fn NotCleanable() -> impl IntoElement {
    let typed = signal(String::new());
    view()
        .w(px(320.0))
        .items_start()
        .child(
            input()
                .test_id("plain")
                .app_class("w-40")
                .accessibility_label("Plain")
                .on_change(move |value: &String| typed.set(value.clone())),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("input-clear-button-visible", "1"))
                .child(
                    input()
                        .cleanable(false)
                        .test_id("kept")
                        .app_class("w-40")
                        .accessibility_label("Kept"),
                ),
        )
        .child(text(move || format!("typed:{}", typed.get())))
}

/// Without a clear button the root is the text input itself, as before
/// `cleanable`: `testID` finds it, its `class` sizes it, and text typed
/// into what `testID` finds is the field's.
#[test]
fn without_a_clear_button_test_id_and_class_land_on_the_text_input() {
    let mut app = start::<NotCleanable>(true);
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 0);
    for (id, label) in [("plain", "Plain"), ("kept", "Kept")] {
        let node = app.screen().id(&format!("id:{id}")).unwrap();
        assert_eq!(
            node,
            app.screen().id(&format!("label:{label}")).unwrap(),
            "{id}: the text input"
        );
        let width = app
            .screen()
            .layout(&format!("id:{id}"))
            .unwrap()
            .unwrap()
            .bounds
            .size
            .width;
        assert_eq!(width, px(160.0), "{id}: `w-40` on the input");
    }
    app.type_text("id:plain", "Ada").unwrap();
    app.wait_for("text:typed:Ada").unwrap();
}

/// On a touch screen the clear button is a touch target tall: its slop
/// above and below makes up what its side lacks, as a combobox's buttons.
#[test]
fn on_a_touch_screen_the_clear_buttons_slop_makes_a_touch_target() {
    use std::sync::{Arc, Mutex};
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        ..EngineConfig::new(nsh_testing::windowed_root::<Cleanable>())
    };
    config.environment.os = Os::Ios;
    let mut app = Headless::start(config).unwrap();
    let slops = Arc::new(Mutex::new(std::collections::HashMap::new()));
    let seen = slops.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let nsh_core::MountItem::ViewProps { id, props } = item {
                seen.lock().unwrap().insert(*id, props.hit_slop);
            }
        }
    });
    app.first_render().unwrap();
    let selector = "role:button[Clear] >> nth=0";
    let id = app.screen().id(selector).unwrap();
    let slop = slops.lock().unwrap().get(&id).copied().unwrap_or_default();
    let button = app.screen().layout(selector).unwrap().unwrap().bounds;
    assert!(slop.top.0 > 0.0, "{slop:?}");
    assert_eq!(slop.top, slop.bottom, "{slop:?}");
    assert_eq!(
        button.size.height.0 + slop.top.0 + slop.bottom.0,
        44.0,
        "{button:?} {slop:?}"
    );
}

/// Fields asking for a clear button: one disabled, one read-only, each with
/// text, and one counting its blurs.
#[component]
fn ClearStates() -> impl IntoElement {
    let blurs = signal(0u32);
    view()
        .w(px(320.0))
        .child(
            input()
                .cleanable(true)
                .disabled(true)
                .default_value("locked")
                .accessibility_label("Off"),
        )
        .child(
            input()
                .cleanable(true)
                .readonly(true)
                .default_value("shown")
                .accessibility_label("Read"),
        )
        .child(
            input()
                .cleanable(true)
                .on_blur(move || blurs.update(|n| *n += 1))
                .accessibility_label("Live"),
        )
        .child(text(move || format!("blur:{}", blurs.get())))
}

/// A disabled or read-only field shows no clear button, text or not; a
/// press on the button keeps the focus in the field, so typing goes on.
#[test]
fn a_clear_button_is_not_shown_on_a_locked_field_and_keeps_the_focus() {
    let mut app = start::<ClearStates>(true);
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 0);
    app.type_text("label:Live", "abc").unwrap();
    assert_eq!(app.screen().count("role:button[Clear]").unwrap(), 1);
    app.press("role:button[Clear]").unwrap();
    app.wait_until(
        "the live field empty",
        std::time::Duration::from_secs(1),
        |s| s.input_text("label:Live") == Ok(Some("")),
    )
    .unwrap();
    assert!(app.shows("blur:0"));
    app.type_text("label:Live", "d").unwrap();
    assert!(app.shows("blur:0"));
    assert_eq!(app.screen().input_text("label:Live").unwrap(), Some("d"));
}
