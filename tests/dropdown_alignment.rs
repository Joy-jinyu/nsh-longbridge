//! Where a list opens against what opened it, in a headless engine, at
//! every size: the titles of a `Select`'s and a `Combobox`'s list start
//! where the field's text does (the Design Guides' "Inputs and lists share
//! padding"), group headings too; the chosen row's check stands under the
//! `Select`'s chevron; each list's start edge is its field's; and a
//! `DropdownMenu` opens on its trigger's start edge. A list opened from a
//! field that does not line up is a defect: a new field that opens a list
//! adds its case here.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{bounds, length, start};
use nsh_core::{MountItem, NodeId, Size as Viewport, geometry::Bounds, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    ButtonVariant, ScopeTokens, SelectItem, Size, button, combobox,
    components::input::padding_token, dropdown_menu, dropdown_menu_item,
    foundation::field::INPUT_BORDER_WIDTH, select, theme_scope,
};
use nsh_testing::Headless;

const SIZES: [Size; 4] = [Size::Xs, Size::Sm, Size::Md, Size::Lg];

#[derive(Clone, PartialEq, Props)]
struct FixtureProps {
    size: Size,
}

/// Each engine owns its size. Observe the input's content box from the
/// first frame so a change to the field's actual padding fails the test.
fn field<C: Component<Props = FixtureProps>>(
    size: Size,
    desktop: bool,
) -> (Headless, impl Fn(&Headless, &str) -> Points) {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root_with::<C>(move || FixtureProps {
            size,
        }))
    };
    config.environment.os = if desktop { Os::MacOs } else { Os::Ios };
    let mut app = Headless::start(config).unwrap();
    let insets = Arc::new(Mutex::new(HashMap::new()));
    let seen = insets.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::InputContent { id, content } = item {
                seen.lock().unwrap().insert(*id, content.origin.x);
            }
        }
    });
    app.first_render().unwrap();
    (app, move |app, selector| {
        let id = app.screen().id(selector).unwrap();
        bounds(app, selector).origin.x + insets.lock().unwrap()[&id]
    })
}

fn items() -> Vec<SelectItem> {
    vec![
        SelectItem::new("apple", "Apple").group("Fruits"),
        SelectItem::new("banana", "Banana").group("Fruits"),
    ]
}

/// A select with "Apple" chosen, on a side of its trigger.
#[component]
fn Chosen(props: FixtureProps) -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).child(
        select()
            .items(items())
            .size(props.size)
            .cover(Some(false))
            .default_value(Some(SharedString::from("apple")))
            .accessibility_label("Fruit")
            .app_class(Some("w-[180px]".into())),
    )
}

/// A combobox with a single input.
#[component]
fn Typed(props: FixtureProps) -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).w(px(300.0)).child(
        combobox()
            .items(items())
            .size(props.size)
            .placeholder("Pick a fruit")
            .accessibility_label("Fruit"),
    )
}

/// A dropdown menu on an outline button.
#[component]
fn Menu() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(120.0)).items_start().child(
        dropdown_menu()
            .trigger(button().variant(ButtonVariant::Outline).child("Open"))
            .child(dropdown_menu_item().child("Profile"))
            .child(dropdown_menu_item().child("A much longer item")),
    )
}

fn open(app: &mut Headless, selector: &str) {
    app.press(selector).unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
}

/// The children of `selector`'s view, from its start to its end, with
/// their bounds.
fn children(app: &Headless, selector: &str) -> Vec<(NodeId, Bounds<Points>)> {
    let screen = app.screen();
    let parent = screen.id(selector).unwrap();
    let mut children: Vec<_> = screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == parent)
        .map(|n| (n.id, n.bounds))
        .collect();
    children.sort_by(|a, b| a.1.origin.x.0.total_cmp(&b.1.origin.x.0));
    children
}

/// The surface (the nearest view around `selector` with a fill).
fn surface(app: &Headless, selector: &str) -> Bounds<Points> {
    let nodes = app.screen().layout_nodes();
    let mut at = app.screen().id(selector).unwrap();
    loop {
        let parent = nodes.iter().find(|n| n.id == at).unwrap().parent;
        let style = app.screen().view_style(&format!("view:{parent}")).unwrap();
        if style.is_some_and(|s| s.background_color.is_some()) {
            return nodes.iter().find(|n| n.id == parent).unwrap().bounds;
        }
        at = parent;
    }
}

#[test]
fn a_selects_titles_and_headings_start_where_its_value_does() {
    for size in SIZES {
        let (mut app, _) = field::<Chosen>(size, true);
        let trigger = bounds(&app, "role:combobox[Fruit]");
        let value = bounds(&app, "text:Apple").origin.x;
        assert_eq!(
            (value - trigger.origin.x).0,
            length(INPUT_BORDER_WIDTH) + length(padding_token(size)),
            "{size:?}"
        );
        open(&mut app, "role:combobox[Fruit]");
        let list = surface(&app, "role:option[Banana]");
        assert_eq!(list.origin.x, trigger.origin.x, "{size:?}: the start edge");
        assert_eq!(
            bounds(&app, "text:Banana").origin.x,
            value,
            "{size:?}: a title"
        );
        assert_eq!(
            bounds(&app, "text:Fruits").origin.x,
            value,
            "{size:?}: a heading"
        );
    }
}

#[test]
fn the_chosen_rows_check_stands_under_the_selects_chevron() {
    for size in SIZES {
        let (mut app, _) = field::<Chosen>(size, true);
        let chevron = children(&app, "role:combobox[Fruit]").last().unwrap().1;
        open(&mut app, "role:combobox[Fruit]");
        // The row's content (wrapped by the row) is the title, then the check.
        let mut content = children(&app, "role:option[Apple]");
        while content.len() == 1 {
            content = children(&app, &format!("view:{}", content[0].0));
        }
        let check = content.last().unwrap().1;
        assert_eq!(check.origin.x, chevron.origin.x, "{size:?}");
        assert_eq!(check.size.width, chevron.size.width, "{size:?}");
    }
}

#[test]
fn a_comboboxs_titles_start_where_its_text_does() {
    for size in SIZES {
        let (mut app, input_x) = field::<Typed>(size, true);
        // The input inside the field's edge, its text after its padding.
        let input = bounds(&app, "role:combobox[Fruit]");
        let field = input.origin.x.0 - length(INPUT_BORDER_WIDTH);
        let text = input_x(&app, "role:combobox[Fruit]");
        open(&mut app, "role:combobox[Fruit]");
        let list = surface(&app, "role:option[Banana]");
        assert_eq!(list.origin.x.0, field, "{size:?}: the start edge");
        for part in ["text:Banana", "text:Fruits"] {
            assert_eq!(bounds(&app, part).origin.x, text, "{size:?}: {part}");
        }
    }
}

#[test]
fn a_dropdown_menu_opens_on_its_triggers_start_edge() {
    let mut app = start::<Menu>(true);
    let trigger = bounds(&app, "role:button[Open]");
    open(&mut app, "role:button[Open]");
    let menu = surface(&app, "role:menuitem[Profile]");
    assert_eq!(menu.origin.x, trigger.origin.x);
    assert!(menu.origin.y > trigger.origin.y + trigger.size.height);
}

const LONG: &str = "A title much wider than the field";

/// Different field and popup borders, and at xs less room for the
/// list's gutter than the usual menu padding.
#[component]
fn Searchable(props: FixtureProps) -> impl IntoElement {
    let mut choices = items();
    choices.push(SelectItem::new("long", LONG).group("Fruits"));
    theme_scope()
        .tokens(
            ScopeTokens::new()
                .set("input-padding-x-xs", "2px")
                .set("input-padding-x-sm", "12px")
                .set("input-border-width", "3px")
                .set("menu-padding", "7px")
                .set("menu-item-font-size-xs", "14px")
                .set("menu-item-font-size-sm", "14px")
                .set("menu-item-padding-x", "11px")
                .set("menu-sheet-padding", "9px"),
        )
        .child(
            view()
                .pt(px(40.0))
                .pl(px(40.0))
                .items_start()
                .child(
                    text(LONG)
                        .test_id("ruler")
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .whitespace_nowrap(),
                )
                .child(
                    select()
                        .size(props.size)
                        .items(choices)
                        .default_value(Some("apple".into()))
                        .accessibility_label("Fruit")
                        .app_class(Some("w-[180px]".into()))
                        .searchable(true)
                        .search_test_id("search"),
                ),
        )
}

#[test]
fn a_scoped_field_and_its_popup_can_have_different_edges() {
    for size in [Size::Sm, Size::Xs] {
        let (mut app, input_x) = field::<Searchable>(size, true);
        let x = bounds(&app, "text:Apple").origin.x;
        open(&mut app, "role:combobox[Fruit]");
        for part in ["text:Banana", "text:Fruits"] {
            assert_eq!(bounds(&app, part).origin.x, x, "{size:?}: {part}");
        }
        assert_eq!(input_x(&app, "id:search"), x, "{size:?}: search");

        // The popup grows by the same inset on both sides of the longest
        // title. Only the measured title is rounded up.
        let inset = x - bounds(&app, "role:combobox[Fruit]").origin.x;
        let popup = surface(&app, "role:option[Banana]");
        let whole = bounds(&app, "id:ruler").size.width;
        let title = bounds(&app, &format!("role:option[{LONG}] >> text:{LONG}"));
        assert!(title.size.width >= whole, "{size:?}: title clipped");
        let room = popup.size.width - inset * 2.0;
        assert!(
            room >= whole && room <= whole + px(1.0),
            "{size:?}: {room:?} vs {whole:?}"
        );
    }
}

#[test]
fn a_sheet_uses_its_own_gutter_and_the_menu_row_padding() {
    let (mut app, input_x) = field::<Searchable>(Size::Xs, false);
    open(&mut app, "role:combobox[Fruit]");
    let row = bounds(&app, "role:option[Banana]");
    assert_eq!(row.origin.x, px(9.0));
    assert_eq!(input_x(&app, "id:search"), px(20.0));
    for part in ["text:Banana", "text:Fruits"] {
        assert_eq!(bounds(&app, part).origin.x, px(20.0), "{part}");
    }
}

#[component]
fn Customized(props: FixtureProps) -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).child(
        select()
            .items(items())
            .size(props.size)
            .accessibility_label("Fruit")
            .searchable(true)
            .search_test_id("search")
            .app_class(Some("w-[180px]".into()))
            .item_class(Some("px-[17px]".into()))
            .label_class(Some("px-[15px]".into()))
            .search_class(Some("px-[19px]".into())),
    )
}

#[test]
fn the_apps_padding_classes_win_over_the_default_insets() {
    let (mut app, input_x) = field::<Customized>(Size::Sm, true);
    open(&mut app, "role:combobox[Fruit]");
    let row = bounds(&app, "role:option[Banana]");
    assert_eq!(
        bounds(&app, "text:Banana").origin.x - row.origin.x,
        px(17.0)
    );
    assert_eq!(
        bounds(&app, "text:Fruits").origin.x - row.origin.x,
        px(15.0)
    );
    assert_eq!(
        input_x(&app, "id:search") - bounds(&app, "id:search").origin.x,
        px(19.0)
    );
}
