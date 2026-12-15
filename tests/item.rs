//! `Item` in a headless engine: its parts laid out in a row (the header and
//! footer on lines of their own), its padding, gap and text by size, the
//! same with a pointer and on a touch screen, its variants, the media's
//! looks and place, the description cut after two lines, the roles (a list,
//! no heading, the media hidden), its text color in and out of a card, the
//! app's class over its look, and a scope's tokens reaching it.

mod common;

use common::{bounds, css, fill, light, start, start_styled, style};
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, IconName, ItemMediaVariant, ItemVariant, ScopeTokens, Size, button, card,
    card_content,
    components::item::{
        ITEM_DESCRIPTION_FOREGROUND, ITEM_MEDIA, ITEM_MEDIA_BORDER, ITEM_MUTED, ITEM_OUTLINE_BORDER,
    },
    icon, item, item_actions, item_content, item_description, item_footer, item_group, item_header,
    item_media, item_title, separator,
    theme::semantic::FOREGROUND,
    theme_scope,
};
use nsh_testing::Headless;

fn bottom(app: &Headless, selector: &str) -> f32 {
    let b = bounds(app, selector);
    b.origin.y.0 + b.size.height.0
}

fn right(app: &Headless, selector: &str) -> f32 {
    let b = bounds(app, selector);
    b.origin.x.0 + b.size.width.0
}

/// An item with every part, 400 wide.
#[component]
fn Full() -> impl IntoElement {
    view().w(px(400.0)).items_start().child(
        item()
            .test_id("item")
            .w_full()
            .child(item_header().test_id("header").child(text("Header")))
            .child(
                item_media()
                    .test_id("media")
                    .variant(ItemMediaVariant::Icon)
                    .child(icon().test_id("media-icon").name(IconName::User)),
            )
            .child(
                item_content()
                    .test_id("content")
                    .child(item_title().test_id("title").child("Profile verified"))
                    .child(
                        item_description()
                            .test_id("description")
                            .child("Your profile has been verified."),
                    ),
            )
            .child(
                item_actions()
                    .test_id("actions")
                    .child(
                        button()
                            .test_id("review")
                            .variant(ButtonVariant::Outline)
                            .size(Size::Sm)
                            .child("Review"),
                    )
                    .child(button().test_id("more").size(Size::Sm).child("More")),
            )
            .child(item_footer().test_id("footer").child(text("Footer"))),
    )
}

#[test]
fn its_parts_share_a_line_and_the_header_and_footer_take_their_own() {
    let app = start::<Full>(true);
    let root = bounds(&app, "id:item");
    // `p-4`: the header 16 in from the edge (and the 1 of the edge).
    let header = bounds(&app, "id:header");
    assert_eq!(header.origin.y.0 - root.origin.y.0, 17.0);
    assert_eq!(header.origin.x.0 - root.origin.x.0, 17.0);
    // As wide as the item inside its padding.
    assert_eq!(header.size.width.0, 400.0 - 34.0);
    // The media, the content and the actions on the next line, `gap-4`
    // below the header and apart.
    let media = bounds(&app, "id:media");
    let content = bounds(&app, "id:content");
    assert_eq!(content.origin.y.0 - bottom(&app, "id:header"), 16.0);
    assert_eq!(content.origin.x.0 - right(&app, "id:media"), 16.0);
    assert_eq!(
        bounds(&app, "id:actions").origin.x.0 - right(&app, "id:content"),
        16.0
    );
    // The actions at the end, the content taking the room between.
    assert_eq!(right(&app, "id:item") - right(&app, "id:actions"), 17.0);
    assert!(media.origin.x.0 - root.origin.x.0 == 17.0);
    // The actions `gap-2` apart.
    assert_eq!(
        bounds(&app, "id:more").origin.x.0 - right(&app, "id:review"),
        8.0
    );
    // The footer below them all, on a line of its own.
    let footer = bounds(&app, "id:footer");
    let line = bottom(&app, "id:content").max(bottom(&app, "id:actions"));
    assert_eq!(footer.origin.y.0 - line, 16.0);
    assert_eq!(footer.size.width.0, 400.0 - 34.0);
    assert_eq!(bottom(&app, "id:item") - bottom(&app, "id:footer"), 17.0);
    // The title over the description, `gap-1` apart.
    assert_eq!(
        bounds(&app, "id:description").origin.y.0 - bottom(&app, "id:title"),
        4.0
    );
}

/// One item of each size, with a title, a description and a small button.
#[component]
fn Sizes() -> impl IntoElement {
    let one = |id: &'static str, size: Size| {
        item()
            .test_id(id)
            .size(size)
            .child(
                item_media()
                    .test_id(&format!("{id}-media"))
                    .child(icon().test_id(&format!("{id}-icon")).name(IconName::User)),
            )
            .child(
                item_content()
                    .test_id(&format!("{id}-content"))
                    .child(
                        item_title()
                            .test_id(&format!("{id}-title"))
                            .child(format!("Title {id}")),
                    )
                    .child(item_description().child(format!("Description {id}"))),
            )
            .child(
                item_actions().child(
                    button()
                        .test_id(&format!("{id}-button"))
                        .size(Size::Sm)
                        .child("Open"),
                ),
            )
    };
    view()
        .w(px(400.0))
        .child(one("xs", Size::Xs))
        .child(one("sm", Size::Sm))
        .child(one("md", Size::Md))
        .child(one("lg", Size::Lg))
}

#[test]
fn the_size_sets_the_padding_gap_text_and_icons() {
    for desktop in [true, false] {
        let app = start::<Sizes>(desktop);
        let screen = app.screen();
        for (id, px_, py, gap, text, icon) in [
            ("xs", 12.0, 8.0, 8.0, 12.0, 12.0),
            ("sm", 16.0, 12.0, 10.0, 14.0, 14.0),
            ("md", 16.0, 16.0, 16.0, 14.0, 16.0),
            ("lg", 20.0, 20.0, 16.0, 16.0, 16.0),
        ] {
            let root = bounds(&app, &format!("id:{id}"));
            let media = bounds(&app, &format!("id:{id}-media"));
            // The edge (1) and the padding; the media at the top beside a
            // description.
            assert_eq!(media.origin.x.0 - root.origin.x.0, 1.0 + px_, "{id}");
            assert_eq!(media.origin.y.0 - root.origin.y.0, 1.0 + py, "{id}");
            assert_eq!(
                bounds(&app, &format!("id:{id}-content")).origin.x.0
                    - right(&app, &format!("id:{id}-media")),
                gap,
                "{id}"
            );
            assert_eq!(
                common::size(&app, &format!("id:{id}-icon")),
                (icon, icon),
                "{id}"
            );
            let title = screen.span_style(&format!("text:Title {id}")).unwrap();
            assert_eq!(title.font_size.0, text, "{id}");
            assert_eq!(title.font_weight, 500, "{id}");
            let description = screen
                .span_style(&format!("text:Description {id}"))
                .unwrap();
            assert_eq!(description.font_size.0, text, "{id}");
            // The item is as tall as its padding and its tallest part: the
            // content's two lines, or the button.
            let content = common::size(&app, &format!("id:{id}-content")).1;
            let button = common::size(&app, &format!("id:{id}-button")).1;
            assert_eq!(
                root.size.height.0,
                2.0 + 2.0 * py + content.max(button),
                "{id}"
            );
        }
        // The item itself is no target: only the button in it grows on a
        // touch screen (`sm`: 28 with a pointer, 36 on touch).
        let button = common::size(&app, "id:md-button").1;
        assert_eq!(button, if desktop { 28.0 } else { 36.0 });
    }
}

/// Beside a description, media smaller than the title's line (an icon at
/// the item's size) is centered on the title's first line at every size.
#[test]
fn the_media_is_centered_on_the_titles_first_line() {
    let app = start::<Sizes>(true);
    for (id, line) in [("xs", 16.0), ("sm", 20.0), ("md", 20.0), ("lg", 24.0)] {
        let title = bounds(&app, &format!("id:{id}-title"));
        assert_eq!(title.size.height.0, line, "{id}");
        let icon = bounds(&app, &format!("id:{id}-icon"));
        let icon_center = icon.origin.y.0 + icon.size.height.0 / 2.0;
        let line_center = title.origin.y.0 + line / 2.0;
        assert_eq!(icon_center, line_center, "{id}");
    }
}

/// The variants, the media's looks, and an item in a card and in a scope.
#[component]
fn Forms() -> impl IntoElement {
    let words = || item_content().child(item_title().child("Words"));
    view()
        .w(px(400.0))
        .gap(px(8.0))
        .child(item().test_id("default").child(words()))
        .child(
            item()
                .test_id("outline")
                .variant(ItemVariant::Outline)
                .child(words()),
        )
        .child(
            item()
                .test_id("muted")
                .variant(ItemVariant::Muted)
                .child(words()),
        )
        .child(
            item()
                .test_id("no-description")
                .child(
                    item_media()
                        .test_id("centered")
                        .child(icon().name(IconName::User)),
                )
                .child(item_content().child(item_title().child("Only a title")))
                .child(item_actions().child(button().test_id("tall").size(Size::Lg).child("Go"))),
        )
        .child(
            item()
                .child(
                    item_media()
                        .test_id("image")
                        .variant(ItemMediaVariant::Image)
                        .child(
                            view()
                                .test_id("picture")
                                .app_class(Some("size-full".into())),
                        ),
                )
                .child(item_content().child(item_title().child("Image"))),
        )
        .child(
            item()
                .test_id("classed")
                .variant(ItemVariant::Outline)
                .app_class(Some("px-0 rounded-none border-[#e11d48]".into()))
                .child(
                    item_media()
                        .test_id("classed-media")
                        .child(icon().name(IconName::User)),
                )
                .child(item_content().child(item_title().child("Classed"))),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("card-foreground", "#e11d48"))
                .child(
                    card().child(card_content().child(
                        item().child(item_content().child(item_title().child("In a card"))),
                    )),
                ),
        )
        .child(item().child(item_content().child(item_title().child("On the page"))))
}

/// An item in a scope that changes its tokens.
#[component]
fn Scoped() -> impl IntoElement {
    view().w(px(400.0)).child(
        theme_scope()
            .tokens(
                ScopeTokens::new()
                    .set("item-muted", "#2563eb")
                    .set("item-padding-y-md", 4)
                    .set("item-media-size", 48)
                    .set("item-description-foreground", "#16a34a"),
            )
            .child(
                item()
                    .test_id("scoped")
                    .variant(ItemVariant::Muted)
                    .child(
                        item_media()
                            .test_id("scoped-media")
                            .variant(ItemMediaVariant::Icon)
                            .child(icon().name(IconName::User)),
                    )
                    .child(
                        item_content()
                            .test_id("scoped-content")
                            .child(item_description().child("Scoped")),
                    ),
            ),
    )
}

#[test]
fn the_variants_draw_an_edge_or_a_fill() {
    let (app, styles) = start_styled::<Forms>(true);
    // Every variant has the 1 edge, so they are one size.
    for id in ["id:default", "id:outline", "id:muted"] {
        assert_eq!(style(&app, &styles, id).borders.widths.top.0, 1.0, "{id}");
        assert_eq!(common::radius(&app, &styles, id), 8.0, "{id}");
    }
    assert_eq!(
        common::size(&app, "id:default"),
        common::size(&app, "id:outline")
    );
    // `default`: a transparent edge, no fill.
    assert_eq!(fill(&app, "id:default"), None);
    assert_eq!(
        style(&app, &styles, "id:default").borders.colors[0].0 & 0xff,
        0
    );
    // `outline`: the edge in `item-outline-border`, no fill.
    assert_eq!(
        Some(style(&app, &styles, "id:outline").borders.colors[0].0),
        light(ITEM_OUTLINE_BORDER)
    );
    assert_eq!(fill(&app, "id:outline"), None);
    // `muted`: `item-muted`.
    assert_eq!(fill(&app, "id:muted"), light(ITEM_MUTED));
}

#[test]
fn the_media_has_three_looks_and_its_place() {
    let (app, styles) = start_styled::<Full>(true);
    // `icon`: a bordered, tinted 32 square, its icon 16 in its middle.
    assert_eq!(common::size(&app, "id:media"), (32.0, 32.0));
    assert_eq!(fill(&app, "id:media"), light(ITEM_MEDIA));
    let edge = style(&app, &styles, "id:media").borders;
    assert_eq!(edge.widths.top.0, 1.0);
    assert_eq!(Some(edge.colors[0].0), light(ITEM_MEDIA_BORDER));
    assert_eq!(common::size(&app, "id:media-icon"), (16.0, 16.0));
    let media = bounds(&app, "id:media");
    let icon = bounds(&app, "id:media-icon");
    assert_eq!(icon.origin.x.0 - media.origin.x.0, 8.0);
    // Beside a description, taller than the title's line: it starts with
    // the title, unmoved.
    let content = bounds(&app, "id:content");
    assert_eq!(media.origin.y.0, content.origin.y.0);
    assert_eq!(
        format!("{:?}", style(&app, &styles, "id:media").transform),
        "[]"
    );

    let app = start::<Forms>(true);
    // `image`: a 40 square its content fills.
    assert_eq!(common::size(&app, "id:image"), (40.0, 40.0));
    assert_eq!(common::size(&app, "id:picture"), (40.0, 40.0));
    // Without a description: centered on the line (the large button, 36).
    let item = bounds(&app, "id:no-description");
    let centered = bounds(&app, "id:centered");
    assert_eq!(fill(&app, "id:centered"), None);
    assert_eq!(common::size(&app, "id:centered"), (16.0, 16.0));
    let middle = item.origin.y.0 + item.size.height.0 / 2.0;
    assert_eq!(centered.origin.y.0 + 8.0, middle);
}

/// A description goes to the top when it comes after the first frame, and
/// back when it goes.
#[test]
fn the_media_follows_the_description() {
    #[component]
    fn Toggled() -> impl IntoElement {
        let shown = signal(false);
        view()
            .child(
                button()
                    .test_id("toggle")
                    .on_press(move |_: &_| shown.update(|s| *s = !*s))
                    .child("Toggle"),
            )
            .child(
                item()
                    .test_id("item")
                    .child(
                        item_media()
                            .test_id("media")
                            .child(icon().name(IconName::User)),
                    )
                    .child(
                        item_content()
                            .child(item_title().child("Title"))
                            .child(dynamic(move || {
                                shown
                                    .get()
                                    .then(|| item_description().child("Now described"))
                            })),
                    )
                    .child(item_actions().child(button().size(Size::Lg).child("Go"))),
            )
    }
    let mut app = start::<Toggled>(true);
    let top =
        |app: &Headless| bounds(app, "id:media").origin.y.0 - bounds(app, "id:item").origin.y.0;
    // Centered on the 36 button's line: 1 + 16 + (36 - 16) / 2.
    assert_eq!(top(&app), 27.0);
    app.press("id:toggle").unwrap();
    app.settle();
    assert_eq!(top(&app), 1.0 + 16.0);
    app.press("id:toggle").unwrap();
    app.settle();
    assert_eq!(top(&app), 27.0);
}

/// A long description in a narrow item: two lines, unless the app's class
/// keeps them all.
#[component]
fn Long() -> impl IntoElement {
    let long = "A description long enough to need more than two lines in an item this narrow, so it is cut \
                after the second one and the rest is left out.";
    view()
        .w(px(220.0))
        .child(item().child(item_content().child(item_description().test_id("cut").child(long))))
        .child(
            item().child(
                item_content().child(
                    item_description()
                        .test_id("whole")
                        .app_class(Some("line-clamp-none".into()))
                        .child(long),
                ),
            ),
        )
}

#[test]
fn the_description_is_cut_after_two_lines() {
    let app = start::<Long>(true);
    assert_eq!(bounds(&app, "id:cut").size.height.0, 40.0);
    assert!(bounds(&app, "id:whole").size.height.0 > 40.0);
    let app = start::<Full>(true);
    let description = app
        .screen()
        .span_style("text:Your profile has been verified.")
        .unwrap();
    assert_eq!(description.line_height.0, 20.0);
    assert_eq!(
        Some(description.color.0),
        light(ITEM_DESCRIPTION_FOREGROUND)
    );
}

/// A group of items with a separator between them.
#[component]
fn Group() -> impl IntoElement {
    item_group()
        .test_id("group")
        .accessibility_label("Settings")
        .child(
            item()
                .test_id("first")
                .child(item_content().child(item_title().child("First"))),
        )
        .child(separator())
        .child(
            item()
                .test_id("second")
                .child(item_content().child(item_title().child("Second"))),
        )
}

#[test]
fn a_group_is_a_list_and_the_media_is_hidden() {
    let app = start::<Group>(true);
    let screen = app.screen();
    assert!(screen.matches("role:list[Settings]").unwrap());
    // A column: the separator (1) between the items.
    assert_eq!(
        bounds(&app, "id:second").origin.y.0
            - common::size(&app, "id:first").1
            - bounds(&app, "id:first").origin.y.0,
        1.0
    );
    let app = start::<Full>(true);
    let screen = app.screen();
    // The title is no heading.
    assert!(!screen.matches("role:header[Profile verified]").unwrap());
    for id in ["id:media", "id:media-icon"] {
        let node = screen.accessibility(Some(id)).unwrap();
        assert!(
            node.as_ref()
                .is_none_or(|n| n.role.is_none() && n.name.is_empty()),
            "{id}: {node:?}"
        );
    }
}

/// Inside a part that colors its text, an item keeps that color;
/// elsewhere its text is `foreground` (not NSH's black).
#[test]
fn its_text_is_foreground_or_its_cards() {
    let app = start::<Forms>(true);
    let screen = app.screen();
    let inside = screen.span_style("text:In a card").unwrap().color;
    assert_eq!(Some(inside.0), css("#e11d48"));
    let outside = screen.span_style("text:On the page").unwrap().color;
    assert_eq!(Some(outside.0), light(FOREGROUND));
}

#[test]
fn the_apps_class_goes_over_its_look() {
    let (app, styles) = start_styled::<Forms>(true);
    let root = style(&app, &styles, "id:classed");
    assert_eq!(root.border_radius.0, 0.0);
    assert_eq!(Some(root.borders.colors[0].0), css("#e11d48"));
    // `px-0`: the media at the edge, inside its 1.
    assert_eq!(
        bounds(&app, "id:classed-media").origin.x.0 - bounds(&app, "id:classed").origin.x.0,
        1.0
    );
}

#[test]
fn a_scope_reaches_it() {
    let app = start::<Scoped>(true);
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
    assert_eq!(common::size(&app, "id:scoped-media"), (48.0, 48.0));
    // `item-padding-y-md` 4, inside the 1 edge; the media at the top.
    let root = bounds(&app, "id:scoped");
    assert_eq!(
        bounds(&app, "id:scoped-media").origin.y.0 - root.origin.y.0,
        1.0 + 4.0
    );
    let color = app.screen().span_style("text:Scoped").unwrap().color;
    assert_eq!(Some(color.0), css("#16a34a"));
}
