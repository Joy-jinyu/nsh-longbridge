//! `DescriptionList` in a headless engine: the group role and each term
//! read before its details, the term beside its details (every term as
//! wide) or above them, columns, the text by size (the same with a pointer
//! and on a touch screen), the colors, the app's classes over the look and
//! a scope's tokens reaching it.

mod common;

use common::{bounds, css, start};
use nsh_core::{geometry::Axis, prelude::*};
use nsh_longbridge::{
    IconName, ScopeTokens, Size, badge, button, description_details, description_item,
    description_list, description_term, theme::semantic::FOREGROUND,
    theme::semantic::MUTED_FOREGROUND, theme_scope,
};

fn pair(id: &str, term: &str, details: &str) -> impl IntoElement {
    description_item()
        .test_id(format!("{id}-item").as_str())
        .child(
            description_term()
                .test_id(format!("{id}-term").as_str())
                .child(term.to_owned()),
        )
        .child(
            description_details()
                .test_id(format!("{id}-details").as_str())
                .child(details.to_owned()),
        )
}

/// A list beside, one above, one in two columns, one in a scope.
#[component]
fn Lists() -> impl IntoElement {
    view()
        .w(px(720.0))
        .items_start()
        .gap(px(24.0))
        .child(
            description_list()
                .test_id("beside")
                .accessibility_label("Order")
                .child(pair("id", "Order", "A-1024"))
                .child(pair("status", "Status", "Shipped"))
                .child(
                    description_item()
                        .child(description_term().child("Tag"))
                        .child(
                            description_details()
                                .test_id("tag-details")
                                .child(badge().test_id("tag").child("New")),
                        ),
                ),
        )
        .child(
            description_list()
                .test_id("above")
                .orientation(Axis::Vertical)
                .child(pair("name", "Name", "Ada Lovelace")),
        )
        .child(
            description_list()
                .test_id("grid")
                .columns(2u32)
                .child(pair("a", "First", "1"))
                .child(pair("b", "Second", "2"))
                .child(pair("c", "Third", "3"))
                .child(
                    description_item()
                        .test_id("wide")
                        .app_class(Some("col-span-2".into()))
                        .child(description_term().child("Notes"))
                        .child(description_details().child("Across both columns")),
                ),
        )
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("description-list-term-foreground", "#e11d48")
                        .set("description-list-term-width", 96),
                )
                .child(
                    description_list()
                        .test_id("scoped")
                        .child(pair("scoped", "Scoped", "Value")),
                ),
        )
        .child(
            description_list().child(
                description_item()
                    .child(
                        description_term()
                            .test_id("narrow-term")
                            .app_class(Some("w-[48px]".into()))
                            .child("Narrow"),
                    )
                    .child(description_details().test_id("narrow-details").child("X")),
            ),
        )
}

/// One list of each size.
#[component]
fn Sizes() -> impl IntoElement {
    view()
        .w(px(480.0))
        .children([Size::Xs, Size::Sm, Size::Md, Size::Lg].map(|size| {
            let s = size.as_str();
            description_list().size(size).child(
                description_item()
                    .child(description_term().child(format!("{s} term")))
                    .child(description_details().child(format!("{s} details"))),
            )
        }))
}

#[test]
fn a_group_named_by_its_label_reading_each_term_before_its_details() {
    let app = start::<Lists>(true);
    let screen = app.screen();
    assert!(screen.matches("role:group[Order]").unwrap());
    // No role of their own: each term and its details read as text, in order.
    let term = bounds(&app, "text:Status");
    let details = bounds(&app, "text:Shipped");
    assert_eq!(term.origin.y.0, details.origin.y.0);
    assert!(term.origin.x.0 < details.origin.x.0);
}

#[test]
fn horizontal_puts_every_term_beside_its_details_as_wide() {
    let app = start::<Lists>(true);
    let list = bounds(&app, "id:beside");
    for id in ["id", "status"] {
        let term = bounds(&app, &format!("id:{id}-term"));
        let details = bounds(&app, &format!("id:{id}-details"));
        // `description-list-term-width` (128), then the gap (16).
        assert_eq!(term.origin.x.0, list.origin.x.0);
        assert_eq!(term.size.width.0, 128.0);
        assert_eq!(details.origin.x.0 - term.origin.x.0, 144.0);
        assert_eq!(details.origin.y.0, term.origin.y.0);
        assert_eq!(
            details.origin.x.0 + details.size.width.0,
            list.origin.x.0 + list.size.width.0
        );
    }
    // `description-list-row-gap` (12) between rows: 20-point lines.
    let first = bounds(&app, "id:id-item");
    let second = bounds(&app, "id:status-item");
    assert_eq!(first.size.height.0, 20.0);
    assert_eq!(
        second.origin.y.0 - (first.origin.y.0 + first.size.height.0),
        12.0
    );
    // An element in the details is placed as it is, at the start.
    let tag = bounds(&app, "id:tag");
    let tag_details = bounds(&app, "id:tag-details");
    assert_eq!(tag.origin.x.0, tag_details.origin.x.0);
    assert!(tag.size.width.0 < tag_details.size.width.0);
}

#[test]
fn vertical_puts_the_term_above_its_details() {
    let app = start::<Lists>(true);
    let term = bounds(&app, "id:name-term");
    let details = bounds(&app, "id:name-details");
    assert_eq!(term.origin.x.0, details.origin.x.0);
    // `description-list-vertical-item-gap` (4) under the term.
    assert_eq!(
        details.origin.y.0 - (term.origin.y.0 + term.size.height.0),
        4.0
    );
    assert_eq!(term.size.width.0, bounds(&app, "id:above").size.width.0);
}

#[test]
fn columns_share_the_width_and_fill_row_by_row() {
    let app = start::<Lists>(true);
    let list = bounds(&app, "id:grid");
    let a = bounds(&app, "id:a-item");
    let b = bounds(&app, "id:b-item");
    let c = bounds(&app, "id:c-item");
    // Two equal columns, `description-list-column-gap` (32) between them.
    assert_eq!(a.size.width.0, b.size.width.0);
    assert_eq!(a.size.width.0 * 2.0 + 32.0, list.size.width.0);
    assert_eq!(b.origin.x.0 - (a.origin.x.0 + a.size.width.0), 32.0);
    assert_eq!(a.origin.y.0, b.origin.y.0);
    assert_eq!(c.origin.x.0, a.origin.x.0);
    assert!(c.origin.y.0 > a.origin.y.0);
    // An item the app spans across both.
    let wide = bounds(&app, "id:wide");
    assert_eq!(wide.size.width.0, list.size.width.0);
}

#[test]
fn the_text_follows_the_size_the_same_on_a_touch_screen() {
    for desktop in [true, false] {
        let app = start::<Sizes>(desktop);
        for (size, font, line) in [
            ("xs", 12.0, 16.0),
            ("sm", 14.0, 20.0),
            ("md", 14.0, 20.0),
            ("lg", 16.0, 24.0),
        ] {
            for part in ["term", "details"] {
                let style = app
                    .screen()
                    .span_style(&format!("text:{size} {part}"))
                    .unwrap();
                assert_eq!(style.font_size.0, font, "{size} {part}, desktop {desktop}");
                assert_eq!(
                    style.line_height.0, line,
                    "{size} {part}, desktop {desktop}"
                );
            }
        }
    }
}

#[test]
fn terms_are_muted_and_details_foreground() {
    let app = start::<Lists>(true);
    let screen = app.screen();
    let term = screen.span_style("text:Status").unwrap().color;
    let details = screen.span_style("text:Shipped").unwrap().color;
    assert_eq!(Some(term.0), common::light(MUTED_FOREGROUND));
    assert_eq!(Some(details.0), common::light(FOREGROUND));
}

#[test]
fn a_scope_and_the_apps_class_reach_the_look() {
    let app = start::<Lists>(true);
    let color = app.screen().span_style("text:Scoped").unwrap().color;
    assert_eq!(Some(color.0), css("#e11d48"));
    let term = bounds(&app, "id:scoped-term");
    let details = bounds(&app, "id:scoped-details");
    assert_eq!(term.size.width.0, 96.0);
    assert_eq!(details.origin.x.0 - term.origin.x.0, 112.0);
    // The app's class on a term wins over the token's width.
    let narrow = bounds(&app, "id:narrow-term");
    let narrow_details = bounds(&app, "id:narrow-details");
    assert_eq!(narrow.size.width.0, 48.0);
    assert_eq!(narrow_details.origin.x.0 - narrow.origin.x.0, 64.0);
}

/// A narrow list with long words on both sides.
#[component]
fn Long() -> impl IntoElement {
    view().w(px(240.0)).child(
        description_list().test_id("long").child(
            description_item()
                .child(
                    description_term()
                        .test_id("long-term")
                        .child("A term long enough to wrap"),
                )
                .child(
                    description_details()
                        .test_id("long-details")
                        .child("Details long enough to wrap onto more lines"),
                ),
        ),
    )
}

#[test]
fn long_terms_and_details_wrap_inside_their_columns() {
    let app = start::<Long>(true);
    let list = bounds(&app, "id:long");
    let term = bounds(&app, "id:long-term");
    let details = bounds(&app, "id:long-details");
    let words = bounds(&app, "text:Details long enough to wrap onto more lines");
    assert_eq!(term.size.width.0, 128.0);
    assert!(term.size.height.0 > 20.0);
    assert!(words.size.height.0 > 20.0);
    assert!(words.origin.x.0 + words.size.width.0 <= list.origin.x.0 + list.size.width.0);
    assert_eq!(details.origin.y.0, term.origin.y.0);
}

/// Details taller than a line: a badge, a text beside a button the app
/// centers in a row, a button alone.
#[component]
fn Tall() -> impl IntoElement {
    view().w(px(480.0)).child(
        description_list()
            .child(
                description_item()
                    .child(description_term().child("Status"))
                    .child(description_details().child(badge().child("Shipped"))),
            )
            .child(
                description_item()
                    .child(description_term().child("Tracking"))
                    .child(
                        description_details().child(
                            view()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(text("1Z 999"))
                                .child(
                                    button()
                                        .size(Size::Xs)
                                        .icon_only(true)
                                        .accessibility_label("Copy")
                                        .icon(IconName::Copy),
                                ),
                        ),
                    ),
            )
            .child(
                description_item()
                    .child(description_term().child("Invoice"))
                    .child(description_details().child(button().size(Size::Lg).child("Download"))),
            ),
    )
}

/// Where the first line's baseline of `words` is, as the platforms place
/// it: the half-leading, then the ascent (0.8 of the size, near every UI
/// font's).
fn baseline(app: &nsh_testing::Headless, words: &str) -> f32 {
    let at = bounds(app, &format!("text:{words}"));
    let style = app.screen().span_style(&format!("text:{words}")).unwrap();
    let (size, line) = (style.font_size.0, style.line_height.0);
    at.origin.y.0 + (line - size) / 2.0 + size * 0.8
}

#[test]
fn a_term_shares_its_details_first_baseline_whatever_they_hold() {
    let app = start::<Tall>(true);
    // The same text beside a taller button: the lines level.
    assert_eq!(
        bounds(&app, "text:Tracking").origin.y.0,
        bounds(&app, "text:1Z 999").origin.y.0
    );
    for (term, details) in [
        ("Status", "Shipped"),
        ("Tracking", "1Z 999"),
        ("Invoice", "Download"),
    ] {
        let gap = (baseline(&app, term) - baseline(&app, details)).abs();
        assert!(gap < 0.5, "{term} / {details}: {gap}");
    }
}
