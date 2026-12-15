//! `DataTable` in a headless engine: row heights at a size on a pointer
//! and on a touch screen, a scope's tokens and a forced appearance reaching
//! a selected row, the app's part classes after the library's, the resize
//! line under the pointer, and the checkbox column (a box's press reports
//! the app's data row, the boxes follow `checkedRows` through a sort, the
//! "select all" box, column indexes as the app counts them), the empty
//! state centered under the titles, figures of one width; the keyboard's
//! focus ring (out after the second Escape), the selected row told from
//! the checked ones, a selected column's cells, a range of cells drawn in
//! the app's columns; the
//! title's box with rows not loaded, a Shift press's range of boxes, and
//! the library's cells read as the table's own (font, rise and fall,
//! place, a fit's width with the cells' padding).

mod common;

use std::sync::Mutex;

use common::{Styles, bounds, fill, light, start, start_styled};
use nsh_core::{
    Checked, FontVariant, NodeId,
    element::{ComponentRef, component_ref},
    prelude::*,
};
use nsh_longbridge::{
    DataTableCell, DataTableCellPosition, DataTableCellRange, DataTableClasses, DataTableColumn,
    DataTableEvent, DataTablePress, DataTableRows, DataTableSelection, DataTableSort,
    DataTableSortDirection, ScopeTokens, ThemeAppearance,
    components::{
        data_table::{DATA_TABLE_RESIZE_HANDLE_HOVER, DATA_TABLE_SELECTION_OUTLINE},
        table::{TABLE_ROW_HOVER, TABLE_ROW_SELECTED},
    },
    data_table,
    theme::semantic::RING,
    theme_scope,
};
use nsh_testing::Headless;

fn column(key: &str, title: &str) -> DataTableColumn {
    let mut c = DataTableColumn::default();
    c.key = key.to_owned().into();
    c.title = Some(title.to_owned().into());
    c.width = Some(px(120.0));
    c.sortable = true;
    c
}

const NAMES: [&str; 4] = ["Ada", "Ben", "Cy", "Dee"];
const AMOUNTS: [f64; 4] = [250.0, 150.0, 350.0, 450.0];

/// The rows in `order` (indexes into the names).
fn rows(order: &[usize]) -> DataTableRows {
    DataTableRows::new(order.len())
        .texts("name", order.iter().map(|&i| NAMES[i]))
        .numbers("amount", order.iter().map(|&i| AMOUNTS[i]))
}

/// What the tables reported, in order.
static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn note(s: String) {
    SEEN.lock().unwrap().push(s);
}

fn seen() -> Vec<String> {
    SEEN.lock().unwrap().clone()
}

fn forget() {
    SEEN.lock().unwrap().clear();
}

/// Payments with a checkbox column: the app keeps checked names and sorts
/// by name on a press of its title; a plain table beside it with row 0
/// selected and the app's cell padding; the same in a scope forced dark
/// with another selected fill.
#[component]
fn Payments() -> impl IntoElement {
    let order = signal(vec![0usize, 1, 2, 3]);
    let checked = signal(Vec::<usize>::new());
    let sort = signal(None::<DataTableSort>);
    let mut selected = DataTableSelection::default();
    selected.row = Some(0);
    let mut padded = DataTableClasses::default();
    padded.cell = Some("px-4".into());
    let plain = move |label: &'static str| {
        data_table()
            .app_class(Some("h-[200px]".into()))
            .accessibility_label(label)
            .columns(vec![column("name", "Name"), column("amount", "Amount")])
            .data(rows(&[0, 1, 2, 3]))
            .selection(Some(selected))
            .classes(padded.clone())
    };
    view()
        .w(px(600.0))
        .child(
            data_table()
                .app_class(Some("h-[200px]".into()))
                .accessibility_label("Payments")
                .checkbox_column(true)
                .columns(vec![column("name", "Name"), column("amount", "Amount")])
                .data(move || rows(&order.get()))
                .checked_rows(move || {
                    let checked = checked.get();
                    order
                        .get()
                        .iter()
                        .map(|i| checked.contains(i))
                        .collect::<Vec<_>>()
                })
                .sort(sort)
                .on_checked_change(move |e: &DataTableEvent| {
                    let DataTableEvent::CheckedChange(row, on) = e else {
                        return;
                    };
                    note(format!("checked:{row}:{on}"));
                    let name = order.with(|o| o[*row as usize]);
                    checked.update(|c| {
                        c.retain(|&i| i != name);
                        if *on {
                            c.push(name);
                        }
                    });
                })
                .on_checked_all_change(move |on: &bool| {
                    note(format!("all:{on}"));
                    checked.set(if *on { order.get() } else { Vec::new() });
                })
                .on_row_press(move |e: &DataTablePress| {
                    note(format!("row:{}:{:?}", e.row, e.column));
                })
                .on_sort_change(move |next: &Option<DataTableSort>| {
                    let mut next = next.clone();
                    if let Some(s) = next.as_mut() {
                        s.direction = DataTableSortDirection::Descending;
                    }
                    let mut o = vec![0usize, 1, 2, 3];
                    if next.is_some() {
                        o.sort_by(|a, b| NAMES[*b].cmp(NAMES[*a]));
                    }
                    order.set(o);
                    sort.set(next);
                }),
        )
        .child(plain("Plain"))
        .child(
            theme_scope()
                .appearance(ThemeAppearance::Dark)
                .tokens(ScopeTokens::new().set("table-row-selected", "#1e3a8a"))
                .child(plain("Scoped")),
        )
}

/// The cell of `grid` showing `text`.
fn row_of(_app: &Headless, grid: &str, text: &str) -> String {
    format!("role:grid[{grid}] >> role:cell[{text}]")
}

#[test]
fn rows_take_the_sizes_height() {
    let desktop = start::<Payments>(true);
    let cell = bounds(&desktop, &row_of(&desktop, "Plain", "Ben"));
    let above = bounds(&desktop, &row_of(&desktop, "Plain", "Ada"));
    assert_eq!(cell.origin.y.0 - above.origin.y.0, 32.0);
    let touch = start::<Payments>(false);
    let cell = bounds(&touch, &row_of(&touch, "Plain", "Ben"));
    let above = bounds(&touch, &row_of(&touch, "Plain", "Ada"));
    assert_eq!(cell.origin.y.0 - above.origin.y.0, 40.0);
}

/// The view `selector` is in, `levels` up.
fn ancestor(app: &Headless, selector: &str, levels: usize) -> NodeId {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let mut id = screen.id(selector).unwrap();
    for _ in 0..levels {
        id = nodes.iter().find(|n| n.id == id).unwrap().parent;
    }
    id
}

/// The first fill from `selector` up.
fn fill_up(app: &Headless, selector: &str) -> Option<u32> {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let mut id = screen.id(selector).unwrap();
    loop {
        let style = screen.view_style(&format!("view:{id}")).unwrap();
        if let Some(f) = style.and_then(|s| s.background_color) {
            return Some(f);
        }
        id = nodes.iter().find(|n| n.id == id)?.parent;
    }
}

/// ★ NSH gaps 1: the selected row's fill comes from the tokens, a scope's
/// and its forced appearance included; the app's `classes.cell` wins over
/// the library's padding.
#[test]
fn a_scope_reaches_the_selected_row_and_the_apps_classes_win() {
    let app = start::<Payments>(true);
    assert_eq!(
        fill_up(&app, &row_of(&app, "Plain", "Ada")),
        light(TABLE_ROW_SELECTED)
    );
    assert_eq!(
        fill_up(&app, &row_of(&app, "Scoped", "Ada")),
        common::css("#1e3a8a")
    );
    assert_eq!(fill_up(&app, &row_of(&app, "Plain", "Ben")), None);
    // `px-4`: 16 from the cell's start.
    let text = bounds(&app, "role:grid[Plain] >> role:cell[Ben] >> text:Ben");
    let cell = bounds(&app, &row_of(&app, "Plain", "Ben"));
    assert_eq!(text.origin.x.0 - cell.origin.x.0, 16.0);
    // The library's: `table-cell-padding-x`, 8.
    let text = bounds(&app, "role:grid[Payments] >> role:cell[Ben] >> text:Ben");
    let cell = bounds(&app, &row_of(&app, "Payments", "Ben"));
    assert_eq!(text.origin.x.0 - cell.origin.x.0, 8.0);
}

/// ★ NSH gaps 3: the resize band under the pointer lights its line.
#[test]
fn the_resize_line_lights_under_the_pointer() {
    let mut app = start::<Payments>(true);
    let line = "role:grid[Plain] >> id:resize:name";
    assert_eq!(fill(&app, line), None);
    let band = format!("view:{}", ancestor(&app, line, 1));
    app.hover(&band).unwrap();
    assert_eq!(fill(&app, line), light(DATA_TABLE_RESIZE_HANDLE_HOVER));
}

fn checked(app: &Headless, name: &str) -> Option<Checked> {
    app.screen()
        .accessibility(Some(&format!(
            "role:grid[Payments] >> role:checkbox[{name}]"
        )))
        .unwrap()
        .unwrap()
        .checked
}

/// ★ NSH gaps 6: a box's press reports the data row; the boxes stay on the
/// app's rows through a sort; the title's box checks every row; row
/// presses count the columns as the app does.
#[test]
fn the_checkbox_column_follows_the_apps_rows() {
    forget();
    let mut app = start::<Payments>(true);
    app.press("role:grid[Payments] >> role:checkbox[Select row 2]")
        .unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(seen(), ["checked:1:true"]);
    assert_eq!(checked(&app, "Select row 2"), Some(Checked::True));
    assert_eq!(checked(&app, "Select all"), Some(Checked::Mixed));
    // Ben's row is lit.
    assert_eq!(
        fill_up(&app, &row_of(&app, "Payments", "Ben")),
        light(TABLE_ROW_SELECTED)
    );
    // Sorted by name descending: Dee, Cy, Ben, Ada; Ben is row 3.
    // The title's sort button.
    app.press("role:grid[Payments] >> role:columnheader[Name] >> role:button")
        .unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(checked(&app, "Select row 3"), Some(Checked::True));
    assert_eq!(checked(&app, "Select row 2"), Some(Checked::False));
    // The title's box.
    app.press("role:grid[Payments] >> role:checkbox[Select all]")
        .unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(checked(&app, "Select all"), Some(Checked::True));
    for row in 1..=4 {
        assert_eq!(
            checked(&app, &format!("Select row {row}")),
            Some(Checked::True)
        );
    }
    // A press on Ada's amount: column 1, as the app counts.
    forget();
    app.press("role:grid[Payments] >> text:250").unwrap();
    assert!(
        seen().iter().any(|s| s == "row:3:Some(1)"),
        "the row press counts the app's columns: {:?}",
        seen()
    );
}

/// A table with no rows, taller than the empty part's minimum.
#[component]
fn NoRows() -> impl IntoElement {
    view().w(px(600.0)).child(
        data_table()
            .app_class(Some("h-[300px]".into()))
            .accessibility_label("None")
            .columns(vec![column("name", "Name"), column("amount", "Amount")])
            .data(rows(&[]))
            .empty(text("No results.")),
    )
}

/// The empty slot is centered in the room under the titles, as a
/// `loadingView` is, not pinned under them at its minimum height.
#[test]
fn the_empty_state_is_centered_under_the_titles() {
    let app = start::<NoRows>(true);
    let table = bounds(&app, "role:grid[None]");
    let title = bounds(&app, "role:grid[None] >> role:columnheader[Name]");
    let empty = bounds(&app, "text:No results.");
    let below = title.origin.y.0 + title.size.height.0;
    let bottom = table.origin.y.0 + table.size.height.0;
    let center = empty.origin.y.0 + empty.size.height.0 / 2.0;
    assert!(
        (center - (below + bottom) / 2.0).abs() <= 1.0,
        "the empty text's center {center} is not between {below} and {bottom}"
    );
}

/// Numbers line up in their column: every cell's figures are one width
/// (tabular), set once on the table and inherited.
#[test]
fn numbers_take_tabular_figures() {
    let app = start::<Payments>(true);
    for cell in [
        "role:grid[Payments] >> text:250",
        "role:grid[Plain] >> text:Ben",
    ] {
        let style = app.screen().span_style(cell).unwrap();
        assert_ne!(
            style.font_variant.0 & FontVariant::TABULAR_NUMS,
            0,
            "{cell}: {style:?}"
        );
    }
}

/// One table, the only stop of Tab.
#[component]
fn Lone() -> impl IntoElement {
    view().w(px(600.0)).child(
        data_table()
            .app_class(Some("h-[200px]".into()))
            .accessibility_label("Lone")
            .columns(vec![column("name", "Name"), column("amount", "Amount")])
            .data(rows(&[0, 1, 2, 3])),
    )
}

/// The ring drawn outside a view (a box shadow that spreads), if any.
fn ring(app: &Headless, styles: &Styles, selector: &str) -> Option<u32> {
    let style = common::style(app, styles, selector);
    style
        .effects
        .as_ref()
        .and_then(|e| {
            e.box_shadows
                .iter()
                .find(|b| !b.inset && b.spread > px(0.0))
        })
        .map(|b| b.color.0)
        .filter(|c| c & 0xff != 0)
}

/// The edge color of a view.
fn edge(app: &Headless, styles: &Styles, selector: &str) -> u32 {
    common::style(app, styles, selector).borders.colors[0].0
}

/// Tab into a table with nothing selected shows the focus on its box;
/// Escape, which clears a selection and keeps the keyboard, keeps it; a
/// press, which focuses the table with the pointer, shows none.
#[test]
fn the_keyboards_focus_shows_on_the_table_with_nothing_selected() {
    let (mut app, styles) = start_styled::<Lone>(true);
    let grid = "role:grid[Lone]";
    assert_eq!(ring(&app, &styles, grid), None);
    app.press_key("Tab").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(
        ring(&app, &styles, grid).is_some(),
        "a ring with the keyboard's focus"
    );
    assert_eq!(Some(edge(&app, &styles, grid)), light(RING));
    // The arrows select the first row; Escape clears it.
    app.press_key("ArrowDown").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(fill_up(&app, &row_of(&app, "Lone", "Ada")), None);
    assert!(
        ring(&app, &styles, grid).is_some(),
        "the ring stays after Escape"
    );
    // A press: the pointer is the input, the selection shows the place.
    app.press("role:grid[Lone] >> text:Ben").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(ring(&app, &styles, grid), None);
    assert_ne!(Some(edge(&app, &styles, grid)), light(RING));
    assert_eq!(
        fill_up(&app, &row_of(&app, "Lone", "Ben")),
        light(TABLE_ROW_SELECTED)
    );
}

/// Escape with nothing selected gives the keyboard and the platform's
/// focus up, so the ring drawn from `focus-within:` goes out with it (NSH
/// gaps 10).
#[test]
fn the_second_escape_takes_the_focus_ring_away() {
    let (mut app, styles) = start_styled::<Lone>(true);
    let grid = "role:grid[Lone]";
    app.press_key("Tab").unwrap();
    app.press_key("ArrowDown").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(ring(&app, &styles, grid).is_some(), "the first keeps it");
    app.press_key("Escape").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(ring(&app, &styles, grid), None, "the second takes it");
    assert_ne!(Some(edge(&app, &styles, grid)), light(RING));
}

/// A checkbox column with Ada's row checked; a table whose columns select.
#[component]
fn Cursor() -> impl IntoElement {
    view()
        .w(px(600.0))
        .child(
            data_table()
                .app_class(Some("h-[200px]".into()))
                .accessibility_label("Checked")
                .checkbox_column(true)
                .checked_rows(vec![true])
                .columns(vec![column("name", "Name"), column("amount", "Amount")])
                .data(rows(&[0, 1, 2, 3])),
        )
        .child(
            data_table()
                .app_class(Some("h-[200px]".into()))
                .accessibility_label("Columns")
                .columns(vec![column("name", "Name"), column("amount", "Amount")])
                .data(rows(&[0, 1, 2, 3])),
        )
}

/// The inset edge from `selector` up to the table, if any.
fn inset_edge_up(app: &Headless, styles: &Styles, selector: &str) -> Option<u32> {
    let screen = app.screen();
    let nodes = screen.layout_nodes();
    let mut id = screen.id(selector).unwrap();
    for _ in 0..6 {
        let style = styles.lock().unwrap().get(&id).cloned();
        let inset = style.and_then(|s| {
            s.effects
                .as_ref()
                .and_then(|e| e.box_shadows.iter().find(|b| b.inset).map(|b| b.color.0))
        });
        if inset.is_some() {
            return inset;
        }
        id = nodes.iter().find(|n| n.id == id)?.parent;
    }
    None
}

/// With the checkbox column the table's selection (the keyboard's cursor)
/// is an inset edge, not the checked rows' fill: a selected row is not
/// taken for a checked one, and a checked row selected keeps its fill.
#[test]
fn the_selected_row_is_told_from_the_checked_ones() {
    let (mut app, styles) = start_styled::<Cursor>(true);
    let ada = row_of(&app, "Checked", "Ada");
    let ben = row_of(&app, "Checked", "Ben");
    assert_eq!(fill_up(&app, &ada), light(TABLE_ROW_SELECTED));
    assert_eq!(inset_edge_up(&app, &styles, &ada), None);
    app.press("role:grid[Checked] >> text:Ben").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_ne!(fill_up(&app, &ben), light(TABLE_ROW_SELECTED));
    assert_eq!(
        inset_edge_up(&app, &styles, &ben),
        light(DATA_TABLE_SELECTION_OUTLINE)
    );
    // The arrow moves the cursor up to the checked row: both looks.
    app.press_key("ArrowUp").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(inset_edge_up(&app, &styles, &ben), None);
    assert_eq!(fill_up(&app, &ada), light(TABLE_ROW_SELECTED));
    assert_eq!(
        inset_edge_up(&app, &styles, &ada),
        light(DATA_TABLE_SELECTION_OUTLINE)
    );
}

/// A selected column's cells take its title's fill, not a hovered row's.
#[test]
fn a_selected_columns_cells_take_the_selected_fill() {
    let mut app = start::<Cursor>(true);
    app.press("role:grid[Columns] >> role:columnheader[Amount] >> text:Amount")
        .unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    let cell = "role:grid[Columns] >> role:cell[150]";
    assert_eq!(fill_up(&app, cell), light(TABLE_ROW_SELECTED));
    assert_ne!(light(TABLE_ROW_SELECTED), light(TABLE_ROW_HOVER));
    // The other column's cells are not lit.
    assert_eq!(fill_up(&app, &row_of(&app, "Columns", "Ben")), None);
}

/// The range of cells the app selected: the two cells of Ada's and Ben's
/// rows, past the checkbox column.
#[component]
fn Ranged() -> impl IntoElement {
    let mut range = DataTableSelection::default();
    range.row = Some(0);
    range.column = Some(0);
    range.range = Some(DataTableCellRange::new(
        DataTableCellPosition::new(0, 0),
        DataTableCellPosition::new(1, 1),
    ));
    view().w(px(600.0)).child(
        data_table()
            .app_class(Some("h-[200px]".into()))
            .accessibility_label("Ranged")
            .checkbox_column(true)
            .cell_selectable(true)
            .cell_range_selectable(true)
            .row_header(Some(true))
            .columns(vec![column("name", "Name"), column("amount", "Amount")])
            .data(rows(&[0, 1, 2, 3]))
            .selection(Some(range)),
    )
}

/// A range of cells shows: an edge around the app's columns (not the
/// checkbox column), a fill, and its rows' numbers lit.
#[test]
fn a_range_of_cells_shows_in_the_apps_columns() {
    let (app, styles) = start_styled::<Ranged>(true);
    let outline = light(DATA_TABLE_SELECTION_OUTLINE);
    let all = styles.lock().unwrap().clone();
    let screen = app.screen();
    let shown = |id: &NodeId| screen.layout(&format!("view:{id}")).unwrap().is_some();
    let edged = all
        .iter()
        .filter(|(id, s)| {
            shown(id) && Some(s.borders.colors[0].0) == outline && s.borders.widths.top > px(0.0)
        })
        .map(|(id, _)| *id)
        .collect::<Vec<_>>();
    assert_eq!(edged.len(), 1, "one outline: {edged:?}");
    let edge = bounds(&app, &format!("view:{}", edged[0]));
    let name = bounds(&app, "role:grid[Ranged] >> role:cell[Ada]");
    let amount = bounds(&app, "role:grid[Ranged] >> role:cell[150]");
    assert_eq!(edge.origin.x, name.origin.x);
    assert_eq!(edge.origin.y, name.origin.y);
    assert_eq!(
        edge.origin.x.0 + edge.size.width.0,
        amount.origin.x.0 + amount.size.width.0
    );
    assert_eq!(
        edge.origin.y.0 + edge.size.height.0,
        amount.origin.y.0 + amount.size.height.0
    );
    // The fill: some view tinted with the outline's color.
    let tinted = all.iter().any(|(id, s)| {
        shown(id)
            && outline.is_some_and(|o| {
                let c = s.background_color.0;
                c >> 8 == o >> 8 && c & 0xff > 0 && c & 0xff < 0xff
            })
    });
    assert!(tinted, "a tinted fill over the range");
    // Row numbers 1 and 2 lit, 3 not.
    assert_eq!(
        fill_up(&app, "role:grid[Ranged] >> text:1"),
        light(TABLE_ROW_SELECTED)
    );
    assert_eq!(fill_up(&app, "role:grid[Ranged] >> text:3"), None);
}

/// Six names with a checkbox column; `paged` serves the first four of ten
/// rows (`rowCount`), the rest not loaded. The app keeps the checked data
/// rows and shows them.
fn boxes_table(label: &'static str, paged: bool) -> impl IntoElement {
    let names = ["Ada", "Ben", "Cy", "Dee", "Eve", "Fay"];
    let len = if paged { 4 } else { 6 };
    let checked = signal(Vec::<u32>::new());
    let mut table = data_table()
        .app_class(Some("h-[280px]".into()))
        .accessibility_label(label)
        .checkbox_column(true)
        .columns(vec![column("name", "Name")])
        .data(DataTableRows::new(len).texts("name", names[..len].iter().copied()))
        .checked_rows(move || {
            let checked = checked.get();
            (0..len as u32)
                .map(|r| checked.contains(&r))
                .collect::<Vec<_>>()
        })
        .on_checked_change(move |e: &DataTableEvent| {
            let DataTableEvent::CheckedChange(row, on) = e else {
                return;
            };
            checked.update(|c| {
                c.retain(|r| r != row);
                if *on {
                    c.push(*row);
                }
            });
        })
        .on_checked_all_change(move |on: &bool| {
            checked.set(if *on {
                (0..len as u32).collect()
            } else {
                Vec::new()
            });
        });
    if paged {
        table = table.row_count(Some(10));
    }
    view().child(table).child(text(move || {
        let mut c = checked.get();
        c.sort();
        format!("{label}: {c:?}")
    }))
}

#[component]
fn Boxed() -> impl IntoElement {
    view()
        .w(px(600.0))
        .child(boxes_table("Loaded", false))
        .child(boxes_table("Paged", true))
}

fn box_state(app: &Headless, grid: &str, name: &str) -> Option<Checked> {
    app.screen()
        .accessibility(Some(&format!("role:grid[{grid}] >> role:checkbox[{name}]")))
        .unwrap()
        .unwrap()
        .checked
}

/// With rows outside `data` (`rowCount` past it), every loaded row checked
/// leaves the title's box indeterminate, and a press on it unchecks them.
#[test]
fn the_title_box_is_indeterminate_while_rows_are_not_loaded() {
    let mut app = start::<Boxed>(true);
    let all = "role:grid[Paged] >> role:checkbox[Select all]";
    app.press(all).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(
        app.shows("Paged: [0, 1, 2, 3]"),
        "{:?}",
        app.screen().texts()
    );
    assert_eq!(box_state(&app, "Paged", "Select all"), Some(Checked::Mixed));
    app.press(all).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(app.shows("Paged: []"), "{:?}", app.screen().texts());
    assert_eq!(box_state(&app, "Paged", "Select all"), Some(Checked::False));
    // Every row loaded: checked.
    app.press("role:grid[Loaded] >> role:checkbox[Select all]")
        .unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert_eq!(box_state(&app, "Loaded", "Select all"), Some(Checked::True));
}

/// A press on a box with Shift held gives the rows from the box pressed
/// before it to this one the value this one takes.
#[test]
fn a_shift_press_checks_the_rows_between() {
    let mut app = start::<Boxed>(true);
    let row = |n: u32| format!("role:grid[Loaded] >> role:checkbox[Select row {n}]");
    app.press(&row(2)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    app.hold_keys("shift", true).unwrap();
    app.press(&row(5)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(
        app.shows("Loaded: [1, 2, 3, 4]"),
        "{:?}",
        app.screen().texts()
    );
    // From row 5 back to row 3, unchecking: rows 3 to 5.
    app.press(&row(3)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(app.shows("Loaded: [1]"), "{:?}", app.screen().texts());
    // Without Shift, one row.
    app.hold_keys("shift", false).unwrap();
    app.press(&row(6)).unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    assert!(app.shows("Loaded: [1, 5]"), "{:?}", app.screen().texts());
}

/// Quotes with a rising and a falling change, in a set font, the same
/// table with and without the checkbox column (which draws the cells
/// through the library's renderer instead of `nsh/base`'s text).
fn quote_table(
    label: &'static str,
    boxed: bool,
    own: bool,
    api: ComponentRef<nsh_longbridge::DataTable>,
) -> impl IntoElement {
    let mut change = column("change", "Change");
    change.positive_class = Some("text-green-600".into());
    change.negative_class = Some("text-red-600".into());
    change.align = nsh_longbridge::DataTableAlign::End;
    let table = data_table()
        .component_ref(&api)
        .app_class(Some("h-[160px]".into()))
        .accessibility_label(label)
        .checkbox_column(boxed)
        .font_family(Some("Menlo".into()))
        .columns(vec![column("symbol", "Symbol"), change])
        .data(
            DataTableRows::new(2)
                .texts("symbol", ["AAPL-LONGER-NAME", "MSFT"])
                .numbers("change", [1.25, -0.5]),
        );
    if own {
        table.render_cell(|cell: &DataTableCell| {
            text(cell.text.clone()).number_of_lines(1).into_element()
        })
    } else {
        table
    }
}

#[component]
fn Quotes() -> impl IntoElement {
    let plain = component_ref::<nsh_longbridge::DataTable>();
    let boxed = component_ref::<nsh_longbridge::DataTable>();
    let fitted = signal(String::new());
    view()
        .w(px(700.0))
        .child(quote_table("Plain quotes", false, false, plain))
        .child(quote_table("Boxed quotes", true, false, boxed))
        .child(quote_table("Own quotes", true, true, component_ref()))
        .child(
            nsh_longbridge::button()
                .on_press(move |_: &nsh_longbridge::PressEvent| {
                    let fit = |r: ComponentRef<nsh_longbridge::DataTable>| {
                        r.api::<nsh_longbridge::DataTableApi>()
                            .and_then(|api| api.fit_column("symbol".into()).ok())
                            .map_or(0.0, |w| w.0)
                    };
                    fitted.set(format!("fitted {} {}", fit(plain), fit(boxed)));
                })
                .child("Fit"),
        )
        .child(text(move || fitted.get()))
}

/// ★ The cells the library draws (checkbox column on) read as
/// `nsh/base`'s: the table's font, a rise's and a fall's classes, the text
/// centered on the row and aligned in its cell; and `fitColumn` gives the
/// same width either way, the text then whole in its cell.
#[test]
fn the_librarys_cells_read_as_the_tables_own() {
    let mut app = start::<Quotes>(true);
    let both = ["Plain quotes", "Boxed quotes"];
    let cell = |grid: &str, text: &str| format!("role:grid[{grid}] >> role:cell[{text}]");
    let label = |grid: &str, text: &str| format!("{} >> text:{text}", cell(grid, text));
    for text in ["MSFT", "1.25", "-0.5"] {
        let [a, b] = both.map(|g| app.screen().span_style(&label(g, text)).unwrap());
        assert_eq!(a.font_family, b.font_family, "{text}: the table's font");
        assert_eq!(a.color, b.color, "{text}: the same color");
        // Where the text sits in its cell, across and down.
        let [pa, pb] = both.map(|g| {
            let c = bounds(&app, &cell(g, text));
            let t = bounds(&app, &label(g, text));
            let mid = |b: nsh_core::geometry::Bounds<Points>| {
                (b.origin.y.0 + b.size.height.0 / 2.0) - (c.origin.y.0 + c.size.height.0 / 2.0)
            };
            (
                mid(t),
                c.origin.x.0 + c.size.width.0 - (t.origin.x.0 + t.size.width.0),
            )
        });
        assert_eq!(pa, pb, "{text}: placed alike in its cell");
    }
    // The line's middle on the row's (the label's top and half its line
    // height): `nsh/base`'s text, the library's, and an app's `renderCell`.
    for g in ["Plain quotes", "Boxed quotes", "Own quotes"] {
        let c = bounds(&app, &cell(g, "MSFT"));
        let t = bounds(&app, &label(g, "MSFT"));
        // No line height set: the line is the text's own height.
        let line = match app
            .screen()
            .span_style(&label(g, "MSFT"))
            .unwrap()
            .line_height
            .0
        {
            0.0 => t.size.height.0,
            line => line,
        };
        let off = t.origin.y.0 + line / 2.0 - (c.origin.y.0 + c.size.height.0 / 2.0);
        assert!(
            off.abs() <= 0.5,
            "{g}: the line {off} from the row's middle ({t:?} in {c:?})"
        );
    }
    let rise = app
        .screen()
        .span_style(&label("Boxed quotes", "1.25"))
        .unwrap()
        .color;
    let fall = app
        .screen()
        .span_style(&label("Boxed quotes", "-0.5"))
        .unwrap()
        .color;
    assert_ne!(rise, fall, "a rise and a fall take their classes");
    // Fitted: the same width either way, the text's own and the cell's
    // padding, so the text is whole.
    app.press("role:button[Fit]").unwrap();
    app.run_for(std::time::Duration::from_millis(50)).unwrap();
    let widths = both.map(|g| bounds(&app, &cell(g, "AAPL-LONGER-NAME")).size.width.0);
    assert_eq!(widths[0], widths[1], "fitted alike");
    let fitted = app
        .screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("fitted"))
        .unwrap()
        .to_owned();
    assert_eq!(fitted, format!("fitted {0} {0}", widths[0]));
    // `nsh/base`'s measure of the text: the width with no padding asked.
    let text = app
        .screen()
        .span_style(&label("Plain quotes", "AAPL-LONGER-NAME"))
        .unwrap()
        .font_size
        .0
        * 0.55
        * "AAPL-LONGER-NAME".len() as f32;
    for g in both {
        let label = bounds(&app, &label(g, "AAPL-LONGER-NAME"));
        assert!(
            label.size.width.0 >= text.floor(),
            "{g}: the text ({text}) is whole in its cell's {label:?}"
        );
    }
}

/// Tables left without `stripe`, one under `table-row-stripe-visible` 1,
/// and one under it whose `stripe` says no.
#[component]
fn Striped() -> impl IntoElement {
    let table = |label: &'static str, stripe: Option<bool>| {
        data_table()
            .app_class(Some("h-[200px]".into()))
            .accessibility_label(label)
            .stripe(stripe)
            .columns(vec![column("name", "Name"), column("amount", "Amount")])
            .data(rows(&[0, 1, 2, 3]))
    };
    view().w(px(600.0)).child(table("Plain", None)).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("table-row-stripe-visible", "1")
                    .set("table-row-stripe", "#2563eb"),
            )
            .child(table("Host", None))
            .child(table("Said", Some(false))),
    )
}

#[test]
fn stripe_left_out_follows_table_row_stripe_visible() {
    let app = start::<Striped>(true);
    assert_eq!(fill_up(&app, &row_of(&app, "Plain", "Ben")), None);
    assert_eq!(fill_up(&app, &row_of(&app, "Host", "Ada")), None);
    assert_eq!(
        fill_up(&app, &row_of(&app, "Host", "Ben")),
        common::css("#2563eb")
    );
    assert_eq!(fill_up(&app, &row_of(&app, "Said", "Ben")), None);
}

/// The forms `docs/api-design.md` "Exceptions" gives for `stripe` now that it
/// is optional: a value, a closure over a `bool` handle, an optional handle.
/// A compile check; the striping is tested above.
#[allow(dead_code)]
fn stripe_takes_the_migrations_forms(on: Signal<bool>, chosen: Signal<Option<bool>>) {
    let _ = data_table().stripe(true);
    let _ = data_table().stripe(move || on.get());
    let _ = data_table().stripe(chosen);
}
