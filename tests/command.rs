//! `Command` in a headless engine: typing filters the rows (labels and
//! keywords, groups with no match gone), the keys move the highlight past
//! disabled items and Return chooses, a press chooses, Escape clears the
//! query and then cancels, the empty state's words, the shortcut at a
//! row's end and the check of a checked item, the highlight's look and a
//! scoped token reaching it, the surface on the page, the rows' heights by
//! size and on touch screens, the search bar's height, `loading` (and no
//! spinner without it), the ref's methods, `onHighlightChange`, a
//! controlled query, `searchable` and `filterable` false, the matched
//! part's emphasis, `renderItem`, the app's `empty`, `header` and
//! `footer`, and `CommandDialog`: opened by the app's button with the
//! field focused, closed by a choice and by Escape once the query is
//! empty, named for screen readers, its panel holding the command without
//! a frame of its own.

mod common;

use std::time::Duration;

use common::{bounds, fill, length, light, size, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    CommandApi, CommandEntry, CommandItem, DialogEvent, Size, button, command, command_dialog,
    components::command::COMMAND_LIST_MAX_HEIGHT,
    foundation::menu::{MENU_ITEM_FOCUS, MENU_ITEM_HEIGHT_MD, MENU_ITEM_HEIGHT_SM},
    theme::semantic::POPOVER,
    theme_scope,
};
use nsh_testing::Headless;

fn items() -> Vec<CommandItem> {
    vec![
        CommandItem::new("calendar", "Calendar").group("Suggestions"),
        CommandItem::new("emoji", "Search Emoji")
            .group("Suggestions")
            .disabled(true),
        CommandItem::new("calculator", "Calculator").group("Suggestions"),
        CommandItem::new("profile", "Profile")
            .group("Settings")
            .keywords(["account"])
            .shortcut("mod+p"),
        CommandItem::new("billing", "Billing")
            .group("Settings")
            .shortcut("mod+b"),
        CommandItem::new("dark", "Dark theme")
            .group("Settings")
            .checked(true),
    ]
}

/// A command on the page, logging its events, with its ref's answers.
#[component]
fn Page() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let palette = component_ref::<nsh_longbridge::Command>();
    let count = signal(None::<u32>);
    let highlighted = signal(None::<SharedString>);
    view()
        .p(px(20.0))
        .w(px(420.0))
        .flex_col()
        .gap(px(8.0))
        .child(
            command()
                .test_id("command")
                .component_ref(&palette)
                .items(items())
                .placeholder("Search commands")
                .auto_focus(true)
                .accessibility_label("Commands")
                .on_select(move |id: &SharedString| log.update(|l| l.push(format!("select:{id}"))))
                .on_query_change(move |q: &SharedString| {
                    log.update(|l| l.push(format!("query:{q}")))
                })
                .on_highlight_change(move |h: &Option<SharedString>| highlighted.set(h.clone()))
                .on_cancel(move || log.update(|l| l.push("cancel".into()))),
        )
        .child(button().child("Count").on_press(move |_: &_| {
            count.set(palette.api::<CommandApi>().map(|api| api.matched_count()))
        }))
        .child(button().child("Highlight billing").on_press(move |_: &_| {
            if let Some(api) = palette.api::<CommandApi>() {
                api.highlight("billing".into());
            }
        }))
        .child(text(move || format!("log:{}", log.get().join(","))))
        .child(text(move || format!("count:{:?}", count.get())))
        .child(text(move || {
            format!(
                "highlight:{}",
                highlighted.get().unwrap_or_else(|| "none".into())
            )
        }))
}

const FIELD: &str = "label:Search commands";

fn settle(app: &mut Headless) {
    app.run_for(Duration::from_millis(300)).unwrap();
}

#[test]
fn typing_filters_labels_and_keywords_and_drops_empty_groups() {
    let mut app = start::<Page>(true);
    assert_eq!(app.screen().count("role:option").unwrap(), 6);
    assert!(app.screen().matches("role:header[Suggestions]").unwrap());
    app.type_text(FIELD, "cal").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 2);
    assert!(!app.screen().matches("role:header[Settings]").unwrap());
    app.wait_for("text:log:query:c,query:ca,query:cal").unwrap();
    // A keyword finds its item.
    let mut app = start::<Page>(true);
    app.type_text(FIELD, "account").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    assert!(app.screen().matches("role:option[Profile]").unwrap());
}

#[test]
fn a_query_with_no_match_shows_the_empty_words() {
    let mut app = start::<Page>(true);
    app.type_text(FIELD, "zzz").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 0);
    assert!(app.shows("No items found."));
}

#[test]
fn the_keys_move_past_disabled_items_and_return_chooses() {
    let mut app = start::<Page>(true);
    settle(&mut app);
    // The first item is highlighted; Down passes over "Search Emoji".
    app.press_key("ArrowDown").unwrap();
    app.press_key("Enter").unwrap();
    app.wait_for("text:log:select:calculator").unwrap();
}

#[test]
fn a_press_chooses_and_a_disabled_item_does_nothing() {
    let mut app = start::<Page>(true);
    assert!(app.press("role:option[Search Emoji]").is_err(), "disabled");
    app.press("role:option[Billing]").unwrap();
    app.wait_for("text:log:select:billing").unwrap();
}

#[test]
fn escape_clears_the_query_then_cancels() {
    let mut app = start::<Page>(true);
    app.type_text(FIELD, "bil").unwrap();
    settle(&mut app);
    app.press_key("Escape").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 6, "cleared");
    app.press_key("Escape").unwrap();
    app.wait_for("text:log:query:b,query:bi,query:bil,query:,cancel")
        .unwrap();
}

#[test]
fn rows_show_their_shortcut_and_a_checked_items_check() {
    let app = start::<Page>(true);
    // `mod` is Command on a Mac.
    assert!(app.shows("⌘P"));
    assert!(app.shows("⌘B"));
    let state = app
        .screen()
        .accessibility_state("role:option[Dark theme]")
        .unwrap();
    assert!(state.checked.is_some(), "screen readers hear it checked");
}

#[test]
fn the_highlighted_row_takes_the_menus_highlight() {
    let mut app = start::<Page>(true);
    settle(&mut app);
    assert_eq!(fill(&app, "role:option[Calendar]"), light(MENU_ITEM_FOCUS));
    assert_eq!(fill(&app, "role:option[Calculator]"), None);
    app.press_key("ArrowDown").unwrap();
    settle(&mut app);
    assert_eq!(
        fill(&app, "role:option[Calculator]"),
        light(MENU_ITEM_FOCUS)
    );
    assert_eq!(fill(&app, "role:option[Calendar]"), None);
}

#[test]
fn the_ref_counts_matches_and_highlights() {
    let mut app = start::<Page>(true);
    app.press("role:button[Count]").unwrap();
    app.wait_for("text:count:Some(6)").unwrap();
    app.press("role:button[Highlight billing]").unwrap();
    settle(&mut app);
    assert_eq!(fill(&app, "role:option[Billing]"), light(MENU_ITEM_FOCUS));
}

#[test]
fn on_the_page_it_draws_its_own_surface_and_menu_rows() {
    let app = start::<Page>(true);
    assert_eq!(fill(&app, "id:command"), light(POPOVER));
    let (_, h) = size(&app, "role:option[Billing]");
    assert_eq!(h, length(MENU_ITEM_HEIGHT_MD));
    let (_, list) = size(&app, "role:listbox[Commands]");
    assert!(list <= length(COMMAND_LIST_MAX_HEIGHT));
}

/// Rows of every size, a loading search, and a scoped highlight.
#[component]
fn Variants() -> impl IntoElement {
    view()
        .p(px(20.0))
        .w(px(420.0))
        .flex_col()
        .gap(px(8.0))
        .child(
            command()
                .items(vec![CommandItem::new("a", "Small row")])
                .size(Size::Sm)
                .accessibility_label("Small"),
        )
        .child(
            command()
                .items(Vec::new())
                .loading(true)
                .placeholder("Searching")
                .accessibility_label("Loading"),
        )
        .child(
            theme_scope()
                .tokens(nsh_longbridge::ScopeTokens::new().set("menu-item-focus", "#ff0000"))
                .child(
                    command()
                        .items(vec![CommandItem::new("b", "Scoped row")])
                        .auto_focus(true)
                        .accessibility_label("Scoped"),
                ),
        )
        .child(
            command()
                .test_id("flat")
                .app_class(Some("border-0 shadow-none bg-transparent".into()))
                .items(vec![CommandItem::new("c", "Flat row")])
                .accessibility_label("Flat"),
        )
}

#[test]
fn size_and_touch_screens_set_the_rows_height() {
    let app = start::<Variants>(true);
    assert_eq!(
        size(&app, "role:option[Small row]").1,
        length(MENU_ITEM_HEIGHT_SM)
    );
    let app = start::<Variants>(false);
    assert_eq!(size(&app, "role:option[Small row]").1, 44.0);
}

#[test]
fn loading_shows_a_spinner_and_no_empty_words() {
    let app = start::<Variants>(true);
    assert!(app.screen().matches("role:progressbar[Loading]").unwrap());
    assert_eq!(app.screen().count("text:No items found.").unwrap(), 0);
    let busy = app
        .screen()
        .accessibility_state("role:listbox[Loading]")
        .unwrap();
    assert!(busy.busy);
}

#[test]
fn without_loading_there_is_no_spinner() {
    let app = start::<Page>(true);
    assert_eq!(app.screen().count("role:progressbar").unwrap(), 0);
}

/// The search bar's height: a row's and twice its padding.
fn bar_height(app: &Headless) -> f32 {
    let field = app.screen().id(FIELD).unwrap();
    let nodes = app.screen().layout_nodes();
    let bar = nodes.iter().find(|n| n.id == field).unwrap().parent;
    size(app, &format!("view:{bar}")).1
}

#[test]
fn the_search_bar_is_a_row_and_its_padding() {
    // A pointer: a row of 32 and 4 above and below.
    let app = start::<Page>(true);
    assert_eq!(bar_height(&app), length(MENU_ITEM_HEIGHT_MD) + 8.0);
    // A touch screen: a row of 44 and the same padding.
    let app = start::<Page>(false);
    assert_eq!(bar_height(&app), 52.0);
}

#[test]
fn the_highlight_is_reported() {
    let mut app = start::<Page>(true);
    settle(&mut app);
    app.press_key("ArrowDown").unwrap();
    app.wait_for("text:highlight:calculator").unwrap();
    app.press("role:button[Highlight billing]").unwrap();
    app.wait_for("text:highlight:billing").unwrap();
}

/// The weight of the text `part` in the row `option` names.
fn weight(app: &Headless, option: &str, part: &str) -> u16 {
    app.screen()
        .span_style(&format!("role:option[{option}] >> text:{part}"))
        .unwrap()
        .font_weight
}

#[test]
fn the_matched_part_of_each_label_is_emphasized_trimmed() {
    let mut app = start::<Page>(true);
    // A space after the words still filters and emphasizes by them, as
    // `nsh/base` trims the query it filters by.
    app.type_text(FIELD, "cal ").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 2);
    assert_eq!(weight(&app, "Calendar", "Cal"), 600);
    assert_eq!(weight(&app, "Calendar", "endar"), 400);
    // The row is read as its label.
    assert!(app.screen().matches("role:option[Calculator]").unwrap());
}

/// A command whose query the app holds, set by a button.
#[component]
fn Controlled() -> impl IntoElement {
    let query = signal(SharedString::default());
    let heard = signal(Vec::<String>::new());
    view()
        .p(px(20.0))
        .w(px(420.0))
        .child(
            command()
                .items(items())
                .query(move || Some(query.get()))
                .placeholder("Search commands")
                .on_query_change(move |q: &SharedString| heard.update(|h| h.push(q.to_string())))
                .accessibility_label("Commands"),
        )
        .child(
            button()
                .child("Set billing")
                .on_press(move |_: &_| query.set("bil".into())),
        )
        .child(text(move || format!("heard:{}", heard.get().join(","))))
}

#[test]
fn a_controlled_query_is_the_apps() {
    let mut app = start::<Controlled>(true);
    // Typing is reported; the app did not take it, so nothing filters.
    app.type_text(FIELD, "z").unwrap();
    settle(&mut app);
    app.wait_for("text:heard:z").unwrap();
    assert_eq!(app.screen().count("role:option").unwrap(), 6);
    // The app's query filters and emphasizes.
    app.press("role:button[Set billing]").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
    assert_eq!(weight(&app, "Billing", "Bil"), 600);
}

/// No search field; the app's search (no filtering); the app's row
/// content, empty words, header and footer.
#[component]
fn Shapes() -> impl IntoElement {
    view()
        .p(px(20.0))
        .w(px(420.0))
        .flex_col()
        .gap(px(8.0))
        .child(
            command()
                .items(items())
                .searchable(false)
                .default_query("ca")
                .accessibility_label("Unsearched"),
        )
        .child(
            command()
                .items(vec![
                    CommandItem::new("one", "Server one"),
                    CommandItem::new("two", "Server two"),
                ])
                .filterable(false)
                .placeholder("Search servers")
                .render_item(|entry: &CommandEntry| text(format!("★ {}", entry.label)))
                .accessibility_label("Servers"),
        )
        .child(
            command()
                .items(Vec::new())
                .placeholder("Search files")
                .empty(text("No recent files."))
                .header(text("Recent"))
                .footer(text("Open a folder"))
                .accessibility_label("Files"),
        )
}

#[test]
fn without_its_field_it_neither_filters_nor_emphasizes() {
    let app = start::<Shapes>(true);
    assert_eq!(app.screen().count("label:Search").unwrap(), 0);
    let list = "role:listbox[Unsearched]";
    assert_eq!(
        app.screen()
            .count(&format!("{list} >> role:option"))
            .unwrap(),
        6,
        "the query does not filter"
    );
    assert_eq!(weight(&app, "Calendar", "Calendar"), 400);
}

#[test]
fn filterable_false_leaves_the_items_to_the_app() {
    let mut app = start::<Shapes>(true);
    app.type_text("label:Search servers", "zzz").unwrap();
    settle(&mut app);
    assert_eq!(
        app.screen()
            .count("role:listbox[Servers] >> role:option")
            .unwrap(),
        2
    );
}

#[test]
fn render_item_draws_a_rows_content() {
    let mut app = start::<Shapes>(true);
    assert!(app.shows("★ Server one"));
    // The row is still the library's: an option a press chooses.
    app.press("role:option[Server two]").unwrap();
}

#[test]
fn the_apps_empty_header_and_footer_show() {
    let app = start::<Shapes>(true);
    assert!(app.shows("No recent files."));
    assert!(app.shows("Recent"));
    assert!(app.shows("Open a folder"));
}

#[test]
fn the_apps_class_can_take_the_surface_away() {
    let app = start::<Variants>(true);
    assert_eq!(fill(&app, "id:flat"), None);
}

#[test]
fn a_scoped_token_reaches_the_highlight() {
    let mut app = start::<Variants>(true);
    settle(&mut app);
    assert_eq!(fill(&app, "role:option[Scoped row]"), Some(0xff0000ff));
}

/// A palette the app's button opens, logging its events and the
/// command's.
#[component]
fn Palette() -> impl IntoElement {
    palette_of(true)
}

/// [`Palette`] with `closeOnSelect` and `closeOnEscape` false.
#[component]
fn KeptPalette() -> impl IntoElement {
    palette_of(false)
}

fn palette_of(closes: bool) -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let open = signal(false);
    view()
        .p(px(20.0))
        .child(
            button()
                .child("Open palette")
                .on_press(move |_: &_| open.set(true)),
        )
        .child(
            command_dialog()
                .open(move || Some(open.get()))
                .close_on_select(closes)
                .close_on_escape(closes)
                .on_cancel(move || log.update(|l| l.push("dialog-cancel".into())))
                .on_open_change(move |e: &DialogEvent| {
                    if let DialogEvent::OpenChange(next, reason) = e {
                        let entry = format!("open:{next}:{reason:?}");
                        log.update(|l| l.push(entry));
                        open.set(*next);
                    }
                })
                .child(
                    command()
                        .test_id("palette")
                        .items(items())
                        .placeholder("Search commands")
                        .on_select(move |id: &SharedString| {
                            log.update(|l| l.push(format!("select:{id}")))
                        })
                        .on_cancel(move || log.update(|l| l.push("cancel".into()))),
                ),
        )
        .child(text(move || format!("log:{}", log.get().join(","))))
}

fn open(app: &mut Headless) {
    app.press("role:button[Open palette]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
}

#[test]
fn the_dialog_opens_named_with_the_field_focused_and_no_frame_of_its_own() {
    let mut app = start::<Palette>(true);
    open(&mut app);
    assert!(
        app.screen()
            .matches("role:dialog[Command palette]")
            .unwrap()
    );
    // Typing goes to the field at once.
    app.press_key("b").unwrap();
    settle(&mut app);
    assert_eq!(app.screen().count("role:option").unwrap(), 1);
}

#[test]
fn a_choice_closes_the_dialog() {
    let mut app = start::<Palette>(true);
    open(&mut app);
    app.press("role:option[Billing]").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("text:log:select:billing,open:false:Select")
        .unwrap();
    assert!(!app.screen().matches("role:dialog").unwrap());
}

#[test]
fn escape_clears_the_query_then_closes_the_dialog() {
    let mut app = start::<Palette>(true);
    open(&mut app);
    app.type_text(FIELD, "bil").unwrap();
    settle(&mut app);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    assert!(app.screen().matches("role:dialog").unwrap(), "still open");
    assert_eq!(app.screen().count("role:option").unwrap(), 6);
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("text:log:cancel,dialog-cancel,open:false:Cancel")
        .unwrap();
    assert!(!app.screen().matches("role:dialog").unwrap());
}

#[test]
fn a_kept_dialog_stays_open_on_a_choice_and_on_escape() {
    let mut app = start::<KeptPalette>(true);
    open(&mut app);
    app.press("role:option[Billing]").unwrap();
    app.press_key("Escape").unwrap();
    app.run_for(Duration::from_millis(500)).unwrap();
    app.wait_for("text:log:select:billing,cancel,dialog-cancel")
        .unwrap();
    assert!(app.screen().matches("role:dialog").unwrap(), "still open");
}

/// A command in a library `Popover`, open.
#[component]
fn InPopover() -> impl IntoElement {
    view().pt(px(40.0)).pl(px(40.0)).items_start().child(
        nsh_longbridge::popover()
            .default_open(true)
            .trigger(button().child("Find"))
            .child(command().test_id("popped").items(items())),
    )
}

/// In an open `Popover` the popup is its surface: no fill, edge or corners
/// of its own, though `nsh/base` places the popup's content under its own
/// popup rather than where it was made.
#[test]
fn in_a_popover_the_command_has_no_surface_of_its_own() {
    let mut app = start::<InPopover>(true);
    app.run_for(Duration::from_millis(300)).unwrap();
    assert!(app.shows("Billing"));
    assert_eq!(fill(&app, "id:popped"), None);
}

#[test]
fn in_the_dialog_the_command_has_no_surface_of_its_own() {
    let mut app = start::<Palette>(true);
    open(&mut app);
    assert_eq!(fill(&app, "id:palette"), None);
    // Its bar is the panel's head: a row and twice the dialog's padding.
    assert_eq!(bar_height(&app), length(MENU_ITEM_HEIGHT_MD) + 20.0);
    // The panel has no padding: the command reaches its edges.
    let inside = bounds(&app, "id:palette");
    let palette = app.screen().id("id:palette").unwrap();
    let nodes = app.screen().layout_nodes();
    let parent = nodes.iter().find(|n| n.id == palette).unwrap().parent;
    let panel = bounds(&app, &format!("view:{parent}"));
    assert!(
        (inside.origin.x - panel.origin.x).0 <= 1.0,
        "{panel:?} {inside:?}"
    );
    assert!(
        (inside.origin.y - panel.origin.y).0 <= 1.0,
        "{panel:?} {inside:?}"
    );
}

/// From TSX the `Command` is made a commit after the dialog: the field
/// still takes the focus as it opens, so typing goes to it at once, and
/// the dialog is named.
#[test]
fn from_tsx_the_dialog_opens_with_the_field_focused() {
    let mut app = common::start_tsx("tests/tsx/command_dialog.tsx", true);
    for _ in 0..2 {
        open(&mut app);
        assert!(
            app.screen()
                .matches("role:dialog[Command palette]")
                .unwrap()
        );
        app.press_key("b").unwrap();
        settle(&mut app);
        assert_eq!(app.screen().count("role:option").unwrap(), 1);
        // Escape clears the query, then closes it.
        app.press_keys(&["Escape", "Escape"]).unwrap();
        app.run_for(Duration::from_millis(500)).unwrap();
        assert!(!app.screen().matches("role:dialog").unwrap());
    }
}

/// A command in a scope that turns the group separators off
/// (`menu-group-separator-visible: 0`) while `off` holds.
#[component]
fn Ungrouped() -> impl IntoElement {
    let off = signal(true);
    view()
        .p(px(20.0))
        .w(px(420.0))
        .flex_col()
        .gap(px(8.0))
        .child(
            theme_scope()
                .tokens(move || {
                    let flag = if off.get() { "0" } else { "1" };
                    nsh_longbridge::ScopeTokens::new().set("menu-group-separator-visible", flag)
                })
                .child(command().items(items()).accessibility_label("Commands")),
        )
        .child(
            button()
                .child("Toggle")
                .on_press(move |_: &_| off.update(|o| *o = !*o)),
        )
}

/// With `menu-group-separator-visible` 0 the line between groups takes no room:
/// the next group's heading follows the last row; set back to 1, the line
/// and its space come back.
#[test]
fn the_group_separator_follows_menu_group_separator() {
    let mut app = start::<Ungrouped>(true);
    settle(&mut app);
    let space = |app: &Headless| {
        let row = bounds(app, "role:option[Calculator]");
        let heading = bounds(app, "role:header[Settings]");
        (heading.origin.y - (row.origin.y + row.size.height)).0
    };
    assert_eq!(space(&app), 0.0, "no line, no space");
    app.press("text:Toggle").unwrap();
    settle(&mut app);
    assert_eq!(space(&app), 9.0, "the line and `menu-padding` around it");
}

/// A command in a scope with `menu-shortcut-visible: 0`.
#[component]
fn NoShortcuts() -> impl IntoElement {
    view().p(px(20.0)).w(px(420.0)).child(
        theme_scope()
            .tokens(nsh_longbridge::ScopeTokens::new().set("menu-shortcut-visible", "0"))
            .child(command().items(items()).accessibility_label("Commands")),
    )
}

/// `menu-shortcut-visible` 0 shows no command's shortcut; the rows stay.
#[test]
fn shortcuts_follow_menu_shortcut() {
    let app = start::<NoShortcuts>(true);
    assert!(app.screen().matches("role:option[Profile]").unwrap());
    assert!(!app.shows("⌘P"));
    assert!(!app.shows("⌘B"));
}

/// A command in a scope putting checks at the start.
#[component]
fn ChecksFirst() -> impl IntoElement {
    view().p(px(20.0)).w(px(420.0)).child(
        theme_scope()
            .tokens(nsh_longbridge::ScopeTokens::new().set("menu-item-check-side", 1))
            .child(command().items(items()).accessibility_label("Commands")),
    )
}

/// `menu-item-check-side` 1: with a checked item in the list, every row
/// keeps the check's room before its label, so the labels line up.
#[test]
fn check_side_1_lines_up_the_labels_of_checked_and_other_rows() {
    let app = start::<ChecksFirst>(true);
    let checked = bounds(&app, "role:option[Dark theme] >> text:Dark theme");
    let other = bounds(&app, "role:option[Billing] >> text:Billing");
    assert_eq!(checked.origin.x, other.origin.x, "{checked:?} {other:?}");
}

/// A command under `tokens`.
fn rows_under(tokens: nsh_longbridge::ScopeTokens) -> impl IntoElement {
    view().p(px(20.0)).w(px(420.0)).child(
        theme_scope()
            .tokens(tokens)
            .child(command().items(items()).accessibility_label("Commands")),
    )
}

#[component]
fn RowsAsTheyAre() -> impl IntoElement {
    rows_under(nsh_longbridge::ScopeTokens::new())
}

/// A phone app's rows: a 20 check, a red line between rows.
#[component]
fn RowsOfAPhone() -> impl IntoElement {
    rows_under(
        nsh_longbridge::ScopeTokens::new()
            .set("menu-item-check-size-md", 20)
            .set("menu-item-separator", "#ff0000"),
    )
}

/// The ids of row `name` and the nodes inside it.
fn row_nodes(app: &Headless, name: &str) -> Vec<nsh_core::NodeId> {
    let nodes = app.screen().layout_nodes();
    let mut inside = vec![app.screen().id(&format!("role:option[{name}]")).unwrap()];
    let mut i = 0;
    while i < inside.len() {
        let at = inside[i];
        inside.extend(nodes.iter().filter(|n| n.parent == at).map(|n| n.id));
        i += 1;
    }
    inside
}

/// The check's side in row `name` and the views in it filled with `color`.
fn check_and_lines(
    app: &Headless,
    name: &str,
    color: Option<u32>,
) -> ((f32, f32), Vec<Bounds<Points>>) {
    let nodes = app.screen().layout_nodes();
    let ids = row_nodes(app, name);
    let check = nodes
        .iter()
        .filter(|n| {
            ids.contains(&n.id)
                && !matches!(n.kind, nsh_core::ViewKind::View | nsh_core::ViewKind::Text)
        })
        .find(|n| n.bounds.size.width > px(0.0))
        .map_or((0.0, 0.0), |n| {
            (n.bounds.size.width.0, n.bounds.size.height.0)
        });
    let lines = ids
        .iter()
        .filter(|id| {
            app.screen()
                .view_style(&format!("view:{id}"))
                .unwrap()
                .is_some_and(|s| s.background_color == color)
        })
        .map(|id| nodes.iter().find(|n| n.id == *id).unwrap().bounds)
        .collect();
    (check, lines)
}

/// The row tokens' defaults keep the rows as they were: a 16 check, no line.
#[test]
fn the_row_tokens_keep_the_commands_rows_as_they_were() {
    let app = start::<RowsAsTheyAre>(true);
    let (check, lines) = check_and_lines(&app, "Dark theme", common::css("#ff0000"));
    assert_eq!(check, (16.0, 16.0));
    assert!(lines.is_empty());
    assert!(
        check_and_lines(&app, "Calendar", common::css("#ff0000"))
            .1
            .is_empty()
    );
}

/// A theme's row tokens: the check's side and a line under every row but
/// the last item's, from the label's start to the row's end, on its bottom
/// edge.
#[test]
fn the_row_tokens_set_the_commands_check_and_lines() {
    let app = start::<RowsOfAPhone>(true);
    let red = common::css("#ff0000");
    let (check, _) = check_and_lines(&app, "Dark theme", red);
    assert_eq!(check, (20.0, 20.0));
    assert!(
        check_and_lines(&app, "Dark theme", red).1.is_empty(),
        "the last item"
    );
    let row = bounds(&app, "role:option[Calendar]");
    let label = bounds(&app, "role:option[Calendar] >> text:Calendar");
    let lines = check_and_lines(&app, "Calendar", red).1;
    assert_eq!(lines.len(), 1);
    let line = lines[0];
    assert_eq!(line.origin.x, label.origin.x, "{line:?} {label:?}");
    assert_eq!(
        line.origin.x + line.size.width,
        row.origin.x + row.size.width
    );
    assert_eq!(
        line.origin.y + line.size.height,
        row.origin.y + row.size.height
    );
    assert_eq!(line.size.height.0, 1.0);
}
