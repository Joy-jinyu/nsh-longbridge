//! The menu look: what every menu-like list shares (`DropdownMenu`,
//! `ContextMenu`, `Select`'s and `Combobox`'s lists, `Command`):
//! its rows (height, padding, corners, text, the highlight), their icons
//! and checks, separators, shortcuts, group headings, and the
//! sheet a touch screen shows the list in, from the `menu-*` tokens. A
//! list of values (`Select`'s, `Combobox`'s) is drawn by one piece of code
//! ([`list_look!`]). The popup
//! around the rows is the popup surface (`popup`, the `popover-*`
//! tokens). One set of tokens, so a theme that changes `menu-item-focus`
//! changes them all. `DropdownMenu`'s spec owns them. Three of them are a
//! host's conventions rather than values: whether rows draw leading icons
//! (`menu-item-icon-visible`), whether groups are divided by a line
//! (`menu-group-separator-visible`) and whether rows show shortcuts
//! (`menu-shortcut-visible`).

use std::rc::Rc;

use nsh_base::{SelectEntry, SelectItem, terminal::is_terminal};
use nsh_core::{
    element::{
        Renderer, Style, StyleRefinement, TextPartStyle, horizontal_size_class, idiom, is_catalyst,
        is_desktop, measure_text, os,
    },
    platform::{Idiom, Os, SizeClass},
    prelude::*,
};

use super::{
    class::Classes,
    field::INPUT_BORDER_WIDTH,
    icon::{IconName, icon_view},
    labels::{self, Label},
    size::Size,
    text_match::{self, Occurrences},
    typography::{font_weight, line_height},
};
use crate::{
    components::input,
    foundation::popup::POPOVER_RADIUS,
    theme::host::host_choice,
    theme::{
        TRANSPARENT, Theme, Token, kind,
        seeds::SPACING,
        semantic::{
            ACCENT, ACCENT_FOREGROUND, BORDER, BORDER_WIDTH, CONTROL_HEIGHT_LG, CONTROL_HEIGHT_MD,
            CONTROL_HEIGHT_SM, CONTROL_HEIGHT_TOUCH_LG, CONTROL_HEIGHT_XS, DESTRUCTIVE,
            FONT_WEIGHT_SEMIBOLD, ICON_SIZE_LG, ICON_SIZE_MD, ICON_SIZE_SM, ICON_SIZE_XS,
            MUTED_FOREGROUND, OPACITY_DISABLED, POPOVER_FOREGROUND, RADIUS_LG, TEXT_CONTROL_LG,
            TEXT_CONTROL_MD, TEXT_CONTROL_SM, TEXT_CONTROL_XS, TEXT_SM, TOUCH_TARGET,
        },
    },
    tokens,
};

tokens! {
    /// The space between the surface's edge and its rows (`p-1`).
    MENU_PADDING: Length = "menu-padding" => |t| t.length(SPACING),
    /// The narrowest a menu's surface gets (`min-w-[8rem]`).
    MENU_MIN_WIDTH: Length = "menu-min-width" => |t| t.px(128.0),
    /// The gap between a menu and its submenu's popup: negative, so the
    /// submenu's first row is level with its trigger row, across the
    /// surface's padding and edge.
    MENU_SUB_OFFSET: Length = "menu-sub-offset" => |t| -(t.length(MENU_PADDING) + t.length(BORDER_WIDTH)),
    /// An extra small row's height.
    MENU_ITEM_HEIGHT_XS: Length = "menu-item-height-xs" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_XS) - 4.0, t.length(TOUCH_TARGET)),
    /// A small row's height.
    MENU_ITEM_HEIGHT_SM: Length = "menu-item-height-sm" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_SM) - 4.0, t.length(TOUCH_TARGET)),
    /// A medium row's height.
    MENU_ITEM_HEIGHT_MD: Length = "menu-item-height-md" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_MD) - 4.0, t.length(TOUCH_TARGET)),
    /// A large row's height (32).
    MENU_ITEM_HEIGHT_LG: Length = "menu-item-height-lg" => |t| t.pointer_touch(t.length(CONTROL_HEIGHT_LG) - 4.0, t.length(CONTROL_HEIGHT_TOUCH_LG)),
    /// An extra small row's text size: 14 on touch screens.
    MENU_ITEM_FONT_SIZE_XS: Length = "menu-item-font-size-xs" => |t| t.pointer_touch(t.length(TEXT_CONTROL_XS), t.px(14.0)),
    /// A small row's text size: 14 on touch screens.
    MENU_ITEM_FONT_SIZE_SM: Length = "menu-item-font-size-sm" => |t| t.pointer_touch(t.length(TEXT_CONTROL_SM), t.px(14.0)),
    /// A medium row's text size: 16 on touch screens, as the platforms'
    /// menus.
    MENU_ITEM_FONT_SIZE_MD: Length = "menu-item-font-size-md" => |t| t.pointer_touch(t.length(TEXT_CONTROL_MD), t.px(16.0)),
    /// A large row's text size: 16 on touch screens.
    MENU_ITEM_FONT_SIZE_LG: Length = "menu-item-font-size-lg" => |t| t.pointer_touch(t.length(TEXT_CONTROL_LG), t.px(16.0)),
    /// A row's horizontal padding (`px-2`).
    MENU_ITEM_PADDING_X: Length = "menu-item-padding-x" => |t| t.length(SPACING) * 2.0,
    /// The space between a row's icon and its label: parts of one control
    /// (the Design Guides' 4).
    MENU_ITEM_GAP: Length = "menu-item-gap" => |t| t.length(SPACING),
    /// The least space between a row's label and what sits at its end (a
    /// shortcut, a submenu's chevron, a checkable item's or a list's
    /// check): another lane.
    MENU_ITEM_END_GAP: Length = "menu-item-end-gap" => |t| t.length(SPACING) * 2.0,
    /// A row's corner radius: concentric with the surface's, whose edge
    /// and padding lie between the two (8 − 1 − 4 = 3 by default, between
    /// the scale's tiers because it is derived). Drawn between 0 and half
    /// the row's height.
    MENU_ITEM_RADIUS: Length = "menu-item-radius" => |t| t.length(POPOVER_RADIUS) - t.length(MENU_PADDING) - t.length(BORDER_WIDTH),
    /// The highlighted row's fill (the keys or the pointer on it).
    MENU_ITEM_FOCUS: Color = "menu-item-focus" => |t| t.color(ACCENT),
    /// The highlighted row's text and icons.
    MENU_ITEM_FOCUS_FOREGROUND: Color = "menu-item-focus-foreground" => |t| t.color(ACCENT_FOREGROUND),
    /// A row's leading icon and a submenu trigger's chevron.
    MENU_ITEM_ICON_FOREGROUND: Color = "menu-item-icon-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A destructive row's text and icons.
    MENU_ITEM_DESTRUCTIVE_FOREGROUND: Color = "menu-item-destructive-foreground" => |t| t.color(DESTRUCTIVE),
    /// A destructive row's fill while highlighted: `destructive` at 10 %,
    /// 20 % in the dark.
    MENU_ITEM_DESTRUCTIVE_FOCUS: Color = "menu-item-destructive-focus" => |t| t.light_dark(t.color(DESTRUCTIVE).opacity(0.1), t.color(DESTRUCTIVE).opacity(0.2)),
    /// A row's description: the line under its label.
    MENU_ITEM_DESCRIPTION_FOREGROUND: Color = "menu-item-description-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A highlighted row's description: the highlight's text color, which
    /// reads on its fill (`muted-foreground` on `accent` falls short of
    /// 4.5 : 1 in the default light theme).
    MENU_ITEM_DESCRIPTION_FOCUS_FOREGROUND: Color = "menu-item-description-focus-foreground" => |t| t.color(MENU_ITEM_FOCUS_FOREGROUND),
    /// A row's description text size: Tailwind's `text-xs`, explanatory
    /// text; 14 on touch screens, whose rows take larger text.
    MENU_ITEM_DESCRIPTION_FONT_SIZE: Length = "menu-item-description-font-size" => |t| t.pointer_touch(t.px(12.0), t.px(14.0)),
    /// The line between groups of rows.
    MENU_SEPARATOR: Color = "menu-separator" => |t| t.color(BORDER),
    /// A shortcut's text at a row's end.
    MENU_SHORTCUT_FOREGROUND: Color = "menu-shortcut-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A shortcut's text size: Tailwind's `text-xs`, explanatory text.
    MENU_SHORTCUT_FONT_SIZE: Length = "menu-shortcut-font-size" => |t| t.px(12.0),
    /// The top corners of the sheet a touch screen shows a menu in.
    MENU_SHEET_RADIUS: Length = "menu-sheet-radius" => |t| t.length(RADIUS_LG),
    /// The space between the sheet's edge and its rows.
    MENU_SHEET_PADDING: Length = "menu-sheet-padding" => |t| t.length(SPACING) * 2.0,
    /// A list's group heading text (`Select`'s, `Combobox`'s, `Command`'s).
    MENU_LABEL_FOREGROUND: Color = "menu-label-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// A list's group heading text size: Tailwind's `text-xs`.
    MENU_LABEL_FONT_SIZE: Length = "menu-label-font-size" => |t| t.px(12.0),
    /// The weight of the part of a list row's title a query matches
    /// (`Combobox`'s): 400 draws no emphasis.
    MENU_ITEM_MATCH_FONT_WEIGHT: Number = "menu-item-match-font-weight" => |t| t.number(FONT_WEIGHT_SEMIBOLD),
    /// Whether a row draws what leads its label (1): its `icon`, an element
    /// before its label, an `inset` row's blank. 0 draws none of them, so
    /// every label starts at the row's start, as menus on web pages do;
    /// what sits at a row's end (a shortcut, a badge, a check, a chevron)
    /// stays. A host's convention: desktop and phone apps draw icons in
    /// menus, web pages do not.
    MENU_ITEM_ICON_VISIBLE: Number = "menu-item-icon-visible" => |t| t.value(1.0),
    /// Whether the line between groups of rows is drawn (1). 0 draws neither
    /// the line nor the space around it, so the groups run on as one list,
    /// as menus on web pages do; group headings stay. A host's convention:
    /// desktop and phone apps divide a menu's groups, web pages do not.
    MENU_GROUP_SEPARATOR_VISIBLE: Number = "menu-group-separator-visible" => |t| t.value(1.0),
    /// Whether a row shows its keyboard shortcut (1): a
    /// `DropdownMenuShortcut`, a command's shortcut. 0 lays none out, for a
    /// host whose menus show no shortcuts (a phone app, with no keyboard).
    MENU_SHORTCUT_VISIBLE: Number = "menu-shortcut-visible" => |t| t.value(1.0),
    /// Which side of a row its `icon` is on: 0 the start (the default), 1
    /// the end, after the label and its shortcut (iOS's menus).
    MENU_ITEM_ICON_SIDE: Number = "menu-item-icon-side" => |t| t.value(0.0),
    /// Which side of a row its check is on: 0 the end (the default), 1 the
    /// start, before the label (the desktops' menus). Menus' checkable
    /// items, `Select`'s, `Combobox`'s and `Command`'s rows.
    MENU_ITEM_CHECK_SIDE: Number = "menu-item-check-side" => |t| t.value(0.0),
    /// How a menu presents itself: 0 as the device has it (a sheet at the
    /// bottom of a phone, a popup elsewhere), 1 always a popup, 2 always a
    /// sheet. `DropdownMenu`, `ContextMenu`.
    MENU_PRESENTATION: Number = "menu-presentation" => |t| t.value(0.0),
    /// How a list of values presents itself (`Select`'s, `Combobox`'s,
    /// `DatePicker`'s): 0 as the device has it (a sheet on every touch
    /// screen, a popup on a desktop), 1 always a popup, 2 always a sheet;
    /// `menu-presentation`'s numbers.
    MENU_LIST_PRESENTATION: Number = "menu-list-presentation" => |t| t.value(0.0),
    /// The weight of a row's text: regular (400).
    MENU_ITEM_FONT_WEIGHT: Number = "menu-item-font-weight" => |t| t.value(400.0),
    /// The check on a chosen row of a list (`Select`'s, `Combobox`'s) at
    /// rest: the surface's text color, as the row's title.
    MENU_ITEM_CHECK_FOREGROUND: Color = "menu-item-check-foreground" => |t| t.color(POPOVER_FOREGROUND),
    /// The check on a highlighted row: the highlight's text color, as the
    /// row's title.
    MENU_ITEM_CHECK_FOCUS_FOREGROUND: Color = "menu-item-check-focus-foreground" => |t| t.color(MENU_ITEM_FOCUS_FOREGROUND),
    /// The side of an extra small row's check: the row's icon size.
    MENU_ITEM_CHECK_SIZE_XS: Length = "menu-item-check-size-xs" => |t| t.length(ICON_SIZE_XS),
    /// The side of a small row's check.
    MENU_ITEM_CHECK_SIZE_SM: Length = "menu-item-check-size-sm" => |t| t.length(ICON_SIZE_SM),
    /// The side of a medium row's check.
    MENU_ITEM_CHECK_SIZE_MD: Length = "menu-item-check-size-md" => |t| t.length(ICON_SIZE_MD),
    /// The side of a large row's check.
    MENU_ITEM_CHECK_SIZE_LG: Length = "menu-item-check-size-lg" => |t| t.length(ICON_SIZE_LG),
    /// A line between a list's rows, from the start of a row's title to the
    /// row's end: transparent, so none shows (a phone app's lists draw
    /// one).
    MENU_ITEM_SEPARATOR: Color = "menu-item-separator" => |_| TRANSPARENT,
    /// A pressed row's opacity: 1, the highlight alone shows the press.
    MENU_ITEM_ACTIVE_OPACITY: Number = "menu-item-active-opacity" => |t| t.value(1.0),
}

/// Whether rows draw what leads their labels here (`menu-item-icon-visible`); read
/// it in a binding, so a theme change follows.
pub fn leading_drawn(t: Theme) -> bool {
    t.number(MENU_ITEM_ICON_VISIBLE) != 0.0
}

/// Whether a row's `icon` is at its end (`menu-item-icon-side`; tracked).
pub fn icon_at_end(t: Theme) -> bool {
    MenuItemIconSide::of(t) == MenuItemIconSide::End
}

/// Whether a row's check is at its start (`menu-item-check-side`;
/// tracked).
pub fn check_at_start(t: Theme) -> bool {
    MenuItemCheckSide::of(t) == MenuItemCheckSide::Start
}

/// Which side of a menu row its `icon` is on: `menu-item-icon-side`'s
/// values, in their numbers' order (public API: never renumbered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuItemIconSide {
    /// Before the label.
    #[default]
    Start = 0,
    /// After the label and its shortcut.
    End = 1,
}

host_choice!(MenuItemIconSide => MENU_ITEM_ICON_SIDE {
    Start = 0: "A row's `icon` before its label",
    End = 1: "A row's `icon` after its label and shortcut",
});

/// Which side of a row its check is on: `menu-item-check-side`'s values,
/// in their numbers' order (public API: never renumbered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MenuItemCheckSide {
    /// After the label.
    #[default]
    End = 0,
    /// Before the label.
    Start = 1,
}

host_choice!(MenuItemCheckSide => MENU_ITEM_CHECK_SIDE {
    End = 0: "A row's check at its end",
    Start = 1: "A row's check before its label",
});

/// How a menu presents itself: `nsh/base`'s `MenuPresentation`, whose
/// variants in their order are `menu-presentation`'s numbers (checked).
pub use nsh_base::MenuPresentation;

host_choice!(MenuPresentation as menu_presentation => MENU_PRESENTATION {
    Auto = 0: "A sheet at the bottom of a phone, a popup elsewhere",
    Popover = 1: "Always a popup",
    Sheet = 2: "Always a sheet",
});

/// How a list of values presents itself: `menu-list-presentation`'s values, in
/// their numbers' order, which are `menu-presentation`'s (public API: never
/// renumbered). Its own enum, as `nsh/base`'s `MenuPresentation` is the
/// menus' convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ListPresentation {
    /// A sheet on every touch screen, a popup on a desktop.
    #[default]
    Auto = 0,
    /// Always a popup.
    Popover = 1,
    /// Always a sheet.
    Sheet = 2,
}

host_choice!(ListPresentation => MENU_LIST_PRESENTATION {
    Auto = 0: "A sheet on every touch screen, a popup on a desktop",
    Popover = 1: "Always a popup",
    Sheet = 2: "Always a sheet",
});

/// How a list of values presents itself here (`menu-list-presentation`;
/// tracked), as the `presentation` `nsh/base`'s lists take, so the list
/// `nsh/base` shows and the look this library draws on it agree.
pub fn list_presentation(t: Theme) -> MenuPresentation {
    match ListPresentation::of(t) {
        ListPresentation::Auto => MenuPresentation::Auto,
        ListPresentation::Popover => MenuPresentation::Popover,
        ListPresentation::Sheet => MenuPresentation::Sheet,
    }
}

/// The group a menu row's parts (its icon, its chevron) take the row's
/// highlight from.
pub const ROW_GROUP: &str = "nlb-menu-item";

/// What a menu gives its rows: their size.
#[derive(Debug, Clone, Copy)]
pub struct MenuLook {
    /// The rows' size.
    pub size: Memo<Size>,
}

/// Gives the rows made inside the current component `size` (call it in the
/// menu's body, before its items).
pub fn provide_menu_look(size: impl Fn() -> Size + 'static) {
    provide_context(MenuLook {
        size: computed(size),
    });
}

/// The rows' size here: the menu's, else `md`.
pub fn menu_size() -> Memo<Size> {
    match use_context::<MenuLook>() {
        Some(look) => look.size,
        None => computed(|| Size::Md),
    }
}

/// Whether `nsh/base`'s menus show as a sheet here: as `menu-presentation`
/// says, else on a touch screen, except an iPad (not a Mac app made from
/// one) in a regular width, whose menus are popups. The same condition as
/// `nsh/base`'s own, which it does not export. Read it in a binding: an
/// iPad window resized across its size class changes it.
pub fn menu_as_sheet() -> bool {
    match menu_presentation(crate::theme::theme()) {
        nsh_base::MenuPresentation::Popover => return false,
        nsh_base::MenuPresentation::Sheet => return true,
        nsh_base::MenuPresentation::Auto => {}
    }
    if is_desktop() {
        return false;
    }
    let ipad = os() == Os::Ios && idiom() == Idiom::Pad && !is_catalyst();
    !(ipad && horizontal_size_class() == SizeClass::Regular)
}

/// Whether a list (`Select`'s) shows as a sheet here: as
/// `menu-list-presentation` says, else on every touch screen (`nsh/base`'s
/// lists' own condition). Read it in a binding: a theme change follows.
pub fn list_as_sheet() -> bool {
    match list_presentation(crate::theme::theme()) {
        MenuPresentation::Popover => false,
        MenuPresentation::Sheet => true,
        MenuPresentation::Auto => !is_desktop(),
    }
}

/// The row height token of `size`.
pub fn item_height_token(size: Size) -> Token<kind::Length> {
    size.pick(
        MENU_ITEM_HEIGHT_XS,
        MENU_ITEM_HEIGHT_SM,
        MENU_ITEM_HEIGHT_MD,
        MENU_ITEM_HEIGHT_LG,
    )
}

/// The row text size token of `size`.
pub fn item_font_size_token(size: Size) -> Token<kind::Length> {
    size.pick(
        MENU_ITEM_FONT_SIZE_XS,
        MENU_ITEM_FONT_SIZE_SM,
        MENU_ITEM_FONT_SIZE_MD,
        MENU_ITEM_FONT_SIZE_LG,
    )
}

/// The side of a row's check of `size` (`menu-item-check-size-<size>`).
pub fn check_size_token(size: Size) -> Token<kind::Length> {
    size.pick(
        MENU_ITEM_CHECK_SIZE_XS,
        MENU_ITEM_CHECK_SIZE_SM,
        MENU_ITEM_CHECK_SIZE_MD,
        MENU_ITEM_CHECK_SIZE_LG,
    )
}

/// A row's check of `size`: `menu-item-check-size-<size>` square, in
/// `menu-item-check-foreground`, `menu-item-check-focus-foreground` while
/// its row ([`ROW_GROUP`]) is focused or pressed. The caller hides it or
/// places it.
pub fn check_icon(t: Theme, size: impl Fn() -> Size + Copy + 'static) -> Svg {
    // Classes, not typed group styles: `nsh/base` marks a list's or a
    // command's highlighted row by projecting focus on it, which a group's
    // `focus:` sees and its typed `focus-within` does not.
    icon_view(
        t,
        || IconName::Check,
        move || t.length(check_size_token(size())),
    )
    .app_class(move || {
        let lit = t.color(MENU_ITEM_CHECK_FOCUS_FOREGROUND);
        Some(
            ["focus", "focus-within", "active"]
                .into_iter()
                .fold(
                    Classes::new().color("", "text", t.color(MENU_ITEM_CHECK_FOREGROUND)),
                    |c, state| c.color(&format!("group-{state}/{ROW_GROUP}"), "text", lit),
                )
                .build(),
        )
    })
}

/// A pressed row's look (`active:`): the highlight ([`highlight`]) at
/// `menu-item-active-opacity`.
pub fn pressed(
    s: StyleRefinement,
    t: Theme,
    destructive: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    let s = highlight(s, t, destructive);
    // Only an opacity other than 1 is set, read as the row is made: a typed
    // opacity would win over the app's `active:opacity-*` class.
    let opacity = untracked(|| t.number(MENU_ITEM_ACTIVE_OPACITY));
    if opacity == 1.0 {
        s
    } else {
        s.opacity(opacity)
    }
}

/// Whether rows draw the line between them (`menu-item-separator` shows in
/// either appearance; tracked).
pub fn item_separator_drawn(t: Theme) -> bool {
    let c = t.color(MENU_ITEM_SEPARATOR);
    c.light.a > 0.0 || c.dark.a > 0.0
}

/// The line between rows, in a row's content box whose start is the row's
/// title: `border-width` high in `menu-item-separator`, from `start` (the
/// title's start within the box) to the row's end (`end`: the row's end
/// padding past the box), on the row's bottom edge (`below`: the row's
/// bottom padding past the box). Placed absolutely: it takes no room.
pub fn item_separator(
    t: Theme,
    start: impl Fn() -> Points + 'static,
    end: impl Fn() -> Points + 'static,
    below: impl Fn() -> Points + 'static,
) -> View {
    view()
        .absolute()
        .h(move || t.length(BORDER_WIDTH))
        .left(start)
        .right(move || -end())
        .bottom(move || -below())
        .bg(move || t.color(MENU_ITEM_SEPARATOR))
        .pointer_events(PointerEvents::None)
        .accessibility_elements_hidden(true)
}

/// A row's geometry and text on `el`: a row, its content centered
/// vertically and `menu-item-gap` apart (what sits at its end adds
/// [`end_lane`]), `menu-item-height-<size>` tall,
/// `menu-item-padding-x` at the sides, `menu-item-radius` corners,
/// `menu-item-font-size-<size>` text in one line, `menu-item-font-weight`,
/// the arrow cursor. The caller adds its colors and states.
pub fn item_row<E: Styled>(el: E, t: Theme, size: impl Fn() -> Size + Copy + 'static) -> E {
    let height = move || t.length(item_height_token(size()));
    let font_size = move || t.length(item_font_size_token(size()));
    el.flex_row()
        .items_center()
        .flex_shrink_0()
        .gap(move || t.length(MENU_ITEM_GAP))
        .h(height)
        .px(move || t.length(MENU_ITEM_PADDING_X))
        .rounded(move || item_radius(t, height()))
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        // Read as the row is made, as the other weights are: a bound weight
        // here would win over the one a label sets after it.
        .font_weight(font_weight(t, MENU_ITEM_FONT_WEIGHT))
        .whitespace_nowrap()
        .cursor(Cursor::Default)
}

/// A row on `el` (one [`item_row`] made) at least
/// `menu-item-height-<size>` tall, growing with what is taller than its
/// label's line (a `description` under the label, an app's element: an
/// avatar, a card, a `renderItem` of two lines): the space a one-line row
/// keeps above and below its label stays as its padding, as shadcn/ui
/// sizes an item by its padding (`py-1.5`). A one-line row is
/// `menu-item-height-<size>` as before. A terminal's rows are left as they
/// are.
pub(crate) fn item_grows<E: Styled>(
    el: E,
    t: Theme,
    size: impl Fn() -> Size + Copy + 'static,
) -> E {
    if is_terminal() {
        return el;
    }
    let height = move || t.length(item_height_token(size()));
    el.style_with(move |s| s.h(auto()).min_h(height).py(move || item_pad_y(t, size())))
}

/// The space a row of `size` keeps above and below its label's line
/// ([`item_grows`]).
pub(crate) fn item_pad_y(t: Theme, size: Size) -> Points {
    let line = line_height(t.length(item_font_size_token(size)));
    ((t.length(item_height_token(size)) - line) / 2.0).max(px(0.0))
}

/// `menu-item-radius`, between 0 and half a row `height` tall.
pub fn item_radius(t: Theme, height: Points) -> Points {
    t.length(MENU_ITEM_RADIUS)
        .clamp(px(0.0), (height / 2.0).max(px(0.0)))
}

/// The highlight of a row (`focus:`, `active:` on touch screens, a
/// submenu trigger's `expanded:`): the `menu-item-focus` fill and
/// `menu-item-focus-foreground` text, or a destructive row's
/// `menu-item-destructive-focus` fill with its text unchanged.
pub fn highlight(
    s: StyleRefinement,
    t: Theme,
    destructive: impl Fn() -> bool + Copy + 'static,
) -> StyleRefinement {
    s.bg(move || {
        if destructive() {
            t.color(MENU_ITEM_DESTRUCTIVE_FOCUS)
        } else {
            t.color(MENU_ITEM_FOCUS)
        }
    })
    .text_color(move || {
        if destructive() {
            t.color(MENU_ITEM_DESTRUCTIVE_FOREGROUND)
        } else {
            t.color(MENU_ITEM_FOCUS_FOREGROUND)
        }
    })
}

/// The color of a row's leading icon or chevron on `el`
/// (`menu-item-icon-foreground`, a destructive row's text color), turning
/// the highlight's text color while the row ([`ROW_GROUP`]) is focused or
/// pressed.
pub fn row_icon_color<E: Styled>(
    el: E,
    t: Theme,
    destructive: impl Fn() -> bool + Copy + 'static,
) -> E {
    let lit = move || {
        if destructive() {
            t.color(MENU_ITEM_DESTRUCTIVE_FOREGROUND)
        } else {
            t.color(MENU_ITEM_FOCUS_FOREGROUND)
        }
    };
    el.text_color(move || {
        if destructive() {
            t.color(MENU_ITEM_DESTRUCTIVE_FOREGROUND)
        } else {
            t.color(MENU_ITEM_ICON_FOREGROUND)
        }
    })
    .group_focus_within_named(ROW_GROUP, move |s| s.text_color(lit))
    .group_active_named(ROW_GROUP, move |s| s.text_color(lit))
}

/// The line between groups of rows on `el`: `border-width` tall in
/// `menu-separator`, across the surface's padding (`-mx` `menu-padding`),
/// `menu-padding` above and below; not laid out while
/// `menu-group-separator-visible` is 0.
pub fn separator<E: Styled>(el: E, t: Theme) -> E {
    el.h(move || t.length(BORDER_WIDTH))
        .flex_shrink_0()
        .mx(move || -t.length(MENU_PADDING))
        .my(move || t.length(MENU_PADDING))
        .bg(move || t.color(MENU_SEPARATOR))
        .style_when(
            move || t.number(MENU_GROUP_SEPARATOR_VISIBLE) == 0.0,
            |s| s.hidden(),
        )
}

/// What sits at a row's end (a shortcut, a submenu's chevron, a checkable
/// item's check) on `el`: `menu-item-end-gap` from the label, the row's
/// `menu-item-gap` and a start margin of the rest. The row's label before
/// it takes the room left, which puts it at the end.
pub fn end_lane<E: Styled>(el: E, t: Theme) -> E {
    el.ml(move || (t.length(MENU_ITEM_END_GAP) - t.length(MENU_ITEM_GAP)).max(px(0.0)))
}

/// A shortcut's text on `el`: at the row's end (`margin-left: auto`),
/// `menu-shortcut-font-size` with its line height, letters 0.1 em apart
/// (`tracking-widest`), in `menu-shortcut-foreground`; not laid out while
/// `menu-shortcut-visible` is 0.
pub fn shortcut<E: Styled>(el: E, t: Theme) -> E {
    let font_size = move || t.length(MENU_SHORTCUT_FONT_SIZE);
    el.ml(auto())
        .flex_shrink_0()
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .letter_spacing(move || font_size() * 0.1)
        .text_color(move || t.color(MENU_SHORTCUT_FOREGROUND))
        .style_when(
            move || t.number(MENU_SHORTCUT_VISIBLE) == 0.0,
            |s| s.hidden(),
        )
}

/// What a list of values draws besides `nsh/base`'s behavior: the app's
/// parts and the check on chosen rows. [`list_look!`] takes it.
#[derive(Clone)]
pub(crate) struct ListLook {
    /// The rows' size.
    pub size: Prop<Size>,
    /// Whether the item of this value is chosen (read in a binding).
    pub chosen: Rc<dyn Fn(&SharedString) -> bool>,
    /// The app's content of a row, in place of its title.
    pub render_item: Prop<Option<Renderer<SelectEntry>>>,
    /// The items, whose titles and group headings the list is made wide
    /// enough for ([`fit_width`]).
    pub items: Memo<Vec<SelectItem>>,
    /// The weight a row's title may be drawn in at most (`Combobox`'s
    /// matched part), which the widths are measured in.
    pub title_weight: Option<Token<kind::Number>>,
    /// The longest the list of rows gets, if capped.
    pub max_height: Option<Token<kind::Length>>,
    /// Every row keeps the check's room, chosen or not: a list that stays
    /// open while values are chosen (`Combobox`'s `multiple`), whose
    /// titles must not move as the checks come and go. Otherwise only the
    /// chosen row makes room for its check.
    pub keep_check_room: bool,
    /// The app's classes and style of the popup (or sheet).
    pub content_class: Prop<Option<SharedString>>,
    /// See `content_class`.
    pub content_style: Prop<Style>,
    /// The app's classes and style of each row.
    pub item_class: Prop<Option<SharedString>>,
    /// See `item_class`.
    pub item_style: Prop<TextPartStyle>,
    /// The app's classes and style of each group heading.
    pub label_class: Prop<Option<SharedString>>,
    /// See `label_class`.
    pub label_style: Prop<Style>,
}

/// Draws a list of values on the `nsh/base` list component `$root` builds
/// (a `Select`'s or a `Combobox`'s: the same parts): the popup surface
/// (the menu's sheet on touch screens), its zoom, the overlay behind a
/// sheet, the list's padding, the rows' look and highlight,
/// each row's content with the check while it is chosen, and the group
/// headings, with the app's classes and styles over them. A fourth
/// argument draws the rows' content in place of [`list_row`] (one made
/// with [`list_row_with`]: `Combobox`'s matched titles and create row).
macro_rules! list_look {
    ($root:ident, $t:expr, $look:expr) => {{
        let t: $crate::theme::Theme = $t;
        let look: $crate::foundation::menu::ListLook = $look;
        let row = $crate::foundation::menu::list_row(t, look.clone());
        list_look!($root, t, look, row)
    }};
    ($root:ident, $t:expr, $look:expr, $row:expr) => {{
        use $crate::foundation::{menu, popup};
        let t: $crate::theme::Theme = $t;
        let look: menu::ListLook = $look;
        $root = $root
            .popup_class(look.content_class)
            // No `onPosition` on a list: no slide, zooming from the middle.
            .popup_starting_class(move || popup::ending_class(popup::animate(t)))
            .popup_ending_class(move || popup::ending_class(popup::animate(t)))
            .backdrop_style(move |s| s.bg(move || t.color($crate::theme::semantic::OVERLAY)))
            .item_class(move || Some(menu::list_item_class(t, look.item_class.get())))
            .group_class(look.label_class)
            .render_item($row);
        let content_style = look.content_style;
        let fit = menu::fit_width(t, look.clone());
        popup::set_popup_style(&mut $root, move || {
            menu::list_surface(t, content_style.get(), fit())
        });
        let parts = $root.__element().__props_mut();
        parts.list_style = menu::list_style(t, look.size, look.max_height);
        parts.item_style = menu::list_item_style(t, look.size, true, look.item_style);
        parts.group_style = menu::list_heading_style(t, look.size, look.label_style);
    }};
}

pub(crate) use list_look;

/// The surface of a list: the popup surface, at least `menu-min-width`
/// and `fit` wide (`nsh/base` makes it as wide as the trigger: a list
/// with longer titles grows past it, its start edge still on the
/// trigger's), or the menu's sheet without its padding on touch screens
/// (the list has `menu-sheet-padding`); the app's `style` last.
pub(crate) fn list_surface(t: Theme, app: Style, fit: Points) -> Style {
    let look = if list_as_sheet() {
        crate::components::dropdown_menu::sheet_panel(t)
    } else {
        let least = t.length(MENU_MIN_WIDTH).max(fit);
        super::popup::surface(StyleRefinement::default(), t).min_w(least)
    };
    Style::from(look).then(&app)
}

/// How wide a list's surface must be for its widest title and group
/// heading to show whole (read in a binding): the popup border and
/// [`field_list_inset`] on both sides, and beside a title the check's
/// room (`menu-item-end-gap` and the icon) where its row makes it
/// ([`ListLook::keep_check_room`]: the chosen row only, unless every row
/// keeps it, as every row does with the checks at the start). The titles are measured by the
/// platform in the system font at the rows' size (in `title_weight` when
/// set), rounded up; nothing while the app draws the rows (`renderItem`,
/// whose width the library cannot know) or on touch screens, whose sheet
/// spans the window.
pub(crate) fn fit_width(t: Theme, look: ListLook) -> impl Fn() -> Points + 'static {
    move || {
        if list_as_sheet() || look.render_item.with(Option::is_some) {
            return Points::ZERO;
        }
        let size = look.size.get();
        let row_weight = t.number(MENU_ITEM_FONT_WEIGHT);
        let weight = look
            .title_weight
            .map_or(row_weight, |w| t.number(w).max(row_weight))
            .clamp(100.0, 900.0);
        let title_font = format!(
            "{} {}px system-ui",
            weight as u16,
            t.length(item_font_size_token(size)).0
        );
        let heading_font = format!("400 {}px system-ui", t.length(MENU_LABEL_FONT_SIZE).0);
        let check = t.length(MENU_ITEM_END_GAP) + t.length(check_size_token(size));
        let (title, heading) = look.items.with(|items| {
            let mut groups = Vec::<&SharedString>::new();
            let title = items
                .iter()
                .map(|i| {
                    let title = measure_text(&title_font, &i.title);
                    if keep_check_room(t, look.keep_check_room) || (look.chosen)(&i.value) {
                        title + check
                    } else {
                        title
                    }
                })
                .fold(Points::ZERO, Points::max);
            for group in items.iter().filter_map(|i| i.group.as_ref()) {
                if !groups.contains(&group) {
                    groups.push(group);
                }
            }
            let heading = groups
                .into_iter()
                .map(|g| measure_text(&heading_font, g))
                .fold(Points::ZERO, Points::max);
            (title, heading)
        });
        let sides = (t.length(BORDER_WIDTH) + field_list_inset(t, size)) * 2.0;
        px(title.max(heading).0.ceil()) + sides
    }
}

/// What a list (a `Select`'s, a `Combobox`'s) shows while no row does:
/// the app's `empty`, else "No items found." (`labels`), centered, 14, in
/// `color`, which the app's words inherit. The words sit `spacing × 3`
/// (12) from what is above them (the surface's edge, a search field's
/// line) and from the surface's bottom edge: the empty list above them
/// keeps its padding (twice `menu-padding`, `menu-sheet-padding` in a
/// sheet), which the space above counts. `menu-item-padding-x` at the sides.
pub(crate) fn empty_state(t: Theme, color: Token<kind::Color>, empty: Prop<Option<Slot>>) -> View {
    let space = move || t.length(SPACING) * 3.0;
    view()
        .pt(move || (space() - list_padding(t) * 2.0).max(px(0.0)))
        .pb(space)
        .px(move || t.length(MENU_ITEM_PADDING_X))
        .items_center()
        .text_size(move || t.length(TEXT_SM))
        .line_height(move || line_height(t.length(TEXT_SM)))
        .text_color(move || t.color(color))
        .child(match empty.get_untracked() {
            Some(_) => empty.place(|e| e).into_element(),
            None => text(move || labels::text(Label::NoItems)).into_element(),
        })
}

fn list_padding(t: Theme) -> Points {
    t.length(if list_as_sheet() {
        MENU_SHEET_PADDING
    } else {
        MENU_PADDING
    })
}

/// The search text and the row titles share this distance from the
/// inside of the popup border. A theme can change the field's border
/// independently. A sheet has no field beside it to align with.
pub(crate) fn field_list_inset(t: Theme, size: Size) -> Points {
    if list_as_sheet() {
        list_padding(t) + t.length(MENU_ITEM_PADDING_X)
    } else {
        let field = t.length(INPUT_BORDER_WIDTH) + t.length(input::padding_token(size));
        (field - t.length(BORDER_WIDTH)).max(Points::ZERO)
    }
}

/// The list takes as much of the inset as fits, the row the rest.
/// This keeps titles aligned even when the usual gutter is too wide.
fn field_list_padding_x(t: Theme, size: Size) -> Points {
    (field_list_inset(t, size) - list_padding(t)).max(Points::ZERO)
}

/// The scroll view keeps the full vertical padding at every size.
pub(crate) fn list_style(
    t: Theme,
    size: Prop<Size>,
    max_height: Option<Token<kind::Length>>,
) -> Prop<Style> {
    Prop::from(IntoReactive::<Style>::into_reactive(move || {
        let padding = list_padding(t);
        let look = StyleRefinement::default()
            .py(padding)
            .px(padding.min(field_list_inset(t, size.get())));
        let look = match max_height {
            Some(token) if !list_as_sheet() => look.max_h(t.length(token)),
            _ => look,
        };
        Style::from(look)
    }))
}

/// A list row's look: the menu row of `size`, growing with content taller
/// than its line as a menu's rows do ([`item_grows`]), its one child (the
/// row's content) stretched across it; the app's `style` last. A field's
/// list (`field`) puts [`field_list_padding_x`] at the sides.
pub(crate) fn list_item_style(
    t: Theme,
    size: Prop<Size>,
    field: bool,
    app: Prop<TextPartStyle>,
) -> Prop<TextPartStyle> {
    Prop::from(IntoReactive::<TextPartStyle>::into_reactive(move || {
        let size = size.get();
        let look = item_row(StyleRefinement::default(), t, move || size);
        let look = item_grows(look, t, move || size);
        // After the row's own padding, which `item_row` sets as it is drawn.
        let look = if field {
            look.style_with(move |s| s.px(field_list_padding_x(t, size)))
        } else {
            look
        };
        let look = look.flex_col().items_stretch().justify_center();
        TextPartStyle::from(Style::from(look).then(&Style::from(app.get())))
    }))
}

/// A field's list's group heading (a `Select`'s, a `Combobox`'s, through
/// [`list_look!`]): a row's height, the field's text inset
/// ([`field_list_inset`]), `menu-label-*` text; the app's `style` last. Only
/// a field's list calls it: a menu's rows keep `menu-item-padding-x`.
pub(crate) fn list_heading_style(t: Theme, size: Prop<Size>, app: Prop<Style>) -> Prop<Style> {
    Prop::from(IntoReactive::<Style>::into_reactive(move || {
        let size = size.get();
        let padding = Style::from(StyleRefinement::default().px(field_list_padding_x(t, size)));
        heading_look(t, size).then(&padding).then(&app.get())
    }))
}

/// A group heading's look of `size`, before the app's style: Select's,
/// Combobox's and Command's headings (the last a `TextPartStyle`).
pub(crate) fn heading_look(t: Theme, size: Size) -> Style {
    let font_size = t.length(MENU_LABEL_FONT_SIZE);
    Style::from(
        StyleRefinement::default()
            .flex_row()
            .items_center()
            .flex_shrink_0()
            .h(t.length(item_height_token(size)))
            .px(t.length(MENU_ITEM_PADDING_X))
            .text_size(font_size)
            .line_height(line_height(font_size))
            .font_weight(FontWeight::NORMAL)
            .whitespace_nowrap()
            .text_color(t.color(MENU_LABEL_FOREGROUND))
            .cursor(Cursor::Default),
    )
}

/// A list row's classes: the highlight (`focus:`, and `active:` for a
/// finger) from the tokens, which an inline style cannot take, then the
/// app's.
pub(crate) fn list_item_class(t: Theme, app: Option<SharedString>) -> SharedString {
    let fill = t.color(MENU_ITEM_FOCUS);
    let text = t.color(MENU_ITEM_FOCUS_FOREGROUND);
    let pressed = t.number(MENU_ITEM_ACTIVE_OPACITY);
    ["focus", "active"]
        .into_iter()
        .fold(Classes::new(), |c, state| {
            c.color(state, "bg", fill).color(state, "text", text)
        })
        // Only a pressed opacity other than 1 draws anything.
        .push_if(pressed != 1.0, &format!("active:opacity-[{pressed}]"))
        // The group the check takes the highlight from ([`check_icon`]).
        .push(&format!("group/{ROW_GROUP}"))
        .then(app)
}

/// Whether every row of a list keeps the check's room, chosen or not: as
/// its look asks ([`ListLook::keep_check_room`]), or with the checks at the
/// start (`menu-item-check-side`), where a room only the chosen row kept
/// would push its title out of line with the others'.
fn keep_check_room(t: Theme, look: bool) -> bool {
    look || check_at_start(t)
}

/// A list row's content: the title (or the app's `renderItem`), then the
/// check while the item is chosen. A row not chosen gives the check's room
/// to its title (unless every row keeps it: [`keep_check_room`]), so a
/// list is no wider than its trigger for a long title beside an empty
/// check column ([`fit_width`]).
pub(crate) fn list_row(t: Theme, look: ListLook) -> impl Fn(&SelectEntry) -> View + 'static {
    list_row_with(t, look, |entry: &SelectEntry| {
        title_text(text(entry.title.clone()))
    })
}

/// [`list_row`] with the title drawn by `title` (without the app's
/// `renderItem`; [`matched_title`]), which takes the room the check leaves
/// ([`title_text`]).
pub(crate) fn list_row_with(
    t: Theme,
    look: ListLook,
    title: impl Fn(&SelectEntry) -> AnyElement + 'static,
) -> impl Fn(&SelectEntry) -> View + 'static {
    let size = look.size;
    let keep = look.keep_check_room;
    let items = look.items;
    move |entry: &SelectEntry| {
        let value = entry.value.clone();
        let chosen = look.chosen.clone();
        let chosen = computed(move || chosen(&value));
        let room = move || keep_check_room(t, keep) || chosen.get();
        let side = move || {
            if room() {
                t.length(check_size_token(size.get()))
            } else {
                Points::ZERO
            }
        };
        let label = match look.render_item.get() {
            Some(render) => render
                .render(format!("item:{}", entry.index), entry.clone())
                .flex_1()
                .min_w(px(0.0))
                .into_element(),
            None => title(entry),
        };
        // At the end, or at the start (`menu-item-check-side`): one of the
        // two is laid out.
        let check = move |at_start: bool| {
            check_icon(t, move || size.get())
                .w(side)
                .h(side)
                .opacity(move || if chosen.get() { 1.0_f32 } else { 0.0 })
                .style_when(move || check_at_start(t) != at_start, |s| s.hidden())
        };
        // Under every row but the last, from the title's start: past the
        // check while it leads the row. Tracked: `nsh/base` makes a row
        // again only when its own item changes, not when items are added or
        // removed after it.
        let index = entry.index as usize;
        let last = computed(move || index + 1 >= items.with(Vec::len));
        let separator = move || {
            let start = move || {
                if check_at_start(t) && room() {
                    side() + t.length(MENU_ITEM_END_GAP)
                } else {
                    Points::ZERO
                }
            };
            let end = move || field_list_padding_x(t, size.get());
            let below = move || item_pad_y(t, size.get());
            vec![item_separator(t, start, end, below).into_element()]
        };
        view()
            .relative()
            .flex_row()
            .items_center()
            .gap(move || {
                if room() {
                    t.length(MENU_ITEM_END_GAP)
                } else {
                    Points::ZERO
                }
            })
            .when(entry.disabled, |v| {
                v.opacity(move || t.number(OPACITY_DISABLED))
            })
            .child(check(true))
            .child(label)
            .child(check(false))
            .child(when(
                move || !last.get() && !is_terminal() && item_separator_drawn(t),
                separator,
            ))
    }
}

/// A list row's title with the part `query` first matches (as the filter
/// matches: [`text_match`]) in `menu-item-match-font-weight`, the rest as
/// the row's text; one line, cut with an ellipsis. Drawn again as the
/// query changes.
pub(crate) fn matched_title(
    t: Theme,
    query: Memo<SharedString>,
) -> impl Fn(&SelectEntry) -> AnyElement + Clone + 'static {
    move |entry: &SelectEntry| matched_text(t, query, entry.title.clone())
}

/// `title` with the part `query` first matches in
/// `menu-item-match-font-weight` ([`matched_title`] of any row: a
/// command's label too), one line, cut with an ellipsis.
pub(crate) fn matched_text(t: Theme, query: Memo<SharedString>, title: SharedString) -> AnyElement {
    let folded = title.clone();
    // The runs as `(start, end, matched)`, compared as the query
    // changes: a row whose match did not move is not drawn again.
    let runs = computed(move || query.with(|q| text_match::runs(&folded, q, Occurrences::First)));
    dynamic(move || {
        let runs = runs.get();
        if !runs.iter().any(|(_, matched)| *matched) {
            return title_text(text(title.clone()));
        }
        let weight = font_weight(t, MENU_ITEM_MATCH_FONT_WEIGHT);
        let line = runs.into_iter().fold(text(""), |line, (range, matched)| {
            let run = text(SharedString::from(title[range].to_owned()));
            line.child(if matched {
                run.font_weight(weight)
            } else {
                run
            })
        });
        title_text(line)
    })
    .into_element()
}

/// A row's title on `el`: the room the check leaves, one line, an
/// ellipsis.
pub(crate) fn title_text(el: Text) -> AnyElement {
    el.flex_1().min_w(px(0.0)).truncate().into_element()
}
