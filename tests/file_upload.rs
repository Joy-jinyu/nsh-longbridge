//! `FileUpload` in a headless engine: a press (and Return or Space) opens
//! the system's picker with the root's options, what the user picked is
//! reported with the files over `maxSize` apart, drops are reported and
//! kept to `accept`, `multiple` and `limit`, disabled and loading take no
//! press and no drop, the drag-over and invalid looks, the dashed edge,
//! the sizes, the tile, and the list's open and remove buttons with their
//! names.

mod common;

use common::{fill, light, start, start_styled, style};
use nsh_core::{
    BorderStyle, FileContents, ImageData,
    picker::{Pick, PickedFile},
    prelude::*,
};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    FileUploadFiles, FileUploadFilter, ScopeTokens, Size,
    components::file_upload::{
        FILE_UPLOAD, FILE_UPLOAD_BORDER, FILE_UPLOAD_BORDER_INVALID, FILE_UPLOAD_DRAGGING,
        FILE_UPLOAD_DRAGGING_BORDER,
    },
    file_upload, file_upload_description, file_upload_dropzone, file_upload_item, file_upload_list,
    file_upload_title, file_upload_trigger, theme_scope,
};
use nsh_testing::Headless;

/// `C` on a window tall enough for every dropzone of [`Zones`], a Mac's
/// (`desktop`) or an iPhone's.
fn start_tall<C: Component<Props = ()>>(desktop: bool) -> Headless {
    let mut config = EngineConfig {
        viewport: nsh_core::Size::new(px(800.0), px(1400.0)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = if desktop {
        nsh_core::platform::Os::MacOs
    } else {
        nsh_core::platform::Os::Ios
    };
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

/// What `onFiles` gave, one line a report: the read files with their
/// sizes, the ones too large, the URLs.
fn line(e: &FileUploadFiles) -> String {
    let files: Vec<_> = e
        .files
        .iter()
        .map(|f| format!("{}={}/{}", f.name, f.size, f.data.len()))
        .collect();
    let large: Vec<_> = e
        .too_large
        .iter()
        .map(|f| format!("{}={}", f.name, f.size))
        .collect();
    format!(
        "files:{} large:{} uris:{}",
        files.join(","),
        large.join(","),
        e.uris.join(",")
    )
}

/// A dropzone for up to three documents of at most 4 bytes, a single one,
/// a disabled one, a loading one, an invalid one and a small one, each
/// reporting to the log under it.
#[component]
fn Zones() -> impl IntoElement {
    let log = signal(Vec::<String>::new());
    let note = move |who: &'static str| {
        move |e: &FileUploadFiles| log.update(|l| l.push(format!("{who} {}", line(e))))
    };
    let zone = |id: &'static str, title: &'static str| {
        file_upload_dropzone()
            .test_id(id)
            .child(file_upload_title().child(title))
            .child(file_upload_description().child("PDF or text"))
    };
    view()
        .w(px(400.0))
        .child(
            file_upload()
                .multiple(true)
                .limit(3)
                .max_size(Some(4))
                .accept(vec![
                    FileUploadFilter::new("Documents", ["pdf", ".TXT"]),
                    FileUploadFilter::new("Nothing", Vec::<String>::new()),
                    FileUploadFilter::new("Any", ["*"]),
                ])
                .on_files(note("docs"))
                .child(zone("docs", "Documents")),
        )
        .child(
            file_upload()
                .on_files(note("one"))
                .child(zone("one", "Single")),
        )
        .child(
            file_upload()
                .disabled(true)
                .on_files(note("off"))
                .child(zone("off", "Off")),
        )
        .child(
            file_upload()
                .loading(true)
                .on_files(note("busy"))
                .child(zone("busy", "Busy")),
        )
        .child(
            file_upload()
                .invalid(true)
                .on_files(note("bad"))
                .child(zone("bad", "Bad")),
        )
        .child(
            file_upload().on_files(note("more")).child(
                file_upload_dropzone()
                    .test_id("more")
                    .size(Size::Sm)
                    .child(file_upload_title().child("More"))
                    .child(file_upload_description().child("Hidden words")),
            ),
        )
        .child(text(move || format!("log:{}", log.get().join("|"))))
}

fn bytes(n: usize) -> ImageData {
    ImageData::from(vec![7u8; n])
}

fn log(app: &Headless) -> String {
    app.screen()
        .texts()
        .into_iter()
        .find(|t| t.starts_with("log:"))
        .unwrap_or_default()
        .to_owned()
}

fn files_request(app: &Headless) -> nsh_core::picker::FilePickRequest {
    match app.pending_pick().expect("a pick is asked") {
        Pick::Files(request) => request,
        other => panic!("not a pick of files: {other:?}"),
    }
}

#[test]
fn a_press_opens_the_picker_with_the_roots_options() {
    let mut app = start_tall::<Zones>(true);
    app.answer_picks_myself();
    app.press("id:docs").unwrap();
    let request = files_request(&app);
    assert_eq!(request.limit, 3);
    assert!(request.multiple());
    assert_eq!(request.max_size, Some(4));
    // The filters without extensions (none, or `*` alone) are left out;
    // the others are NSH's.
    assert_eq!(request.filters.len(), 1);
    assert_eq!(request.filters[0].name, "Documents");
    assert_eq!(request.filters[0].extensions, ["pdf", "txt"]);
    app.answer_pick(Vec::new()).unwrap();

    app.press("id:one").unwrap();
    let request = files_request(&app);
    assert_eq!(request.limit, 1);
    assert!(!request.multiple());
    assert_eq!(request.max_size, None);
    assert!(request.filters.is_empty());
}

#[test]
fn picked_files_are_reported_with_the_ones_too_large_apart() {
    let mut app = start_tall::<Zones>(true);
    app.answer_picks_myself();
    app.press("id:docs").unwrap();
    app.answer_pick(vec![
        PickedFile::new("a.pdf", "application/pdf", bytes(3)),
        // Over `maxSize` (4): reported without its bytes.
        PickedFile::new("b.pdf", "application/pdf", bytes(9)),
        PickedFile::too_large("c.pdf", "application/pdf", 900),
        // Past the limit of three.
        PickedFile::new("d.pdf", "application/pdf", bytes(1)),
    ])
    .unwrap();
    assert_eq!(
        log(&app),
        "log:docs files:a.pdf=3/3 large:b.pdf=9,c.pdf=900 uris:"
    );
}

#[test]
fn a_cancelled_pick_reports_nothing() {
    let mut app = start_tall::<Zones>(true);
    app.answer_picks_myself();
    app.press("id:docs").unwrap();
    app.answer_pick(Vec::new()).unwrap();
    assert_eq!(log(&app), "log:");
}

#[test]
fn return_and_space_open_the_picker() {
    let mut app = start_tall::<Zones>(true);
    app.answer_picks_myself();
    common::tab(&mut app);
    app.press_key("Enter").unwrap();
    assert!(matches!(app.pending_pick(), Some(Pick::Files(_))));
    app.answer_pick(Vec::new()).unwrap();
    app.press_key("space").unwrap();
    assert_eq!(app.picks().len(), 2);
}

#[test]
fn a_desktop_drop_reports_the_urls_kept_to_accept_and_limit() {
    let mut app = start_tall::<Zones>(true);
    app.drop_files(
        "id:docs",
        [
            "file:///tmp/a.pdf",
            "file:///tmp/b.png",
            "file:///tmp/c.TXT",
            "file:///tmp/folder",
            "file:///tmp/d.pdf",
            "file:///tmp/e.pdf",
        ]
        .map(String::from)
        .to_vec(),
    )
    .unwrap();
    assert_eq!(
        log(&app),
        "log:docs files: large: uris:file:///tmp/a.pdf,file:///tmp/c.TXT,file:///tmp/d.pdf"
    );
    // Without `multiple`, one; without `accept`, any (a folder too).
    app.drop_files(
        "id:one",
        ["file:///tmp/folder", "file:///tmp/a.pdf"]
            .map(String::from)
            .to_vec(),
    )
    .unwrap();
    assert!(log(&app).ends_with("|one files: large: uris:file:///tmp/folder"));
}

#[test]
fn a_drop_of_nothing_accepted_reports_nothing() {
    let mut app = start_tall::<Zones>(true);
    app.drop_files("id:docs", vec!["file:///tmp/b.png".into()])
        .unwrap();
    assert_eq!(log(&app), "log:");
}

/// A drop with contents (the web): the files kept to `accept`, `limit` and
/// `maxSize`, as a pick's.
#[test]
fn a_drop_with_contents_reports_files_as_a_pick_does() {
    let mut app = start_tall::<Zones>(true);
    let id = app.screen().id("id:docs").unwrap();
    let contents = FileContents::new(
        vec![
            PickedFile::new("x.pdf", "application/pdf", bytes(2)),
            PickedFile::new("y.png", "image/png", bytes(2)),
            PickedFile::new("z.pdf", "application/pdf", bytes(8)),
        ],
        Vec::new(),
        None,
    );
    app.engine().control().dispatch_event(
        id,
        EventKind::FileDrop,
        EventPayload::FileContents(Box::new(contents)),
    );
    app.settle();
    assert_eq!(log(&app), "log:docs files:x.pdf=2/2 large:z.pdf=8 uris:");
}

#[test]
fn disabled_and_loading_take_no_press_and_no_drop() {
    let mut app = start_tall::<Zones>(true);
    app.answer_picks_myself();
    let screen = app.screen();
    assert!(!screen.enabled("id:off").unwrap());
    assert!(screen.accessibility_state("id:off").unwrap().disabled);
    let busy = screen.accessibility_state("id:busy").unwrap();
    assert!(busy.busy && !busy.disabled);
    let _ = app.press("id:off");
    let _ = app.press("id:busy");
    assert!(app.picks().is_empty());
    // NSH delivers no drop to a disabled view; a loading one hears it and
    // reports none.
    assert!(
        app.drop_files("id:off", vec!["file:///tmp/a.pdf".into()])
            .is_err()
    );
    app.drop_files("id:busy", vec!["file:///tmp/a.pdf".into()])
        .unwrap();
    assert_eq!(log(&app), "log:");
}

fn drag(app: &mut Headless, selector: &str, kind: EventKind, payload: EventPayload) {
    let id = app.screen().id(selector).unwrap();
    app.engine().control().dispatch_event(id, kind, payload);
    app.settle();
}

#[test]
fn a_drag_over_lights_it_until_it_leaves_or_drops() {
    let (mut app, styles) = start_styled::<Zones>(true);
    let edge = |app: &Headless, id: &str| Some(style(app, &styles, id).borders.colors[0].0);
    let offer = || EventPayload::FileDrop(vec!["file:///tmp/a.pdf".into()]);
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_BORDER));
    assert_eq!(fill(&app, "id:docs"), light(FILE_UPLOAD));

    drag(&mut app, "id:docs", EventKind::FileDragEnter, offer());
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_DRAGGING_BORDER));
    assert_eq!(fill(&app, "id:docs"), light(FILE_UPLOAD_DRAGGING));
    // Its own: the dropzone beside it stays as it is.
    assert_eq!(edge(&app, "id:one"), light(FILE_UPLOAD_BORDER));
    drag(
        &mut app,
        "id:docs",
        EventKind::FileDragLeave,
        EventPayload::None,
    );
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_BORDER));
    assert_eq!(fill(&app, "id:docs"), light(FILE_UPLOAD));

    drag(&mut app, "id:docs", EventKind::FileDragEnter, offer());
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_DRAGGING_BORDER));
    app.drop_files("id:docs", vec!["file:///tmp/a.pdf".into()])
        .unwrap();
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_BORDER));

    // A drag of web links only drops nothing here: not lit.
    let links = FileContents::new(Vec::new(), Vec::new(), None)
        .with_links(vec!["https://example.com/a.pdf".into()]);
    drag(
        &mut app,
        "id:docs",
        EventKind::FileDragEnter,
        EventPayload::FileContents(Box::new(links)),
    );
    assert_eq!(edge(&app, "id:docs"), light(FILE_UPLOAD_BORDER));

    // Disabled, a drag does not light it.
    drag(&mut app, "id:off", EventKind::FileDragEnter, offer());
    assert_eq!(edge(&app, "id:off"), light(FILE_UPLOAD_BORDER));
}

#[test]
fn its_edge_is_dashed_and_invalid_turns_it_destructive() {
    let (app, styles) = start_styled::<Zones>(true);
    let borders = style(&app, &styles, "id:docs").borders;
    assert_eq!(borders.style, BorderStyle::Dashed);
    assert_eq!(borders.widths.top.0, 1.0);
    assert_eq!(common::radius(&app, &styles, "id:docs"), 10.0);
    let bad = style(&app, &styles, "id:bad").borders;
    assert_eq!(Some(bad.colors[0].0), light(FILE_UPLOAD_BORDER_INVALID));
}

#[test]
fn screen_readers_read_the_title_and_the_description() {
    let app = start_tall::<Zones>(true);
    let screen = app.screen();
    let node = screen.accessibility(Some("id:docs")).unwrap().unwrap();
    assert_eq!(node.role, Some(AccessibilityRole::Button));
    assert!(node.name.contains("Documents"), "{node:?}");
    assert!(node.name.contains("PDF or text"), "{node:?}");
    // At `sm` the description is hidden, from screen readers too.
    let more = screen.accessibility(Some("id:more")).unwrap().unwrap();
    assert!(more.name.contains("More"), "{more:?}");
    assert!(!more.name.contains("Hidden words"), "{more:?}");
}

#[test]
fn the_sizes_set_its_height_and_layout() {
    let app = start_tall::<Zones>(true);
    let (w, h) = common::size(&app, "id:docs");
    assert_eq!(w, 400.0);
    assert!(h >= 128.0, "{h}");
    // One row: the icon beside the title.
    assert_eq!(common::size(&app, "id:more").1, 36.0);
    let touch = start_tall::<Zones>(false);
    assert_eq!(common::size(&touch, "id:more").1, 48.0);
}

/// A small and a medium dropzone whose title is longer than their room.
#[component]
fn LongTitles() -> impl IntoElement {
    let zone = |id: &'static str, size: Size| {
        file_upload().on_files(|_: &FileUploadFiles| {}).child(
            file_upload_dropzone()
                .test_id(id)
                .size(size)
                .child(
                    file_upload_title().child(format!("{id}: Drop files here or click to choose")),
                )
                .child(file_upload_description().child("Any file")),
        )
    };
    view()
        .w(px(240.0))
        .child(zone("sm", Size::Sm))
        .child(zone("md", Size::Md))
}

#[test]
fn a_long_title_stays_inside_a_row_and_wraps_in_a_box() {
    let app = start::<LongTitles>(true);
    let zone = common::bounds(&app, "id:sm");
    let title = common::bounds(&app, "text:/sm: Drop files/");
    // One line inside the padding, the row at its height.
    assert_eq!(title.size.height.0, 20.0, "{title:?}");
    assert!(
        title.origin.x.0 + title.size.width.0 <= zone.origin.x.0 + zone.size.width.0 - 16.0,
        "{title:?} in {zone:?}"
    );
    assert_eq!(zone.size.height.0, 36.0);
    // A box wraps it, and keeps to its own width.
    let zone = common::bounds(&app, "id:md");
    let title = common::bounds(&app, "text:/md: Drop files/");
    assert!(title.size.height.0 > 20.0, "{title:?}");
    assert!(
        title.size.width.0 <= zone.size.width.0 - 32.0,
        "{title:?} in {zone:?}"
    );
}

/// A tile with its label and caption, and one whose side a scope sets.
#[component]
fn Tiles() -> impl IntoElement {
    let count = signal(0usize);
    view()
        .items_start()
        .child(
            file_upload()
                .multiple(true)
                .on_files(move |e: &FileUploadFiles| count.update(|c| *c += e.uris.len()))
                .child(
                    file_upload_trigger()
                        .test_id("tile")
                        .accessibility_label("Add photos")
                        .child("0/3"),
                ),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("file-upload-trigger-size", 64))
                .child(
                    file_upload().child(
                        file_upload_trigger()
                            .test_id("small")
                            .accessibility_label("Add"),
                    ),
                ),
        )
        .child(text(move || format!("count:{}", count.get())))
}

#[test]
fn the_tile_is_a_named_square_that_picks_and_takes_drops() {
    let mut app = start::<Tiles>(true);
    app.answer_picks_myself();
    assert!(app.screen().matches("role:button[Add photos]").unwrap());
    assert_eq!(common::size(&app, "id:tile"), (80.0, 80.0));
    assert_eq!(common::size(&app, "id:small"), (64.0, 64.0));
    assert!(app.screen().matches("text:0/3").unwrap());
    app.press("role:button[Add photos]").unwrap();
    assert!(matches!(app.pending_pick(), Some(Pick::Files(_))));
    app.answer_pick(Vec::new()).unwrap();
    app.drop_files(
        "id:tile",
        vec!["file:///tmp/a.png".into(), "file:///tmp/b.png".into()],
    )
    .unwrap();
    app.wait_for("text:count:2").unwrap();
}

/// An openable file, a removable one named by the app, one named by the
/// library, and a plain one.
#[component]
fn Files() -> impl IntoElement {
    let log = signal(String::new());
    let note = move |s: &'static str| move || log.update(|l| l.push_str(s));
    view()
        .w(px(300.0))
        .child(
            file_upload_list()
                .test_id("list")
                .child(
                    file_upload_item()
                        .test_id("a")
                        .openable(true)
                        .on_open(note("open-a;"))
                        .child("report-with-a-long-name-that-does-not-fit-on-one-line-at-all.pdf"),
                )
                .child(
                    file_upload_item()
                        .test_id("b")
                        .removable(true)
                        .remove_accessibility_label(Some("Remove b.pdf".into()))
                        .on_remove(note("remove-b;"))
                        .child("b.pdf"),
                )
                .child(
                    file_upload_item()
                        .test_id("c")
                        .removable(true)
                        .on_remove(note("remove-c;"))
                        .child("c.pdf"),
                )
                .child(file_upload_item().test_id("d").child("d.pdf")),
        )
        .child(text(move || format!("events:{}", log.get())))
}

#[test]
fn an_item_opens_and_removes_with_named_buttons() {
    let mut app = start::<Files>(true);
    let screen = app.screen();
    assert_eq!(
        screen.accessibility(Some("id:list")).unwrap().unwrap().role,
        Some(AccessibilityRole::List)
    );
    assert!(screen.matches("role:button[Remove b.pdf]").unwrap());
    // Without its label, the library's "Remove".
    assert!(screen.matches("role:button[Remove]").unwrap());
    // A plain name is no button; a row without `removable` has no remove.
    assert!(!screen.matches("role:button[d.pdf]").unwrap());
    assert_eq!(screen.count("role:button").unwrap(), 3);
    app.press("role:button[Remove b.pdf]").unwrap();
    app.press("role:button[Remove]").unwrap();
    app.press("text:/report-with/").unwrap();
    app.wait_for("text:events:remove-b;remove-c;open-a;")
        .unwrap();
}

#[test]
fn a_long_name_is_cut_to_one_line() {
    let app = start::<Files>(true);
    let name = common::bounds(&app, "text:/report-with/");
    assert!(name.size.width.0 <= 300.0, "{name:?}");
    assert_eq!(name.size.height.0, 20.0);
    // 8 above and below, and the line under every row but the last.
    assert_eq!(common::size(&app, "id:a"), (300.0, 37.0));
    assert_eq!(common::size(&app, "id:d").1, 36.0);
}

#[test]
fn return_on_a_focused_name_opens_it() {
    let mut app = start::<Files>(true);
    common::tab(&mut app);
    app.press_key("Enter").unwrap();
    app.wait_for("text:events:open-a;").unwrap();
}

#[test]
fn tsx_gets_the_payload_and_the_filter() {
    let registry = nsh_longbridge::registry();
    let ts = nsh_core::element::declarations(&registry, &[]);
    for wanted in [
        "onFiles?: (event: FileUploadFiles) => void;",
        "accept?: (FileUploadFilter)[];",
        "maxSize?: number | null;",
        "tooLarge: (InputUnreadFile)[];",
        "files: (InputPastedFile)[];",
        "uris: (string)[];",
        "extensions: (string)[];",
        "onOpen?: () => void;",
        "onRemove?: () => void;",
        "removeAccessibilityLabel?: string | null;",
    ] {
        assert!(ts.contains(wanted), "{wanted}");
    }
}

#[test]
fn from_tsx_a_drop_and_a_pick_reach_on_files_and_remove_takes_a_name_out() {
    let mut app = common::start_tsx("tests/tsx/file_upload.tsx", true);
    app.answer_picks_myself();
    app.wait_for("text:got:").unwrap();
    app.drop_files(
        "id:zone",
        vec!["file:///tmp/b.pdf".into(), "file:///tmp/c.png".into()],
    )
    .unwrap();
    app.wait_for("text:got:files: uris:file:///tmp/b.pdf")
        .unwrap();
    assert!(app.screen().matches("role:button[Remove b.pdf]").unwrap());
    app.press("id:zone").unwrap();
    app.answer_pick(vec![PickedFile::new("d.pdf", "application/pdf", bytes(5))])
        .unwrap();
    app.wait_for("text:got:files:d.pdf=5 uris:").unwrap();
    app.press("role:button[Remove a.pdf]").unwrap();
    app.wait_for_gone(
        "role:button[Remove a.pdf]",
        std::time::Duration::from_secs(2),
    )
    .unwrap();
}
