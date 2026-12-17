//! `Empty` in a headless engine: its parts centered and spaced by tokens,
//! the padding following the window's width, the room it fills (and the
//! app's class over it), the media's two looks, the title's heading role,
//! the media hidden from screen readers, the dashed edge `class="border"`
//! draws, its text color in and out of a card, and a scope's tokens
//! reaching it.

mod common;

use common::{bounds, css, fill, light, start, start_styled, style};
use nsh_core::{BorderStyle, Size as Viewport, platform::Os, prelude::*};
use nsh_engine::EngineConfig;
use nsh_longbridge::{
    EmptyMediaVariant, IconName, ScopeTokens, button, card, card_content,
    components::empty::{
        EMPTY_BORDER, EMPTY_DESCRIPTION_FOREGROUND, EMPTY_MEDIA, EMPTY_MEDIA_FOREGROUND,
    },
    empty, empty_content, empty_description, empty_header, empty_media, empty_title, icon,
    theme::semantic::FOREGROUND,
    theme_scope,
};
use nsh_testing::Headless;

/// An empty state with every part, filling a 600 × 400 area.
fn every_part(id: &'static str) -> impl IntoElement {
    view().test_id("area").w(px(600.0)).h(px(400.0)).child(
        empty()
            .test_id(id)
            .child(
                empty_header()
                    .test_id("header")
                    .child(
                        empty_media()
                            .test_id("media")
                            .variant(EmptyMediaVariant::Icon)
                            .child(icon().test_id("media-icon").name(IconName::Archive)),
                    )
                    .child(empty_title().test_id("title").child("No projects yet"))
                    .child(
                        empty_description()
                            .test_id("description")
                            .child("Get started by creating your first project."),
                    ),
            )
            .child(
                empty_content()
                    .test_id("content")
                    .child(button().test_id("create").child("Create project"))
                    .child(text("Or import one")),
            ),
    )
}

#[component]
fn Full() -> impl IntoElement {
    every_part("empty")
}

/// The other forms: a dashed box, the app's class over the room it fills
/// and its padding, the media as it is, inside a card, in a scope.
#[component]
fn Forms() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            empty()
                .test_id("bordered")
                .app_class(Some("border".into()))
                .child(empty_header().child(empty_title().child("Bordered"))),
        )
        .child(
            view().test_id("column").h(px(200.0)).child(
                empty()
                    .test_id("fitted")
                    .app_class(Some("flex-none p-4".into()))
                    .child(
                        empty_header().child(empty_title().test_id("fitted-title").child("Fitted")),
                    ),
            ),
        )
        .child(
            empty().child(
                empty_header().child(
                    empty_media()
                        .test_id("as-is")
                        .child(icon().test_id("as-is-icon").name(IconName::Search)),
                ),
            ),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("card-foreground", "#e11d48"))
                .child(card().child(
                    card_content().child(empty().child(empty_content().child(text("In a card")))),
                )),
        )
        .child(empty().child(empty_content().child(text("On the page"))))
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("empty-media", "#2563eb")
                        .set("empty-media-size", 56)
                        .set("empty-padding", 8)
                        .set("empty-description-foreground", "#16a34a"),
                )
                .child(
                    empty().test_id("scoped").child(
                        empty_header()
                            .test_id("scoped-header")
                            .child(
                                empty_media()
                                    .test_id("scoped-media")
                                    .variant(EmptyMediaVariant::Icon)
                                    .child(icon().name(IconName::Search)),
                            )
                            .child(empty_description().child("Scoped")),
                    ),
                ),
        )
}

/// `C` on a `width` × `height` window of a Mac.
fn start_sized<C: Component<Props = ()>>(width: f32, height: f32) -> Headless {
    let mut config = EngineConfig {
        viewport: Viewport::new(px(width), px(height)),
        clock: nsh_engine::Clock::manual(std::time::SystemTime::now()),
        ..EngineConfig::new(nsh_testing::windowed_root::<C>())
    };
    config.environment.os = Os::MacOs;
    let mut app = Headless::start(config).unwrap();
    app.first_render().unwrap();
    app
}

fn center_x(app: &Headless, selector: &str) -> f32 {
    let b = bounds(app, selector);
    b.origin.x.0 + b.size.width.0 / 2.0
}

fn bottom(app: &Headless, selector: &str) -> f32 {
    let b = bounds(app, selector);
    b.origin.y.0 + b.size.height.0
}

#[test]
fn it_fills_its_area_and_centers_its_parts() {
    let app = start::<Full>(true);
    let area = bounds(&app, "id:area");
    let root = bounds(&app, "id:empty");
    // `flex-auto`: the area's free room, both ways.
    assert_eq!(root.size, area.size);
    // Every part centered across.
    let middle = center_x(&app, "id:empty");
    for id in [
        "id:header",
        "id:media",
        "id:title",
        "id:description",
        "id:content",
        "id:create",
    ] {
        assert!(
            (center_x(&app, id) - middle).abs() <= 0.5,
            "{id} off center"
        );
    }
    // And the column centered down: as much room above as below.
    let header = bounds(&app, "id:header");
    let above = header.origin.y.0 - root.origin.y.0;
    let below = bottom(&app, "id:empty") - bottom(&app, "id:content");
    assert!((above - below).abs() <= 0.5, "{above} above, {below} below");
}

#[test]
fn parts_are_spaced_by_tokens() {
    let app = start::<Full>(true);
    // `empty-gap` (24) between the header and the content.
    assert_eq!(
        bounds(&app, "id:content").origin.y.0 - bottom(&app, "id:header"),
        24.0
    );
    // The media 8 above the header's gap (8): 16 above the title.
    assert_eq!(
        bounds(&app, "id:title").origin.y.0 - bottom(&app, "id:media"),
        16.0
    );
    // `empty-header-gap` (8) between the title and the description.
    assert_eq!(
        bounds(&app, "id:description").origin.y.0 - bottom(&app, "id:title"),
        8.0
    );
    // `empty-content-gap` (16) between the content's children.
    assert_eq!(
        bounds(&app, "text:Or import one").origin.y.0 - bottom(&app, "id:create"),
        16.0
    );
    // The content as wide as its parent may be, up to `empty-max-width`.
    assert_eq!(bounds(&app, "id:content").size.width.0, 384.0);
    assert!(bounds(&app, "id:header").size.width.0 <= 384.0);
}

/// An empty state in a 300-wide column, for its padding.
#[component]
fn Narrow() -> impl IntoElement {
    view().w(px(300.0)).child(
        empty()
            .test_id("empty")
            .child(empty_content().test_id("content").child(view().h(px(10.0)))),
    )
}

/// The content's inset from the root's left edge.
fn inset(app: &Headless) -> f32 {
    bounds(app, "id:content").origin.x.0 - bounds(app, "id:empty").origin.x.0
}

#[test]
fn the_padding_doubles_in_a_wide_window() {
    // 800 wide (at least 768): 48 on each side.
    let app = start_sized::<Narrow>(800.0, 600.0);
    let root = bounds(&app, "id:empty");
    let content = bounds(&app, "id:content");
    assert_eq!(inset(&app), 48.0);
    assert_eq!(content.size.width.0, 300.0 - 96.0);
    assert_eq!(content.origin.y.0 - root.origin.y.0, 48.0);
    // 700 wide: `empty-padding` (24).
    let app = start_sized::<Narrow>(700.0, 600.0);
    assert_eq!(inset(&app), 24.0);
    assert_eq!(bounds(&app, "id:content").size.width.0, 300.0 - 48.0);
}

/// The window resized across 768 after the first frame: the padding
/// follows it both ways.
#[test]
fn the_padding_follows_a_resized_window() {
    let mut app = start_sized::<Narrow>(800.0, 600.0);
    assert_eq!(inset(&app), 48.0);
    app.set_viewport(Viewport::new(px(700.0), px(600.0)))
        .unwrap();
    assert_eq!(inset(&app), 24.0);
    // 768 itself is wide.
    app.set_viewport(Viewport::new(px(768.0), px(600.0)))
        .unwrap();
    assert_eq!(inset(&app), 48.0);
    app.set_viewport(Viewport::new(px(767.0), px(600.0)))
        .unwrap();
    assert_eq!(inset(&app), 24.0);
}

#[test]
fn the_apps_class_goes_over_the_room_and_the_padding() {
    let app = start_sized::<Forms>(800.0, 1600.0);
    // `flex-none`: as tall as its content, not its parent's 200.
    let fitted = bounds(&app, "id:fitted");
    let title = bounds(&app, "id:fitted-title");
    assert_eq!(title.origin.y.0 - fitted.origin.y.0, 16.0);
    assert_eq!(fitted.size.height.0, 16.0 + 28.0 + 16.0);
}

#[test]
fn the_icon_media_is_a_tinted_square_and_the_default_as_is() {
    let app = start::<Full>(true);
    assert_eq!(common::size(&app, "id:media"), (40.0, 40.0));
    assert_eq!(fill(&app, "id:media"), light(EMPTY_MEDIA));
    assert_eq!(common::size(&app, "id:media-icon"), (24.0, 24.0));
    let media = bounds(&app, "id:media");
    let icon = bounds(&app, "id:media-icon");
    assert_eq!(icon.origin.x.0 - media.origin.x.0, 8.0);
    assert_eq!(icon.origin.y.0 - media.origin.y.0, 8.0);

    let app = start_sized::<Forms>(800.0, 1600.0);
    // As it is: no fill, as big as its icon at its usual size (16).
    assert_eq!(fill(&app, "id:as-is"), None);
    assert_eq!(common::size(&app, "id:as-is-icon"), (16.0, 16.0));
    assert_eq!(common::size(&app, "id:as-is"), (16.0, 16.0));
}

#[test]
fn the_title_is_a_heading_and_the_media_is_hidden() {
    let app = start::<Full>(true);
    let screen = app.screen();
    assert!(screen.matches("role:header[No projects yet]").unwrap());
    // `text-lg` (18) on its line (28); the description 14 on 20.
    assert_eq!(bounds(&app, "id:title").size.height.0, 28.0);
    let title = screen.span_style("text:No projects yet").unwrap();
    assert_eq!(title.font_size.0, 18.0);
    assert_eq!(title.font_weight, 500);
    let description = screen
        .span_style("text:Get started by creating your first project.")
        .unwrap();
    assert_eq!(description.font_size.0, 14.0);
    assert_eq!(description.line_height.0, 20.0);
    assert_eq!(
        Some(description.color.0),
        light(EMPTY_DESCRIPTION_FOREGROUND)
    );
    for id in ["id:media", "id:media-icon"] {
        let node = screen.accessibility(Some(id)).unwrap();
        assert!(
            node.as_ref()
                .is_none_or(|n| n.role.is_none() && n.name.is_empty()),
            "{id}: {node:?}"
        );
    }
}

#[test]
fn class_border_draws_a_dashed_edge() {
    let (app, styles) = start_styled::<Forms>(true);
    let borders = style(&app, &styles, "id:bordered").borders;
    assert_eq!(borders.widths.top.0, 1.0);
    assert_eq!(borders.style, BorderStyle::Dashed);
    assert_eq!(Some(borders.colors[0].0), light(EMPTY_BORDER));
    assert_eq!(common::radius(&app, &styles, "id:bordered"), 10.0);
    // Without the class, no edge.
    let (app, styles) = start_styled::<Full>(true);
    assert_eq!(style(&app, &styles, "id:empty").borders.widths.top.0, 0.0);
}

/// Inside a part that colors its text, an empty state keeps that color;
/// elsewhere its text is `foreground` (not NSH's black).
#[test]
fn its_text_is_foreground_or_its_cards() {
    let app = start_sized::<Forms>(800.0, 1600.0);
    let screen = app.screen();
    let inside = screen.span_style("text:In a card").unwrap().color;
    assert_eq!(Some(inside.0), css("#e11d48"));
    let outside = screen.span_style("text:On the page").unwrap().color;
    assert_eq!(Some(outside.0), light(FOREGROUND));
    // The content's text is `text-sm`.
    assert_eq!(
        screen.span_style("text:On the page").unwrap().font_size.0,
        14.0
    );
}

#[test]
fn a_scope_reaches_it() {
    let app = start_sized::<Forms>(800.0, 1600.0);
    assert_eq!(fill(&app, "id:scoped-media"), css("#2563eb"));
    assert_eq!(common::size(&app, "id:scoped-media"), (56.0, 56.0));
    let root = bounds(&app, "id:scoped");
    let header = bounds(&app, "id:scoped-header");
    // `empty-padding` 8, doubled in the 800-wide window.
    assert_eq!(header.origin.y.0 - root.origin.y.0, 16.0);
    let color = app.screen().span_style("text:Scoped").unwrap().color;
    assert_eq!(Some(color.0), css("#16a34a"));
}

/// Empty states stacked in a column as tall as its content: each as tall
/// as its own content, none squeezed by the others.
#[test]
fn stacked_ones_keep_their_content() {
    #[component]
    fn Stacked() -> impl IntoElement {
        let one = |id: &'static str, media: f32| {
            theme_scope()
                .tokens(ScopeTokens::new().set("empty-media-size", media))
                .child(
                    empty().test_id(id).child(
                        empty_header()
                            .child(
                                empty_media()
                                    .variant(EmptyMediaVariant::Icon)
                                    .child(icon().name(IconName::Search)),
                            )
                            .child(empty_description().child("Nothing here")),
                    ),
                )
        };
        view()
            .items_start()
            .child(one("a", 56.0))
            .child(one("b", 40.0))
            .child(one("c", 72.0))
    }
    let app = start::<Stacked>(true);
    // The media, 8 below it, the header's gap, the description's line and
    // 48 above and below.
    for (id, media) in [("id:a", 56.0), ("id:b", 40.0), ("id:c", 72.0)] {
        assert_eq!(
            bounds(&app, id).size.height.0,
            media + 8.0 + 8.0 + 20.0 + 96.0,
            "{id}"
        );
    }
}

/// The app's class goes over the media's generated look: its side,
/// corners, fill, text color and margin.
#[test]
fn the_apps_class_goes_over_the_media() {
    #[component]
    fn Media() -> impl IntoElement {
        empty().child(
            empty_header()
                .child(
                    empty_media()
                        .test_id("media")
                        .variant(EmptyMediaVariant::Icon)
                        .app_class(Some(
                            "size-12 rounded-full bg-[#2563eb] text-[#e11d48] mb-0".into(),
                        ))
                        .child(icon().test_id("media-icon").name(IconName::Search)),
                )
                .child(empty_title().test_id("title").child("Classed")),
        )
    }
    let (app, styles) = start_styled::<Media>(true);
    assert_eq!(common::size(&app, "id:media"), (48.0, 48.0));
    assert!(common::radius(&app, &styles, "id:media") >= 24.0);
    assert_eq!(fill(&app, "id:media"), css("#2563eb"));
    // `mb-0`: only the header's gap (8) above the title.
    assert_eq!(
        bounds(&app, "id:title").origin.y.0 - bottom(&app, "id:media"),
        8.0
    );
    // The icon keeps the tile's icon size, centered.
    assert_eq!(common::size(&app, "id:media-icon"), (24.0, 24.0));
    let (app, strokes) = common::start_dark::<Media>();
    assert_eq!(
        Some(common::stroke(&app, &strokes, "id:media-icon").0),
        css("#e11d48")
    );
}

/// The tile's icon takes `empty-media-foreground` (`foreground`).
#[test]
fn the_tiles_icon_is_media_foreground() {
    let (app, strokes) = common::start_dark::<Full>();
    assert_eq!(
        common::stroke(&app, &strokes, "id:media-icon"),
        common::dark(EMPTY_MEDIA_FOREGROUND)
    );
}

/// A title at the default weight and one in a scope that sets its weight.
#[component]
fn TitleWeights() -> impl IntoElement {
    view()
        .child(empty().child(empty_header().child(empty_title().child("Plain title"))))
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("empty-title-font-weight", "600"))
                .child(empty().child(empty_header().child(empty_title().child("Bold title")))),
        )
}

#[test]
fn the_title_takes_its_weight_token() {
    let app = start::<TitleWeights>(true);
    let weight = |words: &str| {
        app.screen()
            .span_style(&format!("text:{words}"))
            .unwrap()
            .font_weight
    };
    // As before the token: `font-weight-medium`.
    assert_eq!(weight("Plain title"), 500);
    assert_eq!(weight("Bold title"), 600);
}
