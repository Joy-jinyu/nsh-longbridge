//! `Combobox` in a headless engine: typing filters the list, a choice
//! sets the value and closes it, several values show as chips whose
//! buttons remove them, the clear button, the empty list's words, the
//! list's height capped (the popup shrinking with it), the field look's
//! focus around the input, sizes, disabled, the matched part of each
//! title, the create row, the query's resets, what TSX apps get, the end
//! button's inset, the chips' inset and corners, the list's width against its
//! titles and the field, the id tests find the input by, the chips' keys,
//! the query emptied after a choice among several values, and the list in
//! a dialog.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, drawn_over, length, light, radius, size, start};
use nsh_core::{
    Command, MountItem, NodeId, Size as Viewport, ViewStyle, platform::Os, prelude::*,
    tailwind::state,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    SelectItem, combobox,
    components::{
        button::BUTTON_GHOST_HOVER,
        combobox::{COMBOBOX_CHIP, COMBOBOX_EMPTY_FOREGROUND},
    },
    dialog, dialog_content, dialog_title,
    foundation::field::{INPUT_BORDER_FOCUS, INPUT_RADIUS},
};
use nsh_testing::Headless;

fn frameworks() -> Vec<SelectItem> {
    vec![
        SelectItem::new("next", "Next.js"),
        SelectItem::new("sveltekit", "SvelteKit"),
        SelectItem::new("nuxt", "Nuxt.js"),
        SelectItem::new("remix", "Remix"),
        SelectItem::new("astro", "Astro"),
    ]
}

/// One value, cleanable; several values; a disabled one; one with a long
/// list; a small one.
#[component]
fn Boxes() -> impl IntoElement {
    let one = signal(Vec::<SharedString>::new());
    let many = signal(vec![
        SharedString::from("next"),
        SharedString::from("astro"),
    ]);
    let long: Vec<SelectItem> = (0..100)
        .map(|i| SelectItem::new(format!("v{i}"), format!("Item {i}")))
        .collect();
    view()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .w(px(320.0))
        .child(
            combobox()
                .items(frameworks())
                .value(move || Some(one.get()))
                .on_change(move |v: &Vec<SharedString>| one.set(v.clone()))
                .placeholder("Select a framework")
                .cleanable(true)
                .accessibility_label("Framework"),
        )
        .child(
            combobox()
                .multiple(true)
                .items(frameworks())
                .value(move || Some(many.get()))
                .on_change(move |v: &Vec<SharedString>| many.set(v.clone()))
                .placeholder("Add")
                .accessibility_label("Frameworks"),
        )
        .child(
            combobox()
                .items(frameworks())
                .disabled(true)
                .accessibility_label("Locked"),
        )
        .child(combobox().items(long).accessibility_label("Long"))
        .child(
            combobox()
                .items(frameworks())
                .size(nsh_longbridge::Size::Sm)
                .accessibility_label("Small"),
        )
        .child(text(move || {
            format!("one:{} many:{}", one.get().join("+"), many.get().join("+"))
        }))
}

fn open(app: &mut Headless, name: &str) {
    app.press(&format!("role:combobox[{name}]")).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

/// The field (the combobox's root) around the input `name` names.
fn field_id(app: &Headless, name: &str) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let input = app.screen().id(&format!("role:combobox[{name}]")).unwrap();
    nodes.iter().find(|n| n.id == input).unwrap().parent
}

/// [`field_id`] as a selector.
fn field_of(app: &Headless, name: &str) -> String {
    format!("view:{}", field_id(app, name))
}

#[test]
fn typing_filters_the_list_and_a_row_chooses_and_closes_it() {
    let mut app = start::<Boxes>(true);
    app.type_text("role:combobox[Framework]", "nu").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    app.press("role:option[Nuxt.js]").unwrap();
    app.wait_for("text:one:nuxt many:next+astro").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
}

#[test]
fn the_clear_button_clears_the_value() {
    let mut app = start::<Boxes>(true);
    open(&mut app, "Framework");
    app.press("role:option[Remix]").unwrap();
    app.wait_for("text:one:remix many:next+astro").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press("role:button[Clear]").unwrap();
    app.wait_for("text:one: many:next+astro").unwrap();
}

#[test]
fn several_values_show_as_chips_whose_buttons_remove_them() {
    let mut app = start::<Boxes>(true);
    assert!(app.shows("Next.js"));
    assert!(app.shows("Astro"));
    app.press("role:button[Remove Next.js]").unwrap();
    app.wait_for("text:one: many:astro").unwrap();
    // A choice in the list adds one, and the list stays open.
    open(&mut app, "Frameworks");
    app.press("role:option[Remix]").unwrap();
    app.wait_for("text:one: many:astro+remix").unwrap();
    assert!(app.screen().matches("role:listbox").unwrap());
}

#[test]
fn several_values_show_no_placeholder_beside_chips() {
    let mut app = start::<Boxes>(true);
    let placeholder = |app: &Headless| app.screen().matches("text:Add").unwrap();
    // Chips: no placeholder after them.
    assert!(!placeholder(&app));
    app.press("role:button[Remove Next.js]").unwrap();
    app.wait_for("text:one: many:astro").unwrap();
    assert!(!placeholder(&app));
    // No value: the placeholder, as the one-value combobox beside it,
    // also without a value, shows its own.
    app.press("role:button[Remove Astro]").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("one: many:"));
    assert!(placeholder(&app));
    assert!(app.screen().matches("text:Select a framework").unwrap());
}

/// The nodes the keyboard focus was sent to since the commands were last
/// cleared, in order.
fn focus_sent(app: &Headless) -> Vec<NodeId> {
    app.screen()
        .commands()
        .iter()
        .filter(|(_, c)| *c == Command::Focus)
        .map(|(id, _)| *id)
        .collect()
}

#[test]
fn a_chips_remove_button_gives_the_focus_to_the_input() {
    let mut app = start::<Boxes>(true);
    let input = app.screen().id("role:combobox[Frameworks]").unwrap();
    // The first chip.
    app.clear_commands();
    app.press("role:button[Remove Next.js]").unwrap();
    app.wait_for("text:one: many:astro").unwrap();
    app.settle();
    assert_eq!(focus_sent(&app), [input]);
    // The last one too: the input is still found after the chips.
    app.clear_commands();
    app.press("role:button[Remove Astro]").unwrap();
    app.settle();
    assert!(app.shows("one: many:"));
    assert_eq!(focus_sent(&app), [input]);
}

/// On a touch screen a chip's remove button leaves the focus where it is,
/// as the clear button does: focusing the input would raise the software
/// keyboard and open the list.
#[test]
fn on_a_touch_screen_a_chips_remove_button_moves_no_focus() {
    let mut app = start::<Boxes>(false);
    app.clear_commands();
    app.press("role:button[Remove Next.js]").unwrap();
    app.wait_for("text:one: many:astro").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(focus_sent(&app).is_empty());
    assert!(!app.screen().matches("role:listbox").unwrap());
}

/// Three chips, and a disabled combobox with one.
#[component]
fn ChipFocus() -> impl IntoElement {
    let many = signal(vec![
        SharedString::from("next"),
        SharedString::from("nuxt"),
        SharedString::from("astro"),
    ]);
    let locked = signal(vec![SharedString::from("remix")]);
    view()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .w(px(320.0))
        .child(
            combobox()
                .multiple(true)
                .items(frameworks())
                .value(move || Some(many.get()))
                .on_change(move |v: &Vec<SharedString>| many.set(v.clone()))
                .accessibility_label("Frameworks"),
        )
        .child(
            combobox()
                .multiple(true)
                .items(frameworks())
                .value(move || Some(locked.get()))
                .on_change(move |v: &Vec<SharedString>| locked.set(v.clone()))
                .disabled(true)
                .accessibility_label("Locked"),
        )
        .child(text(move || {
            format!(
                "many:{} locked:{}",
                many.get().join("+"),
                locked.get().join("+")
            )
        }))
}

#[test]
fn a_middle_chips_remove_button_gives_the_focus_to_the_input() {
    let mut app = start::<ChipFocus>(true);
    let input = app.screen().id("role:combobox[Frameworks]").unwrap();
    app.clear_commands();
    app.press("role:button[Remove Nuxt.js]").unwrap();
    app.wait_for("text:many:next+astro locked:remix").unwrap();
    app.settle();
    assert_eq!(focus_sent(&app), [input]);
}

#[test]
fn a_disabled_comboboxs_chip_removes_nothing_and_takes_no_focus() {
    let mut app = start::<ChipFocus>(true);
    app.clear_commands();
    // Its button is disabled: no press reaches it.
    assert!(app.press("role:button[Remove Remix]").is_err());
    app.settle();
    assert!(app.shows("many:next+nuxt+astro locked:remix"));
    assert!(focus_sent(&app).is_empty());
}

#[test]
fn a_chip_takes_the_chip_fill_and_height() {
    let app = start::<Boxes>(true);
    let nodes = app.screen().layout_nodes();
    let title = app.screen().id("text:Astro").unwrap();
    let chip = nodes.iter().find(|n| n.id == title).unwrap().parent;
    let chip = format!("view:{chip}");
    assert_eq!(common::fill(&app, &chip), light(COMBOBOX_CHIP));
    // A button's in the field: 24 in a field of 32.
    assert_eq!(size(&app, &chip).1, 24.0);
    assert_eq!(size(&app, "role:button[Remove Astro]"), (24.0, 24.0));
}

/// The chip of `title`'s view and its field's bounds.
fn chip_in_field(
    app: &Headless,
    name: &str,
    title: &str,
) -> (
    nsh_core::geometry::Bounds<Points>,
    nsh_core::geometry::Bounds<Points>,
) {
    let nodes = app.screen().layout_nodes();
    let id = app.screen().id(&format!("text:{title}")).unwrap();
    let chip = nodes.iter().find(|n| n.id == id).unwrap().parent;
    (
        bounds(app, &format!("view:{chip}")),
        bounds(app, &field_of(app, name)),
    )
}

/// The first chip sits 4 from the field's outer edge on top, bottom and
/// start, as the end button does, so its corners are concentric with the
/// field's; and chips keep a one-row field at its size (`sm` too, where a
/// fixed 22 grew it to 30).
#[test]
fn chips_are_4_from_the_fields_outer_edge_and_keep_its_height() {
    let app = start::<Chips>(true);
    for (name, title, height) in [("Md", "Next.js", 32.0), ("Sm", "Remix", 28.0)] {
        let (chip, field) = chip_in_field(&app, name, title);
        assert_eq!(field.size.height.0, height, "{name}");
        let top = (chip.origin.y - field.origin.y).0;
        let bottom = (field.origin.y + field.size.height - chip.origin.y - chip.size.height).0;
        let start = (chip.origin.x - field.origin.x).0;
        assert_eq!((top, bottom, start), (4.0, 4.0, 4.0), "{name}");
    }
}

/// Several values at `md` and at `sm`.
#[component]
fn Chips() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .w(px(320.0))
        .child(
            combobox()
                .multiple(true)
                .items(frameworks())
                .default_value(vec![SharedString::from("next")])
                .accessibility_label("Md"),
        )
        .child(
            combobox()
                .multiple(true)
                .size(nsh_longbridge::Size::Sm)
                .items(frameworks())
                .default_value(vec![SharedString::from("remix")])
                .accessibility_label("Sm"),
        )
}

#[test]
fn an_empty_list_says_so() {
    let mut app = start::<Boxes>(true);
    app.type_text("role:combobox[Framework]", "zzz").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("No items found."));
    let words = app.screen().span_style("text:No items found.").unwrap();
    assert_eq!(Some(words.color.0), light(COMBOBOX_EMPTY_FOREGROUND));
    assert_eq!(words.font_size.0, 14.0);
}

/// The empty words sit 12 from the surface's top and bottom edges (inside
/// its edge), as Select's do: the same space above and below.
#[test]
fn the_empty_words_sit_12_from_the_surfaces_edges() {
    let mut app = start::<Boxes>(true);
    app.type_text("role:combobox[Framework]", "zzz").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let words = bounds(&app, "text:No items found.");
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id("text:No items found.").unwrap();
    let popup = loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            break bounds(&app, &format!("view:{parent}"));
        }
        at = parent;
    };
    let top = words.origin.y - popup.origin.y;
    let bottom = popup.origin.y + popup.size.height - words.origin.y - words.size.height;
    assert_eq!((top.0, bottom.0), (12.0 + 1.0, 12.0 + 1.0));
}

/// A combobox with an empty state of the app's.
#[component]
fn OwnEmpty() -> impl IntoElement {
    view().p(px(20.0)).w(px(320.0)).child(
        combobox()
            .items(frameworks())
            .empty(text("No framework matches."))
            .accessibility_label("Framework"),
    )
}

#[test]
fn the_apps_empty_state_inherits_the_words_look() {
    let mut app = start::<OwnEmpty>(true);
    app.type_text("role:combobox[Framework]", "zzz").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let words = app
        .screen()
        .span_style("text:No framework matches.")
        .unwrap();
    assert_eq!(Some(words.color.0), light(COMBOBOX_EMPTY_FOREGROUND));
    assert_eq!(words.font_size.0, 14.0);
}

#[test]
fn sizes_with_a_pointer_and_on_touch_screens() {
    let app = start::<Boxes>(true);
    let field = field_of(&app, "Framework");
    assert_eq!(size(&app, &field), (280.0, 32.0));
    assert_eq!(size(&app, &field_of(&app, "Small")).1, 28.0);
    let touch = start::<Boxes>(false);
    assert_eq!(size(&touch, &field_of(&touch, "Framework")).1, 40.0);
    // Several values: as tall as the field while the chips fit.
    assert_eq!(size(&app, &field_of(&app, "Frameworks")).1, 32.0);
}

#[test]
fn a_disabled_combobox_is_dimmed_and_does_not_open() {
    let mut app = start::<Boxes>(true);
    let style = app
        .screen()
        .view_style(&field_of(&app, "Locked"))
        .unwrap()
        .unwrap();
    assert_eq!(style.opacity, 0.5);
    let _ = app.press("role:combobox[Locked]");
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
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

/// `Boxes` as `common::start` makes it, with every style it sends kept
/// from the first frame.
fn start_watched() -> (Headless, Arc<Mutex<HashMap<NodeId, ViewStyle>>>) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(900.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<Boxes>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let styles = watch_styles(&mut app);
    app.first_render().unwrap();
    (app, styles)
}

#[test]
fn the_field_shows_the_focus_while_the_input_has_it() {
    let (mut app, styles) = start_watched();
    let field = field_id(&app, "Framework");
    let rest = styles.lock().unwrap().get(&field).cloned().unwrap();
    let shadows = |s: &ViewStyle| s.effects.as_ref().map_or(0, |e| e.box_shadows.len());
    assert_eq!(shadows(&rest), 1, "{rest:?}");
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let focused = styles.lock().unwrap().get(&field).cloned().unwrap();
    assert_eq!(Some(focused.borders.colors[0].0), light(INPUT_BORDER_FOCUS));
    // The ring joins the shadow.
    assert_eq!(shadows(&focused), 2, "{focused:?}");
    // Open, the focus edge and the ring stay (the input keeps the focus);
    // closed, with the focus kept, they are still there.
    let ring = |s: &ViewStyle| {
        s.effects
            .as_ref()
            .and_then(|e| e.box_shadows.iter().find(|b| b.spread > px(0.0)))
            .map(|b| b.color.0 & 0xff)
    };
    assert!(ring(&focused).is_some_and(|alpha| alpha > 0), "{focused:?}");
    open(&mut app, "Framework");
    assert!(app.screen().matches("role:listbox").unwrap());
    let open = styles.lock().unwrap().get(&field).cloned().unwrap();
    assert_eq!(Some(open.borders.colors[0].0), light(INPUT_BORDER_FOCUS));
    assert!(ring(&open).is_some_and(|alpha| alpha > 0), "{open:?}");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
    let closed = styles.lock().unwrap().get(&field).cloned().unwrap();
    assert!(ring(&closed).is_some_and(|alpha| alpha > 0), "{closed:?}");
}

/// The popup around the row `selector` names: its first ancestor with a
/// fill.
fn popup_of(app: &Headless, selector: &str) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id(selector).unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            return parent;
        }
        at = parent;
    }
}

#[test]
fn the_list_is_capped_and_the_popup_shrinks_to_it() {
    let (mut app, _) = start_watched();
    open(&mut app, "Long");
    let popup = popup_of(&app, "role:option[Item 0]");
    let height = size(&app, &format!("view:{popup}")).1;
    // The list's 348 (its padding inside), and the edges.
    assert_eq!(height, 348.0 + 2.0, "popup {height}");
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // A short list: the popup as tall as its rows.
    open(&mut app, "Small");
    let popup = popup_of(&app, "role:option[Astro]");
    let height = size(&app, &format!("view:{popup}")).1;
    assert!(height < 200.0, "popup {height}");
}

/// TSX apps' declarations: the props, the slot and the item type.
#[test]
fn tsx_gets_the_combobox() {
    let registry = nsh_longbridge::registry();
    assert_eq!(registry.undocumented(), Vec::<String>::new());
    let ts = nsh_core::element::declarations(&registry, &[]);
    let start = ts
        .find("export interface ComboboxProps")
        .expect("ComboboxProps");
    let props = &ts[start..start + ts[start..].find("\n}").unwrap()];
    for wanted in [
        "items?: (SelectItem)[];",
        "value?: (string)[] | null;",
        "empty?: JSX.Element",
        "showTrigger?: boolean;",
        "creatable?: boolean;",
        "onQueryChange?:",
        "onCreate?: (event: { query: string }) => void;",
    ] {
        assert!(props.contains(wanted), "{wanted} in:\n{props}");
    }
}

/// The weight of the text `part` in the row `option` names.
fn weight(app: &Headless, option: &str, part: &str) -> u16 {
    app.screen()
        .span_style(&format!("role:option[{option}] >> text:{part}"))
        .unwrap()
        .font_weight
}

#[test]
fn the_matched_part_of_each_title_is_emphasized() {
    let mut app = start::<Boxes>(true);
    app.type_text("role:combobox[Framework]", "NU").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(weight(&app, "Nuxt.js", "Nu"), 600);
    assert_eq!(weight(&app, "Nuxt.js", "xt.js"), 400);
    // The row is read as its title.
    assert!(app.screen().matches("role:option[Nuxt.js]").unwrap());
    // Several values too: the first match only.
    app.press_key("Escape").unwrap();
    app.type_text("role:combobox[Frameworks]", "t").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(weight(&app, "SvelteKit", "Svel"), 400);
    assert_eq!(weight(&app, "SvelteKit", "eKit"), 400);
    assert_eq!(weight(&app, "Astro", "t"), 600);
}

/// The app filters the items itself (a server's results), keeping the
/// query.
#[component]
fn Searched() -> impl IntoElement {
    let query = signal(SharedString::default());
    let results = move || {
        let q = query.get().to_lowercase();
        frameworks()
            .into_iter()
            .filter(|i| i.title.to_lowercase().starts_with(&q))
            .collect::<Vec<_>>()
    };
    view().p(px(20.0)).w(px(320.0)).child(
        combobox()
            .items(results)
            .query(move || Some(query.get()))
            .on_query_change(move |q: &SharedString| query.set(q.clone()))
            .accessibility_label("Search"),
    )
}

#[test]
fn the_matched_part_with_the_apps_own_filter() {
    let mut app = start::<Searched>(true);
    app.type_text("role:combobox[Search]", "rem").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    assert_eq!(weight(&app, "Remix", "Rem"), 600);
    assert_eq!(weight(&app, "Remix", "ix"), 400);
}

/// Tags that can be made, several; one value that can be made, whose app
/// adds nothing; what each reported.
#[component]
fn Creatable() -> impl IntoElement {
    let items = signal(frameworks());
    let tags = signal(Vec::<SharedString>::new());
    let made = signal(Vec::<SharedString>::new());
    let queries = signal(Vec::<SharedString>::new());
    let confirmed = signal(Vec::<SharedString>::new());
    view()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .w(px(320.0))
        .child(
            combobox()
                .multiple(true)
                .creatable(true)
                .items(move || items.get())
                .value(move || Some(tags.get()))
                .on_change(move |v: &Vec<SharedString>| tags.set(v.clone()))
                .on_create(move |q: &SharedString| {
                    let value = SharedString::from(format!("tag-{}", q.to_lowercase()));
                    items.update(|i| i.push(SelectItem::new(value.clone(), q.clone())));
                    tags.update(|t| t.push(value));
                })
                .on_query_change(move |q: &SharedString| queries.update(|l| l.push(q.clone())))
                .accessibility_label("Tags"),
        )
        .child(
            combobox()
                .creatable(true)
                .items(frameworks())
                .on_create(move |q: &SharedString| made.update(|m| m.push(q.clone())))
                .on_confirm(move |v: &Vec<SharedString>| confirmed.set(v.clone()))
                .accessibility_label("One"),
        )
        .child(text(move || {
            format!(
                "tags:{} made:{} confirmed:{}",
                tags.get().join("+"),
                made.get().join("+"),
                confirmed.get().join("+")
            )
        }))
        .child(text(move || format!("queries:{}", queries.get().join("|"))))
}

#[test]
fn the_create_row_makes_the_query_a_new_tag() {
    let mut app = start::<Creatable>(true);
    app.type_text("role:combobox[Tags]", "Qwik").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // Alone, so highlighted: Return chooses it.
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    assert!(app.screen().matches("role:option[Create “Qwik”]").unwrap());
    assert_eq!(weight(&app, "Create “Qwik”", "Qwik"), 600);
    assert_eq!(weight(&app, "Create “Qwik”", "Create"), 400);
    app.press_key("Return").unwrap();
    app.wait_for("text:tags:tag-qwik made: confirmed:").unwrap();
    // The chip, the list still open, the query emptied (and said so).
    assert!(app.shows("Qwik"));
    assert!(app.screen().matches("role:listbox").unwrap());
    assert!(
        app.shows("queries:Q|Qw|Qwi|Qwik|"),
        "{:?}",
        app.screen().texts()
    );
    // The input is empty: what is typed next is the whole query. The new
    // item is chosen, and a row of its own now.
    app.type_text("role:combobox[Tags]", "q").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(
        app.shows("queries:Q|Qw|Qwi|Qwik||q"),
        "{:?}",
        app.screen().texts()
    );
    assert!(app.screen().matches("role:option[Qwik]").unwrap());
    app.type_text("role:combobox[Tags]", "wik").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.screen().matches("role:option[Create “qwik”]").unwrap());
}

#[test]
fn no_create_row_for_a_title_there_is_or_a_blank_query() {
    let mut app = start::<Creatable>(true);
    // "astro " is "Astro", ignoring case and the spaces at its ends.
    app.type_text("role:combobox[Tags]", "astro ").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 0);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.type_text("role:combobox[One]", "  ").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.screen().matches("role:option[Create “  ”]").unwrap());
}

#[test]
fn the_create_row_comes_last_and_the_keys_reach_it() {
    let mut app = start::<Creatable>(true);
    app.type_text("role:combobox[Tags]", "st").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    // "Astro", then the create row; Return takes the first match.
    assert_eq!(app.screen().count("role:option").unwrap(), 2);
    app.press_key("Down").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("text:tags:tag-st made: confirmed:").unwrap();
}

#[test]
fn one_value_made_closes_the_list_and_the_value_stays_the_apps() {
    let mut app = start::<Creatable>(true);
    // Typed into the closed list: it opens, and the create row is
    // highlighted at once.
    app.type_text("role:combobox[One]", "Q").unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("text:tags: made:Q confirmed:").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
    // Again, the app having added nothing: made again.
    app.type_text("role:combobox[One]", "Ember").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press_key("Return").unwrap();
    app.wait_for("text:tags: made:Q+Ember confirmed:").unwrap();
}

/// An app that watches the combobox's own query (a recent group while it
/// is empty).
#[component]
fn Watched() -> impl IntoElement {
    let typed = signal(SharedString::from("-"));
    view()
        .p(px(20.0))
        .w(px(320.0))
        .child(
            combobox()
                .items(frameworks())
                .on_query_change(move |q: &SharedString| typed.set(q.clone()))
                .accessibility_label("Watched"),
        )
        .child(text(move || format!("typed:[{}]", typed.get())))
}

#[test]
fn the_query_going_back_is_reported() {
    let mut app = start::<Watched>(true);
    app.type_text("role:combobox[Watched]", "ne").unwrap();
    app.wait_for("text:typed:[ne]").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("text:typed:[]").unwrap();
    // Opened again, every item shows.
    open(&mut app, "Watched");
    assert_eq!(app.screen().count("role:option").unwrap(), 5);
}

/// A press on the input while a typed query shows places the caret: the
/// list and the query stay (`nsh/base`'s since longbridge/nsh#4004). With
/// nothing typed the press still closes the list.
#[test]
fn a_press_on_the_input_keeps_a_typed_query() {
    let mut app = start::<Watched>(true);
    app.type_text("role:combobox[Watched]", "ne").unwrap();
    app.wait_for("text:typed:[ne]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    app.press("role:combobox[Watched]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.screen().matches("role:listbox").unwrap(), "still open");
    assert!(app.shows("typed:[ne]"), "the query stays");
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    // Escape ends the query; a press opens the list, and another closes it.
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    open(&mut app, "Watched");
    assert!(app.screen().matches("role:listbox").unwrap());
    app.press("role:combobox[Watched]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(!app.screen().matches("role:listbox").unwrap());
}

/// The square button at the end of the field `name` names: the shown
/// child of the field `side` points square.
fn end_button(app: &Headless, name: &str, side: f32) -> nsh_core::geometry::Bounds<Points> {
    let field = field_id(app, name);
    app.screen()
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == field && !n.hidden)
        .map(|n| n.bounds)
        .rfind(|b| b.size.width.0 == side && b.size.height.0 == side)
        .unwrap_or_else(|| panic!("no {side} button in {name}"))
}

/// The chevron sits 4 from the field's outer edge on top, bottom and end
/// (its edge counted in), at every size.
#[test]
fn the_end_button_is_4_from_the_fields_outer_edge() {
    let app = start::<Boxes>(true);
    for (name, side) in [("Framework", 24.0), ("Small", 20.0)] {
        let field = bounds(&app, &field_of(&app, name));
        let button = end_button(&app, name, side);
        let top = (button.origin.y - field.origin.y).0;
        let bottom = (field.origin.y + field.size.height - button.origin.y - button.size.height).0;
        let end = (field.origin.x + field.size.width - button.origin.x - button.size.width).0;
        assert_eq!((top, bottom, end), (4.0, 4.0, 4.0), "{name}");
    }
}

/// A chip sits 4 inside the field's corners, as its buttons do: its
/// corners are `input-radius` less 4.
#[test]
fn a_chips_radius_is_the_input_radius_less_4() {
    let (app, styles) = start_watched();
    let nodes = app.screen().layout_nodes();
    let title = app.screen().id("text:Astro").unwrap();
    let chip = nodes.iter().find(|n| n.id == title).unwrap().parent;
    let corners = radius(&app, &styles, &format!("view:{chip}"));
    assert_eq!(corners, length(INPUT_RADIUS) - 4.0);
    assert_eq!(corners, 4.0);
}

const LONG: &str = "Every hour (Enterprise plan only)";

/// A narrow combobox with a title longer than it, and the title alone at a
/// row's size, as wide as it reads.
#[component]
fn Narrow() -> impl IntoElement {
    view()
        .p(px(20.0))
        .items_start()
        .gap(px(8.0))
        .child(
            combobox()
                .items(vec![
                    SelectItem::new("hourly", "Hourly"),
                    SelectItem::new("enterprise", LONG),
                ])
                .app_class(Some("w-[120px]".into()))
                .accessibility_label("Narrow"),
        )
        .child(
            text(LONG)
                .test_id("ruler")
                .text_size(px(14.0))
                .line_height(px(20.0))
                .whitespace_nowrap(),
        )
}

/// The list grows past a narrow field to show its longest title whole,
/// its start edge still on the field's; with short titles it is as wide as
/// the field, never narrower.
#[test]
fn the_list_fits_its_longest_title_and_is_never_narrower_than_the_field() {
    let mut app = start::<Narrow>(true);
    open(&mut app, "Narrow");
    let field = bounds(&app, &field_of(&app, "Narrow"));
    let popup = bounds(
        &app,
        &format!("view:{}", popup_of(&app, "role:option[Hourly]")),
    );
    assert_eq!(popup.origin.x, field.origin.x, "on the field's start edge");
    assert!(popup.size.width > field.size.width, "{popup:?}");
    // The title is not cut: at least as wide as it reads alone.
    let title = bounds(&app, &format!("role:option[{LONG}] >> text:{LONG}"));
    let whole = bounds(&app, "id:ruler");
    assert!(
        title.size.width >= whole.size.width,
        "{title:?}, whole {whole:?}"
    );
    let mut app = start::<Boxes>(true);
    open(&mut app, "Framework");
    let field = bounds(&app, &field_of(&app, "Framework"));
    let popup = bounds(
        &app,
        &format!("view:{}", popup_of(&app, "role:option[Remix]")),
    );
    assert_eq!(popup.origin.x, field.origin.x);
    assert_eq!(popup.size.width, field.size.width);
}

/// A combobox with ids on its root and its input.
#[component]
fn Ids() -> impl IntoElement {
    view().p(px(40.0)).child(
        combobox()
            .test_id("framework")
            .input_test_id("framework-input")
            .items(frameworks())
            .accessibility_label("Framework")
            .app_class(Some("w-[240px]".into())),
    )
}

#[test]
fn tests_find_the_input_by_its_id() {
    let mut app = start::<Ids>(true);
    let screen = app.screen();
    let input = screen.id("id:framework-input").unwrap();
    assert_eq!(input, screen.id("role:combobox[Framework]").unwrap());
    assert_ne!(input, screen.id("id:framework").unwrap());
    app.type_text("id:framework-input", "nu").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let screen = app.screen();
    assert_eq!(screen.count("role:option").unwrap(), 1);
    assert!(screen.matches("role:option[Nuxt.js]").unwrap());
}

/// Two of them: one as it is, one with `ring-inset` in its class (which
/// draws its focus ring inside its edge).
#[component]
fn FocusRings() -> impl IntoElement {
    view()
        .flex_col()
        .gap(px(8.0))
        .child(
            combobox()
                .items(frameworks())
                .accessibility_label("Outside"),
        )
        .child(
            combobox()
                .items(frameworks())
                .accessibility_label("Inside")
                .app_class(Some("ring-inset".into())),
        )
}

#[test]
fn a_ring_inset_class_draws_the_fields_ring_within_its_edge() {
    let (mut app, styles) = common::start_styled::<FocusRings>(true);
    // The field around the input draws the look.
    common::assert_rings_outside_then_inside(&mut app, &styles, |app, name| {
        common::parent_of(app, &format!("role:combobox[{name}]"))
    });
}

/// The view of the chip showing `title`.
fn chip_of(app: &Headless, title: &str) -> NodeId {
    let nodes = app.screen().layout_nodes();
    let id = app.screen().id(&format!("text:{title}")).unwrap();
    nodes.iter().find(|n| n.id == id).unwrap().parent
}

/// Focuses the several values' input (the press opens its list too).
fn focus_chips(app: &mut Headless) {
    app.press("role:combobox[Frameworks]").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

/// Backspace with nothing typed removes the last chip; with text it edits
/// the text, and only once the text is gone does the next one remove a
/// chip.
#[test]
fn backspace_with_nothing_typed_removes_the_last_chip() {
    let mut app = start::<Boxes>(true);
    focus_chips(&mut app);
    app.press_key("x").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    app.press_key("Backspace").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("one: many:next+astro"), "the text went first");
    app.press_key("Backspace").unwrap();
    app.wait_for("text:one: many:next").unwrap();
    app.press_key("Backspace").unwrap();
    app.wait_for("text:one: many:").unwrap();
}

/// Left reaches the chips from the input (the last first), Right goes
/// back toward the input; Delete removes the active chip and Backspace
/// too, the active one drawn with the field's ring.
#[test]
fn the_arrows_reach_the_chips_and_delete_or_backspace_removes_the_active_one() {
    let (mut app, styles) = common::start_styled::<Boxes>(true);
    let (next, astro) = (chip_of(&app, "Next.js"), chip_of(&app, "Astro"));
    focus_chips(&mut app);
    assert!(common::focus_ring(&styles, astro).is_none());
    app.press_key("ArrowLeft").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(
        common::focus_ring(&styles, astro).is_some(),
        "the last chip"
    );
    app.press_key("ArrowLeft").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(
        common::focus_ring(&styles, next).is_some(),
        "the one before"
    );
    assert!(common::focus_ring(&styles, astro).is_none());
    // Delete: the active one goes, the one after it is active.
    app.press_key("Delete").unwrap();
    app.wait_for("text:one: many:astro").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_some());
    // Right past the last chip: the input again, and Delete does nothing.
    app.press_key("ArrowRight").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_none());
    app.press_key("Delete").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(app.shows("one: many:astro"));
    // Backspace on an active chip removes it.
    app.press_key("ArrowLeft").unwrap();
    app.press_key("Backspace").unwrap();
    app.wait_for("text:one: many:").unwrap();
}

/// Typing ends the active chip, and so does the focus leaving.
#[test]
fn typing_or_leaving_ends_the_active_chip() {
    let (mut app, styles) = common::start_styled::<Boxes>(true);
    let astro = chip_of(&app, "Astro");
    focus_chips(&mut app);
    app.press_key("ArrowLeft").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_some());
    app.press_key("x").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_none(), "typing");
    app.press_key("Backspace").unwrap();
    app.press_key("ArrowLeft").unwrap();
    app.run_for(Duration::from_millis(100)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_some());
    app.press_key("Tab").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(common::focus_ring(&styles, astro).is_none(), "leaving");
    assert!(app.shows("one: many:next+astro"), "nothing removed");
}

/// With several values, choosing an item empties the query, so the next
/// one is typed from the start; the list stays open.
#[test]
fn a_choice_among_several_values_empties_the_query() {
    let mut app = start::<Boxes>(true);
    app.type_text("role:combobox[Frameworks]", "re").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    app.press("role:option[Remix]").unwrap();
    app.wait_for("text:one: many:next+astro+remix").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:listbox").unwrap());
    assert_eq!(
        app.screen().count("role:option").unwrap(),
        5,
        "every item again"
    );
}

/// The view a press on the `side` square button at the end of `name`'s
/// field goes to (`nsh/base` places the library's button in a view of its
/// own: the press goes to the button).
fn end_button_id(app: &Headless, name: &str, side: f32) -> NodeId {
    let field = field_id(app, name);
    let nodes = app.screen().layout_nodes();
    let wrapper = nodes
        .iter()
        .filter(|n| n.parent == field && !n.hidden)
        .rfind(|n| n.bounds.size.width.0 == side && n.bounds.size.height.0 == side)
        .unwrap_or_else(|| panic!("no {side} button in {name}"));
    let inner = nodes
        .iter()
        .find(|n| n.parent == wrapper.id && n.bounds == wrapper.bounds)
        .unwrap_or(wrapper);
    app.screen()
        .press_target(&format!("view:{}", inner.id))
        .unwrap()
        .unwrap()
}

/// Whether `node`'s last style scales it to a small control's sink.
fn sinks(styles: &Arc<Mutex<HashMap<NodeId, ViewStyle>>>, node: NodeId) -> bool {
    let styles = styles.lock().unwrap();
    format!("{:?}", styles.get(&node).unwrap().transform).contains("0.9")
}

/// Held (the pressed state the platform reports), the chevron, the clear
/// button and a chip's remove button show it: the chevron and the cross
/// keep the hover's fill (a touch screen's only feedback), the remove
/// button its full opacity, and all sink as small controls do.
#[test]
fn held_field_buttons_and_chip_removes_show_the_press() {
    for desktop in [true, false] {
        let (mut app, styles) = common::start_styled::<Boxes>(desktop);
        let side = if desktop { 24.0 } else { 32.0 };
        let chevron = end_button_id(&app, "Long", side);
        let remove = app.screen().id("role:button[Remove Astro]").unwrap();
        // The clear button, once a value is set.
        open(&mut app, "Framework");
        app.press("role:option[Remix]").unwrap();
        app.wait_for("text:one:remix many:next+astro").unwrap();
        app.run_for(Duration::from_millis(400)).unwrap();
        let clear = app.screen().id("role:button[Clear]").unwrap();
        for id in [chevron, remove, clear] {
            app.engine().control().set_states(id, state::PRESSED);
        }
        app.run_for(Duration::from_millis(50)).unwrap();
        for (what, id) in [("chevron", chevron), ("clear", clear)] {
            assert_eq!(
                common::fill(&app, &format!("view:{id}")),
                light(BUTTON_GHOST_HOVER),
                "{what}, desktop {desktop}"
            );
            assert!(sinks(&styles, id), "{what}, desktop {desktop}");
        }
        let held = styles.lock().unwrap().get(&remove).unwrap().opacity;
        assert_eq!(held, 1.0, "remove, desktop {desktop}");
        assert!(sinks(&styles, remove), "remove, desktop {desktop}");
    }
}

/// A combobox in an open dialog, writing down the dialog's cancels and the
/// choices.
#[component]
fn InDialog() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    view()
        .child(
            dialog()
                .default_open(true)
                .on_cancel(move || log.update(|l| l.push("dialog-cancel".into())))
                .child(
                    dialog_content()
                        .child(dialog_title().child("Pick a framework"))
                        .child(
                            combobox()
                                .items(frameworks())
                                .placeholder("Select a framework")
                                .accessibility_label("Framework")
                                .on_change(move |v: &Vec<SharedString>| {
                                    let entry = format!("change:{}", v.join("+"));
                                    log.update(|l| l.push(entry));
                                }),
                        ),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

/// In a dialog, the list is presented over it; Escape closes the list
/// only, the focus back in the field (Down opens it again); a row chooses
/// and the dialog stays.
#[test]
fn in_a_dialog_the_list_is_on_top_and_escape_closes_it_first() {
    let mut app = start::<InDialog>(true);
    app.run_for(Duration::from_millis(400)).unwrap();
    // The dialog gave its first control, the field, the focus.
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("role:option[Remix]").unwrap());
    assert!(
        drawn_over(&app, "role:option[Remix]", "text:Pick a framework"),
        "the list is presented over the dialog"
    );

    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(!app.screen().matches("role:option[Remix]").unwrap());
    assert!(app.shows("Pick a framework"), "the dialog stays");
    assert!(!app.shows("dialog-cancel"));

    // The focus is back in the field: Down opens the list again.
    app.press_key("ArrowDown").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    app.press("role:option[Remix]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("log:change:remix"));
    assert!(app.shows("Pick a framework"));
}

/// The input follows the last chip, as wide as the rest of its row, at a
/// chip's height: on the chips' row while they leave it room, and on a row
/// of its own below them when they do not (the field grows).
#[test]
fn the_input_follows_the_last_chip_and_wraps_below_them() {
    let mut app = start::<Boxes>(true);
    let (astro, field) = chip_in_field(&app, "Frameworks", "Astro");
    let input = bounds(&app, "role:combobox[Frameworks]");
    assert_eq!(input.origin.y, astro.origin.y);
    assert_eq!(input.size.height, astro.size.height);
    assert_eq!(
        (input.origin.x - astro.origin.x - astro.size.width).0,
        6.0,
        "a chip's gap after the last chip"
    );
    // The rest of the row, to the end button.
    let button = end_button(&app, "Frameworks", 24.0);
    assert!(input.origin.x + input.size.width <= button.origin.x);
    assert!((button.origin.x - input.origin.x - input.size.width).0 < 8.0);
    // Every value: the chips wrap and the input stays after the last one.
    open(&mut app, "Frameworks");
    for title in ["SvelteKit", "Nuxt.js", "Remix"] {
        app.press(&format!("role:option[{title}]")).unwrap();
        app.run_for(Duration::from_millis(300)).unwrap();
    }
    app.wait_for("text:one: many:next+astro+sveltekit+nuxt+remix")
        .unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    let (remix, grown) = chip_in_field(&app, "Frameworks", "Remix");
    let input = bounds(&app, "role:combobox[Frameworks]");
    assert!(grown.size.height > field.size.height);
    assert_eq!(input.origin.y, remix.origin.y);
    assert_eq!((input.origin.x - remix.origin.x - remix.size.width).0, 6.0);
    assert!(input.size.width.0 >= 64.0);
    assert_eq!(
        (grown.origin.y + grown.size.height - input.origin.y - input.size.height).0,
        4.0
    );
}

/// Right to left, the input follows the last chip on its left.
#[test]
fn right_to_left_the_input_follows_the_last_chip_on_its_left() {
    let app = common::start_rtl::<Boxes>();
    let (astro, _) = chip_in_field(&app, "Frameworks", "Astro");
    let input = bounds(&app, "role:combobox[Frameworks]");
    assert_eq!(input.origin.y, astro.origin.y);
    assert_eq!((astro.origin.x - input.origin.x - input.size.width).0, 6.0);
}

/// Fields with several values whose app gave the field another height
/// (the chips centered in it) or another padding (the chips moved in).
#[component]
fn Restyled() -> impl IntoElement {
    let field = |label: &'static str, class: &'static str, values: [&'static str; 2]| {
        let picked = signal(values.map(SharedString::from).to_vec());
        combobox()
            .multiple(true)
            .items(frameworks())
            .value(move || Some(picked.get()))
            .on_change(move |v: &Vec<SharedString>| picked.set(v.clone()))
            .app_class(Some(SharedString::from(class)))
            .accessibility_label(label)
    };
    view()
        .flex_col()
        .gap(px(12.0))
        .p(px(20.0))
        .w(px(320.0))
        .child(field("Tall", "h-12", ["next", "astro"]))
        .child(field("Padded", "px-4 py-2", ["sveltekit", "remix"]))
}

/// The input follows the last chip however the app sized or padded the
/// field, as the chips do: on their line, a chip's gap after the last one.
#[test]
fn the_input_follows_the_last_chip_in_a_field_the_app_restyled() {
    for rtl in [false, true] {
        let mut app = if rtl {
            common::start_rtl::<Restyled>()
        } else {
            start::<Restyled>(true)
        };
        app.run_for(Duration::from_millis(100)).unwrap();
        for (name, last) in [("Tall", "Astro"), ("Padded", "Remix")] {
            let (chip, field) = chip_in_field(&app, name, last);
            let input = bounds(&app, &format!("role:combobox[{name}]"));
            if name == "Tall" {
                assert_eq!(field.size.height.0, 48.0, "the app's height");
                assert!(
                    chip.origin.y > field.origin.y + px(8.0),
                    "the chips centered"
                );
            } else {
                assert!(
                    chip.origin.y > field.origin.y + px(6.0),
                    "the chips padded in"
                );
            }
            assert_eq!(
                input.origin.y, chip.origin.y,
                "{name}, rtl {rtl}: on the chips' line"
            );
            let gap = if rtl {
                chip.origin.x - input.origin.x - input.size.width
            } else {
                input.origin.x - chip.origin.x - chip.size.width
            };
            assert_eq!(
                gap.0, 6.0,
                "{name}, rtl {rtl}: a chip's gap after the last chip"
            );
        }
    }
}

/// A combobox open from the start, its list presented as `presentation`
/// (`menu-list-presentation`) says.
fn presented(presentation: u8) -> impl IntoElement {
    // Narrower than the window: the popup is as wide as the field.
    view().w(px(240.0)).child(
        nsh_longbridge::theme_scope()
            .tokens(nsh_longbridge::ScopeTokens::new().set("menu-list-presentation", presentation))
            .child(
                combobox()
                    .items(frameworks())
                    .default_open(true)
                    .accessibility_label("Framework"),
            ),
    )
}

#[component]
fn AlwaysASheet() -> impl IntoElement {
    presented(2)
}

#[component]
fn AlwaysAPopup() -> impl IntoElement {
    presented(1)
}

/// `menu-list-presentation` reaches `nsh/base`'s `presentation`: 2 a sheet
/// across a desktop's window, 1 a popup on a touch screen.
#[test]
fn list_presentation_reaches_nsh_bases_presentation() {
    let mut app = start::<AlwaysASheet>(true);
    app.run_for(Duration::from_millis(600)).unwrap();
    let sheet = popup_of(&app, "role:option[Astro]");
    assert_eq!(size(&app, &format!("view:{sheet}")).0, 800.0);
    let mut app = start::<AlwaysAPopup>(false);
    app.run_for(Duration::from_millis(600)).unwrap();
    let popup = popup_of(&app, "role:option[Astro]");
    assert!(size(&app, &format!("view:{popup}")).0 < 800.0);
}
