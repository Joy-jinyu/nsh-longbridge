//! `Table` in a headless engine: the roles screen readers get, row heights
//! on a pointer and on a touch screen, the selected and lit rows, the
//! body's last row without its edge (an edge taking no room), a control
//! of the table's size fitting its row on whole points, a cell holding a
//! `Checkbox` without its end padding, a `Skeleton` and a `Progress` as wide as their cells, a
//! label that wraps, figures of one width, a scope's tokens reaching
//! the look, a cut value whole for screen readers and in a tooltip, and a
//! table in a selectable view selecting across its cells.

mod common;

use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};

use common::{Styles, bounds, css, fill, light, start, start_styled, style};
use nsh_core::{
    EllipsizeMode, FontVariant, MountItem, NodeId, element::TextSelectionEvent, prelude::*,
};
use nsh_longbridge::{
    ButtonVariant, ScopeTokens, Size, button, checkbox,
    components::table::{
        TABLE_BORDER, TABLE_HEAD_BORDER, TABLE_ROW_HOVER, TABLE_ROW_SELECTED, TABLE_STICKY_HEADER,
    },
    dropdown_menu, dropdown_menu_item, progress, skeleton, table, table_body, table_caption,
    table_cell, table_footer, table_head, table_header, table_row, theme_scope, tooltip,
};
use nsh_testing::{DragOptions, Headless};

/// An invoice table: a header, three rows (the second selected, a box in
/// the first, a menu in the third), a footer and a caption; a button adds
/// and removes a row.
#[component]
fn Invoices() -> impl IntoElement {
    let extra = signal(false);
    let picked = signal(false);
    view()
        .w(px(400.0))
        .child(
            table()
                .accessibility_label("Invoices")
                .child(
                    table_header().child(
                        table_row()
                            .test_id("head")
                            .child(table_head().child("Invoice"))
                            .child(table_head().child("Amount")),
                    ),
                )
                .child(
                    table_body()
                        .child(
                            table_row()
                                .test_id("r1")
                                .child(
                                    table_cell()
                                        .test_id("box")
                                        .app_class(Some("flex-none".into()))
                                        .child(
                                            checkbox()
                                                .accessibility_label("Select INV001")
                                                .checked(picked)
                                                .on_change(move |c: &bool| picked.set(*c)),
                                        ),
                                )
                                .child(table_cell().test_id("c1").child("INV001")),
                        )
                        .child(
                            table_row()
                                .test_id("r2")
                                .selected(true)
                                .child(table_cell().child("INV002"))
                                .child(table_cell().child("$150.00")),
                        )
                        .child(
                            table_row()
                                .test_id("r3")
                                .child(table_cell().child("INV003"))
                                .child(
                                    table_cell().child(
                                        dropdown_menu()
                                            .trigger(
                                                button()
                                                    .variant(ButtonVariant::Ghost)
                                                    .child("Actions"),
                                            )
                                            .child(dropdown_menu_item().child("Copy")),
                                    ),
                                ),
                        )
                        .child(when(extra, || {
                            table_row()
                                .test_id("r4")
                                .child(table_cell().child("INV004"))
                                .child(table_cell().child("$90.00"))
                        })),
                )
                .child(
                    table_footer().child(
                        table_row()
                            .test_id("foot")
                            .child(table_cell().child("Total"))
                            .child(table_cell().child("$750.00")),
                    ),
                )
                .child(table_caption().child("Recent invoices.")),
        )
        .child(
            view()
                .test_id("add")
                .w(px(40.0))
                .h(px(40.0))
                .on_press(move || extra.update(|e| *e = !*e)),
        )
        .child(view().test_id("away").w(px(200.0)).h(px(40.0)))
}

/// The row's bottom edge: how thick a line its inset shadow draws along
/// its bottom (0 without one); and how much of its height it leaves its
/// cells (they stretch across the rest), which must be all of it.
fn bottom_edge(app: &Headless, styles: &Styles, selector: &str) -> f32 {
    let row = height(app, selector);
    let cell = app
        .screen()
        .layout(&format!("{selector} >> role:cell >> nth=0"))
        .unwrap()
        .or_else(|| {
            app.screen()
                .layout(&format!("{selector} >> role:columnheader >> nth=0"))
                .unwrap()
        })
        .unwrap_or_else(|| panic!("no cell in {selector}"))
        .bounds
        .size
        .height
        .0;
    assert_eq!(cell, row, "the edge takes no room from {selector}'s cells");
    style(app, styles, selector)
        .effects
        .as_ref()
        .and_then(|e| {
            e.box_shadows
                .iter()
                .find(|b| b.inset && b.is_visible() && b.offset_x.0 == 0.0 && b.blur.0 == 0.0)
        })
        .map_or(0.0, |b| -b.offset_y.0)
}

fn height(app: &Headless, selector: &str) -> f32 {
    bounds(app, selector).size.height.0
}

#[test]
fn screen_readers_get_the_table_roles_and_the_selected_row() {
    let app = start::<Invoices>(true);
    let screen = app.screen();
    assert!(screen.matches("role:table[Invoices]").unwrap());
    assert_eq!(screen.count("role:rowgroup").unwrap(), 3);
    assert_eq!(screen.count("role:row").unwrap(), 5);
    assert_eq!(screen.count("role:columnheader").unwrap(), 2);
    assert!(screen.accessibility_state("id:r2").unwrap().selected);
    assert!(!screen.accessibility_state("id:r1").unwrap().selected);
}

#[test]
fn rows_are_the_control_height_and_the_header_a_step_taller() {
    let desktop = start::<Invoices>(true);
    assert_eq!(height(&desktop, "id:r2"), 32.0);
    assert_eq!(height(&desktop, "id:head"), 36.0);
    let touch = start::<Invoices>(false);
    assert_eq!(height(&touch, "id:r2"), 40.0);
    assert_eq!(height(&touch, "id:head"), 44.0);
}

/// ★ NSH gaps 2 / 6: the body's last row draws no edge, after rows are
/// added and removed; the header's row keeps its edge; the footer's last
/// row has none.
#[test]
fn the_last_row_of_the_body_draws_no_edge() {
    let (mut app, styles) = start_styled::<Invoices>(true);
    assert_eq!(bottom_edge(&app, &styles, "id:head"), 1.0);
    assert_eq!(bottom_edge(&app, &styles, "id:r1"), 1.0);
    assert_eq!(bottom_edge(&app, &styles, "id:r3"), 0.0);
    assert_eq!(bottom_edge(&app, &styles, "id:foot"), 0.0);
    app.press("id:add").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(bottom_edge(&app, &styles, "id:r3"), 1.0);
    assert_eq!(bottom_edge(&app, &styles, "id:r4"), 0.0);
    app.press("id:add").unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    assert_eq!(bottom_edge(&app, &styles, "id:r3"), 0.0);
}

/// Rows of each size holding a `Checkbox` and a menu's `Button` of that
/// size, over a row of text.
#[component]
fn Controls() -> impl IntoElement {
    view()
        .w(px(400.0))
        .child(sized(
            Size::Xs,
            ["xs-controls", "xs-box", "xs-button", "xs-text"],
        ))
        .child(sized(
            Size::Sm,
            ["sm-controls", "sm-box", "sm-button", "sm-text"],
        ))
        .child(sized(
            Size::Md,
            ["md-controls", "md-box", "md-button", "md-text"],
        ))
        .child(sized(
            Size::Lg,
            ["lg-controls", "lg-box", "lg-button", "lg-text"],
        ))
}

/// A table of `size`: a row of controls and a row of text, with these ids.
fn sized(size: Size, [controls, boxed, pressed, text]: [&'static str; 4]) -> impl IntoElement {
    table().size(size).child(
        table_body()
            .child(
                table_row()
                    .test_id(controls)
                    .child(
                        table_cell().child(
                            checkbox()
                                .test_id(boxed)
                                .size(size)
                                .accessibility_label("Pick"),
                        ),
                    )
                    .child(
                        table_cell().child(
                            dropdown_menu()
                                .trigger(button().test_id(pressed).size(size).child("Actions"))
                                .child(dropdown_menu_item().child("Copy")),
                        ),
                    ),
            )
            .child(
                table_row()
                    .test_id(text)
                    .child(table_cell().child("INV001")),
            ),
    )
}

/// uisweep invariant: the edge takes no room, so a control of the table's
/// size fits a row of that size without making it taller, and what is
/// centered on a row (a box, a button, a line of text) lands on whole
/// points.
#[test]
fn a_control_of_the_tables_size_fits_its_row_on_whole_points() {
    let app = start::<Controls>(true);
    for name in ["xs", "sm", "md", "lg"] {
        let row = bounds(&app, &format!("id:{name}-controls"));
        let text_row = bounds(&app, &format!("id:{name}-text"));
        assert_eq!(
            row.size.height.0, text_row.size.height.0,
            "{name}: a row holding controls is as tall as a row of text"
        );
        let button = bounds(&app, &format!("id:{name}-button"));
        assert_eq!(
            button.size.height.0, row.size.height.0,
            "{name}: the button fills the row"
        );
        for part in [
            bounds(&app, &format!("id:{name}-box")),
            button,
            bounds(&app, &format!("id:{name}-text >> text:INV001")),
        ] {
            let top = part.origin.y.0 - row.origin.y.0;
            assert_eq!(
                top,
                top.round(),
                "{name}: {part:?} on whole points in {row:?}"
            );
        }
    }
}

/// ★ NSH gaps 2 / 6: a cell holding a library `Checkbox` drops its end
/// padding, and centers the box on the row (not on a text's baseline).
#[test]
fn a_cell_holding_a_checkbox_drops_its_end_padding() {
    let app = start::<Invoices>(true);
    let cell = bounds(&app, "id:box");
    let check = bounds(&app, "role:checkbox[Select INV001]");
    assert_eq!(
        check.origin.x.0 - cell.origin.x.0,
        8.0,
        "start padding kept"
    );
    // As wide as its content (`flex-none`): the start padding and the box.
    assert_eq!(
        cell.size.width.0,
        8.0 + check.size.width.0,
        "no end padding"
    );
    let middle = |b: nsh_core::geometry::Bounds<Points>| b.origin.y.0 + b.size.height.0 / 2.0;
    assert!(
        (middle(check) - middle(cell)).abs() <= 0.5,
        "the box is centered on the row"
    );
}

/// The selected row's fill, the hover fill under the pointer (not on the
/// header's row), and the edge color.
#[test]
fn selected_and_hovered_rows_take_their_fills() {
    let mut app = start::<Invoices>(true);
    assert_eq!(fill(&app, "id:r2"), light(TABLE_ROW_SELECTED));
    assert_eq!(fill(&app, "id:r1"), None);
    app.hover("id:r1").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:r1"), light(TABLE_ROW_HOVER));
    app.hover("id:head").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:head"), None);
}

/// ★ NSH gaps 3: a row holding an open `DropdownMenu` is lit as under the
/// pointer until the menu closes.
#[test]
fn a_row_holding_an_open_menu_stays_lit() {
    let mut app = start::<Invoices>(true);
    app.hover("id:away").unwrap();
    assert_eq!(fill(&app, "id:r3"), None);
    app.press("role:button[Actions]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Copy"));
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:r3"), light(TABLE_ROW_HOVER));
    app.press("role:menuitem[Copy]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:r3"), None);
}

/// A narrow table: a long label is one line in one cell and wraps in
/// another with `labelClass="whitespace-normal"`.
#[component]
fn Narrow() -> impl IntoElement {
    let long = "A long description that does not fit on one line of a narrow cell";
    view().w(px(240.0)).child(
        table().child(
            table_body()
                .child(table_row().test_id("cut").child(table_cell().child(long)))
                .child(
                    table_row().test_id("wraps").child(
                        table_cell()
                            .label_class(Some("whitespace-normal".into()))
                            .child(long),
                    ),
                ),
        ),
    )
}

/// ★ NSH gaps 5: `whitespace-normal` after the label's `truncate` gives
/// back wrapping.
#[test]
fn a_later_class_lifts_the_one_line() {
    let app = start::<Narrow>(true);
    assert_eq!(height(&app, "id:cut"), 32.0);
    assert!(
        height(&app, "id:wraps") > 32.0,
        "the label wraps: {}",
        height(&app, "id:wraps")
    );
}

/// A loading row: a `Skeleton` and a `Progress`, each as wide as its cell.
#[component]
fn Loading() -> impl IntoElement {
    view().w(px(400.0)).child(
        table().child(
            table_body().child(
                table_row()
                    .child(
                        table_cell().test_id("bar-cell").child(
                            skeleton()
                                .test_id("bar")
                                .app_class(Some("h-3.5 w-full".into())),
                        ),
                    )
                    .child(
                        table_cell()
                            .test_id("progress-cell")
                            .child(progress().test_id("progress").value(40.0)),
                    ),
            ),
        ),
    )
}

/// A `Skeleton` or a `Progress` in a cell is placed as it is, not inside
/// the cell's text (where it would have no width), and keeps the padding.
#[test]
fn a_skeleton_and_a_progress_fill_their_cells() {
    let app = start::<Loading>(true);
    for (cell, part) in [
        ("id:bar-cell", "id:bar"),
        ("id:progress-cell", "id:progress"),
    ] {
        let cell = bounds(&app, cell);
        let part = bounds(&app, part);
        assert_eq!(part.origin.x.0 - cell.origin.x.0, 8.0, "start padding kept");
        assert_eq!(
            part.size.width.0,
            cell.size.width.0 - 16.0,
            "as wide as the cell"
        );
    }
}

/// A small table, and a scope changing the selected fill and a sticky
/// header's fill.
#[component]
fn Scoped() -> impl IntoElement {
    view()
        .child(
            table().size(Size::Sm).child(
                table_body().child(table_row().test_id("small").child(table_cell().child("A"))),
            ),
        )
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("table-row-selected", "#2563eb")
                        .set("table-sticky-header", "#16a34a"),
                )
                .child(
                    table()
                        .child(
                            table_header()
                                .sticky(true)
                                .test_id("sticky")
                                .child(table_row().child(table_head().child("Title"))),
                        )
                        .child(
                            table_body().child(
                                table_row()
                                    .test_id("scoped")
                                    .selected(true)
                                    .child(table_cell().child("B")),
                            ),
                        ),
                ),
        )
        .child(
            table().child(
                table_header()
                    .sticky(true)
                    .test_id("plain-sticky")
                    .child(table_row().child(table_head().child("Plain"))),
            ),
        )
        .child(table_caption().child("Caption"))
}

#[test]
fn a_scope_reaches_the_selected_and_sticky_fills() {
    let app = start::<Scoped>(true);
    assert_eq!(height(&app, "id:small"), 28.0);
    assert_eq!(fill(&app, "id:scoped"), common::css("#2563eb"));
    assert_eq!(fill(&app, "id:sticky"), common::css("#16a34a"));
    assert_eq!(fill(&app, "id:plain-sticky"), light(TABLE_STICKY_HEADER));
}

/// ★ NSH gaps 3, from TSX: a `DropdownMenu` in a cell lights its row.
#[test]
fn from_tsx_a_row_holding_an_open_menu_stays_lit() {
    let mut app = common::start_tsx("tests/tsx/table.tsx", true);
    app.hover("id:away").unwrap();
    assert_eq!(fill(&app, "id:row"), None);
    app.press("role:button[Actions]").unwrap();
    app.run_for(Duration::from_millis(400)).unwrap();
    assert!(app.shows("Copy"));
    app.hover("id:away").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(fill(&app, "id:row"), light(TABLE_ROW_HOVER));
    // A column's classes win over the cell's share; `items-end` over its
    // alignment.
    assert_eq!(bounds(&app, "id:fixed").size.width.0, 100.0);
    let amount = bounds(&app, "id:amount");
    let text = bounds(&app, "id:amount >> text:$250.00");
    let end = |b: nsh_core::geometry::Bounds<Points>| b.origin.x.0 + b.size.width.0;
    assert_eq!(end(amount) - end(text), 8.0);
}

/// From TSX, `tooltip` is a host prop of `TableCell`: a cut value's cell
/// shows it whole under the pointer.
#[test]
fn from_tsx_a_cells_tooltip_shows_its_whole_value() {
    let mut app = common::start_tsx("tests/tsx/table.tsx", true);
    assert_eq!(app.screen().count("id:tip").unwrap(), 0);
    app.hover("id:note").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(
        app.screen().count("id:tip").unwrap(),
        1,
        "the tooltip shows"
    );
}

/// Numbers line up in their column: every cell's figures are one width
/// (tabular), set once on the table and inherited.
#[test]
fn numbers_take_tabular_figures() {
    let app = start::<Invoices>(true);
    for cell in ["text:$150.00", "text:INV001", "text:Amount"] {
        let style = app.screen().span_style(cell).unwrap();
        assert_ne!(
            style.font_variant.0 & FontVariant::TABULAR_NUMS,
            0,
            "{cell}: {style:?}"
        );
    }
}

const LONG: &str = "Refund for a duplicate charge on the March invoice";

/// A long value in a narrow column: the cell, wrapped in a view that takes
/// the column's share and the tooltip (a Rust component takes none).
#[component]
fn Truncated() -> impl IntoElement {
    view().w(px(240.0)).pt(px(80.0)).child(
        table().child(
            table_body().child(
                table_row().child(table_cell().child("INV001")).child(
                    view()
                        .test_id("tipped")
                        .flex_row()
                        .flex_1()
                        .min_w(px(0.0))
                        .tooltip(tooltip().test_id("tip").delay(0.0).child(LONG))
                        .child(table_cell().test_id("long").child(LONG)),
                ),
            ),
        ),
    )
}

/// A cut value keeps its whole text (what screen readers read), and the
/// tooltip around its cell shows it in full under the pointer.
#[test]
fn a_cut_value_keeps_its_text_and_shows_it_in_a_tooltip() {
    let mut app = start::<Truncated>(true);
    let cell = bounds(&app, "id:long");
    let label = bounds(&app, &format!("id:long >> text:{LONG}"));
    assert_eq!(cell, bounds(&app, "id:tipped"), "the cell fills its view");
    assert!(
        label.size.width.0 <= cell.size.width.0 - 16.0,
        "one line inside the cell's padding: {label:?}"
    );
    assert_eq!(height(&app, "id:long"), 32.0, "one line");
    assert_eq!(app.screen().count("id:tip").unwrap(), 0);
    app.hover("id:tipped").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert_eq!(
        app.screen().count("id:tip").unwrap(),
        1,
        "the tooltip shows"
    );
    assert_eq!(
        app.screen()
            .count(&format!("id:tip >> text:{LONG}"))
            .unwrap(),
        1,
        "with the whole value"
    );
}

/// A table in a selectable view: a drag selects across its cells, as a
/// browser page's table does.
#[component]
fn Copyable() -> impl IntoElement {
    let picked = signal(String::new());
    view()
        .w(px(400.0))
        .child(
            view()
                .selectable(true)
                .on_text_selection_change(move |e: &TextSelectionEvent| picked.set(e.text.clone()))
                .child(
                    table().child(
                        table_body().child(
                            table_row()
                                .child(table_cell().child("INV002"))
                                .child(table_cell().child("$150.00")),
                        ),
                    ),
                ),
        )
        .child(text(move || format!("Picked: {}", picked.get())).test_id("picked"))
}

/// Cell text is not selectable by default on native platforms; in a
/// selectable view a drag from one cell to the next selects both values.
#[test]
fn a_table_in_a_selectable_view_selects_across_its_cells() {
    let mut app = start::<Copyable>(true);
    assert!(app.screen().in_selectable_view("text:INV002").unwrap());
    app.drag(
        "text:INV002",
        point(px(220.0), px(0.0)),
        DragOptions::default(),
    )
    .unwrap();
    app.run_for(Duration::from_millis(50)).unwrap();
    let screen = app.screen();
    let picked = screen
        .texts()
        .into_iter()
        .find(|t| t.starts_with("Picked:"))
        .unwrap_or_default()
        .to_owned();
    assert!(picked.contains("002\t$150"), "{picked}");
}

/// How each text the host got is cut: its line clamp and ellipsis.
type Cuts = Arc<Mutex<HashMap<NodeId, (u32, EllipsizeMode)>>>;

/// `C` on a desktop, recording how its texts are cut.
fn start_cut<C: Component<Props = ()>>() -> (Headless, Cuts) {
    let mut config = nsh_engine::EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(600.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..nsh_engine::EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = nsh_core::platform::Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    let cuts = Cuts::default();
    let seen = cuts.clone();
    app.observe(move |_, batch| {
        for item in &batch.items {
            if let MountItem::Text { id, text, .. } = item {
                seen.lock()
                    .unwrap()
                    .insert(*id, (text.max_lines, text.ellipsize));
            }
        }
    });
    app.first_render().unwrap();
    (app, cuts)
}

/// A cell's one line ends in an ellipsis: NSH draws one only on a clamped
/// text, so the label is clamped to a line; a label that wraps
/// (`labelClass="whitespace-normal"`) is not clamped.
#[test]
fn a_cut_value_ends_in_an_ellipsis() {
    let (app, cuts) = start_cut::<Narrow>();
    let cut = |selector: &str| {
        let id = app.screen().id(selector).unwrap();
        cuts.lock().unwrap().get(&id).copied().unwrap()
    };
    let long = "text:A long description that does not fit on one line of a narrow cell";
    assert_eq!(
        cut(&format!("id:cut >> {long}")),
        (1, EllipsizeMode::Tail),
        "one line, an ellipsis at its end"
    );
    assert_eq!(cut(&format!("id:wraps >> {long}")).0, 0, "wraps, unclamped");
}

/// A table whose rows hold a popover, a menu, a select and a box, on a
/// page the app swaps for another (a router's page change), and back: what
/// is in the rows leaves the rows alone once they are gone.
#[test]
fn a_page_taken_down_with_its_table_leaves_no_panic() {
    use std::sync::atomic::Ordering;
    let disposed = common::disposed_reads();
    let mut app = common::start_tsx("tests/tsx/table_page.tsx", true);
    for _ in 0..4 {
        app.press("id:swap").unwrap();
        app.run_for(Duration::from_millis(50)).unwrap();
    }
    assert!(app.screen().matches("text:INV001").unwrap());
    // One opened and left open as the page goes.
    app.press("text:Note INV001").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("text:A note").unwrap());
    app.press("id:swap").unwrap();
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.screen().matches("text:Another page").unwrap());
    assert_eq!(disposed.load(Ordering::SeqCst), 0);
}

/// The edge color of row `selector`'s inset bottom edge.
fn edge_color(app: &Headless, styles: &Styles, selector: &str) -> Option<u32> {
    style(app, styles, selector).effects.as_ref().and_then(|e| {
        e.box_shadows
            .iter()
            .find(|b| b.inset && b.is_visible() && b.blur.0 == 0.0)
            .map(|b| b.color.0)
    })
}

/// A header and two rows in a scope that sets `table-head-border` apart
/// from `table-border`.
#[component]
fn HeadEdge() -> impl IntoElement {
    view().w(px(400.0)).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("table-border", "#f1f1f1")
                    .set("table-head-border", "#d4d4d8"),
            )
            .child(
                table()
                    .accessibility_label("Edges")
                    .child(
                        table_header().child(
                            table_row()
                                .test_id("head")
                                .child(table_head().child("Invoice")),
                        ),
                    )
                    .child(
                        table_body()
                            .child(table_row().test_id("a").child(table_cell().child("INV-1")))
                            .child(table_row().test_id("b").child(table_cell().child("INV-2"))),
                    ),
            ),
    )
}

/// The header's row draws its edge in `table-head-border`, the body's rows
/// theirs in `table-border`; by default the two are the same.
#[test]
fn the_header_edge_takes_its_own_color() {
    let (app, styles) = start_styled::<HeadEdge>(true);
    assert_eq!(edge_color(&app, &styles, "id:head"), css("#d4d4d8"));
    assert_eq!(edge_color(&app, &styles, "id:a"), css("#f1f1f1"));
    assert_eq!(light(TABLE_HEAD_BORDER), light(TABLE_BORDER));
    let (app, styles) = start_styled::<Invoices>(true);
    assert_eq!(
        edge_color(&app, &styles, "id:head"),
        edge_color(&app, &styles, "id:r1")
    );
}

/// Three body rows under `table-row-stripe-visible` 1, the second selected
/// in `selected`.
#[component]
fn Striped() -> impl IntoElement {
    let row = |id: &'static str, selected: bool| {
        table_row()
            .test_id(id)
            .selected(selected)
            .child(table_cell().child(id))
    };
    view()
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("table-row-stripe-visible", "1")
                        .set("table-row-stripe", "#2563eb"),
                )
                .child(
                    table().child(
                        table_body()
                            .child(row("s1", false))
                            .child(row("s2", false))
                            .child(row("s3", false))
                            .child(row("s4", true)),
                    ),
                ),
        )
        .child(table().child(table_body().child(row("p1", false)).child(row("p2", false))))
}

#[test]
fn table_row_stripe_visible_fills_every_other_body_row() {
    let app = start::<Striped>(true);
    assert_eq!(fill(&app, "id:s1"), None);
    assert_eq!(fill(&app, "id:s2"), common::css("#2563eb"));
    assert_eq!(fill(&app, "id:s3"), None);
    // A selected row keeps its own fill.
    assert_eq!(fill(&app, "id:s4"), light(TABLE_ROW_SELECTED));
    // Off by default.
    assert_eq!(fill(&app, "id:p2"), None);
}
