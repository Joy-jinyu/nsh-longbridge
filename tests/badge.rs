//! `Badge` in a headless engine: its size on both kinds of screens, a
//! one-character badge's circle, its variants' fills, an icon's size inside it, what screen readers get, and
//! a scope's tokens reaching its look.

mod common;

use common::{bounds, css, fill, light, size, start};
use nsh_core::prelude::*;
use nsh_longbridge::{
    BadgePresentation, BadgeVariant, IconName, ScopeTokens, badge,
    components::badge::{
        BADGE_DEFAULT, BADGE_DESTRUCTIVE, BADGE_DOT_FOREGROUND, BADGE_INFO, BADGE_INFO_FOREGROUND,
        BADGE_SECONDARY, BADGE_SUCCESS, BADGE_SUCCESS_DOT, BADGE_SUCCESS_FOREGROUND, BADGE_WARNING,
        BADGE_WARNING_FOREGROUND,
    },
    icon,
    theme::semantic::SUCCESS,
    theme_scope,
};

/// Each variant, one with an icon, and one in a scope.
#[component]
fn Badges() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(badge().test_id("default").child("Badge"))
        .child(
            badge()
                .test_id("secondary")
                .variant(BadgeVariant::Secondary)
                .child("Secondary"),
        )
        .child(
            badge()
                .test_id("destructive")
                .variant(BadgeVariant::Destructive)
                .child("Destructive"),
        )
        .child(
            badge()
                .test_id("outline")
                .variant(BadgeVariant::Outline)
                .child("Outline"),
        )
        .child(
            badge()
                .test_id("icon")
                .variant(BadgeVariant::Secondary)
                .child(icon().name(IconName::Plus).test_id("glyph"))
                .child("Verified"),
        )
        .child(
            theme_scope()
                .tokens(ScopeTokens::new().set("primary", "#2563eb"))
                .child(badge().test_id("scoped").child("Scoped")),
        )
        .child(
            view()
                .w(px(60.0))
                .child(badge().test_id("long").child("A very long badge")),
        )
        .child(
            badge()
                .test_id("count")
                .app_class(Some("px-1".into()))
                .child("3"),
        )
}

/// Badges in a column that stretches its children, beside a two-line name
/// in a row that centers its children, and given a width by a class.
#[component]
fn Layouts() -> impl IntoElement {
    view()
        .w(px(400.0))
        .child(badge().test_id("in-column").child("Badge"))
        .child(
            view()
                .test_id("row")
                .flex_row()
                .items_center()
                .child(view().w(px(120.0)).h(px(40.0)))
                .child(badge().test_id("in-row").child("Owner")),
        )
        .child(
            badge()
                .test_id("classed")
                .app_class(Some("w-16".into()))
                .child("B"),
        )
}

/// uisweep invariant: as tall as a line of `text-sm` (20), so a badge beside
/// one does not make it taller.
#[test]
fn a_badge_is_20_high_on_every_screen() {
    for desktop in [true, false] {
        let app = start::<Badges>(desktop);
        for id in ["default", "outline", "icon"] {
            assert_eq!(
                size(&app, &format!("id:{id}")).1,
                20.0,
                "{id}, desktop {desktop}"
            );
        }
    }
}

/// A count (one character, a tight padding as counts take) makes a
/// circle, not a pill narrower than it is tall.
#[test]
fn a_one_character_badge_is_as_wide_as_it_is_tall() {
    for desktop in [true, false] {
        let app = start::<Badges>(desktop);
        assert_eq!(size(&app, "id:count"), (20.0, 20.0), "desktop {desktop}");
    }
}

#[test]
fn variants_take_their_fills() {
    let app = start::<Badges>(true);
    assert_eq!(fill(&app, "id:default"), light(BADGE_DEFAULT));
    assert_eq!(fill(&app, "id:secondary"), light(BADGE_SECONDARY));
    assert_eq!(fill(&app, "id:destructive"), light(BADGE_DESTRUCTIVE));
    assert_eq!(fill(&app, "id:outline"), None);
}

#[test]
fn an_icon_in_a_badge_is_12() {
    let app = start::<Badges>(true);
    assert_eq!(size(&app, "id:glyph"), (12.0, 12.0));
}

#[test]
fn a_badge_is_as_wide_as_its_content_and_no_wider_than_its_parent() {
    let app = start::<Badges>(true);
    let (w, _) = size(&app, "id:default");
    assert!(w < 80.0, "as wide as its text, not its parent: {w}");
    assert!(size(&app, "id:long").0 <= 60.0);
}

#[test]
fn screen_readers_read_its_text_and_cannot_focus_it() {
    let app = start::<Badges>(true);
    let screen = app.screen();
    assert!(screen.shows("Badge"));
    assert!(!screen.matches("role:button[Badge]").unwrap());
}

#[test]
fn a_scope_primary_reaches_the_default_fill() {
    let app = start::<Badges>(true);
    assert_eq!(fill(&app, "id:scoped"), css("#2563eb"));
}

#[test]
fn a_stretching_column_does_not_widen_it() {
    let app = start::<Layouts>(true);
    let (w, _) = size(&app, "id:in-column");
    assert!(w < 80.0, "as wide as its text, not the column: {w}");
}

#[test]
fn a_row_centers_it_beside_taller_content() {
    let app = start::<Layouts>(true);
    let row = bounds(&app, "id:row");
    let badge = bounds(&app, "id:in-row");
    let above = badge.origin.y.0 - row.origin.y.0;
    let below = row.size.height.0 - above - badge.size.height.0;
    assert_eq!(row.size.height.0, 40.0);
    assert_eq!(above, below, "centered in the row, not at its top");
}

#[test]
fn a_width_class_goes_over_its_own_width() {
    let app = start::<Layouts>(true);
    assert_eq!(size(&app, "id:classed").0, 64.0);
}

#[test]
fn an_icon_child_sits_beside_the_label_not_in_it() {
    let app = start::<Badges>(true);
    common::assert_beside_words(&app, "id:glyph", "Verified");
    common::assert_strut_fits_words(&app, "Verified");
}

/// The status tints and the dot form, each beside a plain badge.
#[component]
fn Tones() -> impl IntoElement {
    view()
        .items_start()
        .gap(px(8.0))
        .child(
            badge()
                .test_id("success")
                .variant(BadgeVariant::Success)
                .child("Approved"),
        )
        .child(
            badge()
                .test_id("warning")
                .variant(BadgeVariant::Warning)
                .child("Pending"),
        )
        .child(
            badge()
                .test_id("info")
                .variant(BadgeVariant::Info)
                .child("Running"),
        )
        .child(
            badge()
                .test_id("dot")
                .variant(BadgeVariant::Success)
                .presentation(BadgePresentation::Dot)
                .child("Online"),
        )
        .child(
            theme_scope()
                .tokens(
                    ScopeTokens::new()
                        .set("badge-warning-dot", "#e11d48")
                        .set("badge-dot-size", 8),
                )
                .child(
                    badge()
                        .test_id("scoped-dot")
                        .variant(BadgeVariant::Warning)
                        .presentation(BadgePresentation::Dot)
                        .child("Expiring"),
                ),
        )
}

/// The views directly in `selector`, with their fills.
fn children(app: &nsh_testing::Headless, selector: &str) -> Vec<(Option<u32>, (f32, f32))> {
    let screen = app.screen();
    let parent = screen.id(selector).unwrap();
    screen
        .layout_nodes()
        .into_iter()
        .filter(|n| n.parent == parent && !n.hidden)
        .map(|n| {
            let id = format!("view:{}", n.id);
            (
                screen
                    .view_style(&id)
                    .unwrap()
                    .and_then(|s| s.background_color),
                (n.bounds.size.width.0, n.bounds.size.height.0),
            )
        })
        .collect()
}

#[test]
fn status_variants_take_a_tint_and_a_shade_of_their_color() {
    let app = start::<Tones>(true);
    for (id, tint, shade, words) in [
        (
            "success",
            BADGE_SUCCESS,
            BADGE_SUCCESS_FOREGROUND,
            "Approved",
        ),
        (
            "warning",
            BADGE_WARNING,
            BADGE_WARNING_FOREGROUND,
            "Pending",
        ),
        ("info", BADGE_INFO, BADGE_INFO_FOREGROUND, "Running"),
    ] {
        assert_eq!(fill(&app, &format!("id:{id}")), light(tint), "{id}");
        let color = app
            .screen()
            .span_style(&format!("text:{words}"))
            .unwrap()
            .color
            .0;
        assert_eq!(Some(color), light(shade), "{id}");
        // A tint: the status color, faint.
        assert!(light(tint).unwrap() & 0xff < 0x40, "{id}");
        assert_eq!(size(&app, &format!("id:{id}")).1, 20.0, "{id}");
    }
    // The shade is not the status color itself: on its tint it is darker.
    assert_ne!(light(BADGE_SUCCESS_FOREGROUND), light(SUCCESS));
}

#[test]
fn the_dot_form_has_a_colored_dot_neutral_text_and_no_fill() {
    let app = start::<Tones>(true);
    assert_eq!(fill(&app, "id:dot"), None);
    assert_eq!(size(&app, "id:dot").1, 20.0);
    let color = app.screen().span_style("text:Online").unwrap().color.0;
    assert_eq!(Some(color), light(BADGE_DOT_FOREGROUND));
    let dots: Vec<_> = children(&app, "id:dot")
        .into_iter()
        .filter(|(fill, _)| fill.is_some())
        .collect();
    assert_eq!(dots, vec![(light(BADGE_SUCCESS_DOT), (6.0, 6.0))]);
    // No side padding: the dot starts at the badge's edge, past its border.
    let badge = bounds(&app, "id:dot");
    let text = bounds(&app, "text:Online");
    assert_eq!(text.origin.x.0 - badge.origin.x.0, 1.0 + 6.0 + 4.0);
    // A scope colors and sizes one variant's dot.
    let scoped: Vec<_> = children(&app, "id:scoped-dot")
        .into_iter()
        .filter(|(fill, _)| fill.is_some())
        .collect();
    assert_eq!(scoped, vec![(css("#e11d48"), (8.0, 8.0))]);
    // Without `dot` there is no dot.
    assert!(
        children(&app, "id:success")
            .iter()
            .all(|(fill, _)| fill.is_none())
    );
}

#[component]
fn WideDot() -> impl IntoElement {
    view().child(
        badge()
            .test_id("status")
            .app_class(Some("w-48".into()))
            .presentation(BadgePresentation::Dot)
            .dot_class(Some("bg-[#e11d48]".into()))
            .child("Ready"),
    )
}

#[test]
fn a_dot_stays_at_the_start_of_a_wide_status_column_and_takes_its_class() {
    let app = start::<WideDot>(true);
    let status = bounds(&app, "id:status");
    assert_eq!(status.size.width, px(192.0));
    assert_eq!(
        bounds(&app, "text:Ready").origin.x - status.origin.x,
        px(11.0)
    );
    assert!(children(&app, "id:status").contains(&(css("#e11d48"), (6.0, 6.0))));
}
