//! Host conventions from Rust: what a host sets in the theme it gives its
//! apps, by name instead of by number (`docs/tokens.md`, "Host
//! conventions").
//!
//! A switch (`menu-shortcut-visible`) is a `bool`: [`switch_to_token_value`],
//! [`switch_from_token_value`]. A choice among more (`toast-placement`) is
//! an enum implementing [`HostConvention`], each variant's discriminant the
//! value's number. [`HostConventions`] holds the ones a host sets and gives
//! them as the `(name, value)` pairs of a theme.

use super::ScopeTokens;
use crate::{
    components::{
        accordion::{ACCORDION_TRIGGER_HOVER_UNDERLINE, AccordionTriggerIconSide},
        date_picker::{
            DatePickerIconSide, MENU_SHEET_CLOSE_BUTTON_VISIBLE, MENU_SHEET_GRABBER_VISIBLE,
            MENU_SHEET_HEADER_VISIBLE,
        },
        dialog::{
            DIALOG_CLOSE_BUTTON_VISIBLE, DialogFooterLayout, DialogFooterOrder, DialogHeaderAlign,
            DialogPresentation,
        },
        number_input::NumberInputControls,
        radio_group::RadioGroupItemIndicator,
        select::{SelectCover, SelectTriggerIcon},
        sheet::{SHEET_CLOSE_BUTTON_VISIBLE, SheetFooterLayout},
        table::TABLE_ROW_STRIPE_VISIBLE,
        tabs::TabsListOverflow,
        toast::{ToastCloseButton, ToastEntrance, ToastPlacement},
    },
    foundation::{
        field::INPUT_CLEAR_BUTTON_VISIBLE,
        menu::{
            ListPresentation, MENU_GROUP_SEPARATOR_VISIBLE, MENU_ITEM_ICON_VISIBLE,
            MENU_SHORTCUT_VISIBLE, MenuItemCheckSide, MenuItemIconSide, MenuPresentation,
        },
    },
    theme::semantic::{LINK_CURSOR, LINK_HOVER_UNDERLINE},
};

/// A host convention that chooses among more than two values: an enum, one
/// variant a value. The variants' discriminants are the values' numbers,
/// written out (`TopLeft = 0`): they are public API, so a variant is never
/// renumbered or reordered, and a new one takes the next number. Where a
/// prop chooses the same thing, the token's numbers are that prop's enum
/// in order.
///
/// Sealed: only the library's enums implement it, since `VALUES` is hidden
/// table plumbing an outside type could not keep in step.
pub trait HostConvention: sealed::Sealed + Copy + Default + Sized + 'static {
    /// The token's name: `toast-placement`.
    const TOKEN: &'static str;

    /// Every value, in its number's order: the number, the variant's name,
    /// its doc. What the generated tables are made from, not public API.
    #[doc(hidden)]
    const VALUES: &'static [HostValue];

    /// The value a theme sets for this variant: its number (`"2"`).
    fn to_token_value(self) -> &'static str;

    /// The variant a theme's value names: `"2"` (or `"2.0"`) gives the
    /// variant numbered 2; `None` for a value no variant has.
    fn from_token_value(value: &str) -> Option<Self>;
}

/// Seals [`HostConvention`]: the trait is public, its supertrait is not
/// nameable outside the crate.
pub(crate) mod sealed {
    /// Implemented by `host_choice!` alone.
    pub trait Sealed {}
}

/// One value of a host convention: its number, its name (the Rust
/// variant's, `TopLeft`; `Off` and `On` for a switch) and what it draws.
/// What the generated tables are made from (`tests/host_conventions.rs`),
/// not public API: hidden, and free to change.
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostValue {
    /// The number a theme sets.
    pub value: u8,
    /// The value's name, in UpperCamelCase.
    pub name: &'static str,
    /// What it draws.
    pub doc: &'static str,
}

/// Whether a host convention is a switch or a choice among more values.
/// Not public API, as [`HostValue`].
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostKind {
    /// 0 off, 1 on: a `bool` in Rust.
    Switch,
    /// One of more values: an enum implementing [`HostConvention`].
    Choice,
}

/// A host convention as the generated tables list it. Not public API, as
/// [`HostValue`].
#[doc(hidden)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostConventionDecl {
    /// The token's name.
    pub token: &'static str,
    /// A switch or a choice.
    pub kind: HostKind,
    /// The Rust enum of a choice (`ToastPlacement`).
    pub enum_name: Option<&'static str>,
    /// Its values, in their numbers' order.
    pub values: &'static [HostValue],
    /// The default's number.
    pub default: u8,
    /// The components that read it.
    pub read_by: &'static [&'static str],
}

/// A switch's value in a theme: `"1"` on, `"0"` off.
pub fn switch_to_token_value(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

/// Whether a theme's value turns a switch on: `"0"` off, another number on
/// (as the components read it); `None` for a value that is not a number.
pub fn switch_from_token_value(value: &str) -> Option<bool> {
    let n = value.trim().parse::<f32>().ok().filter(|n| n.is_finite())?;
    Some(n != 0.0)
}

/// The number a theme's value names, if it is a whole one.
pub(crate) fn token_index(value: &str) -> Option<u8> {
    let n = value.trim().parse::<f32>().ok()?;
    (n >= 0.0 && n.fract() == 0.0 && n <= 255.0).then_some(n as u8)
}

/// Implements [`HostConvention`] for a choice's enum, each variant with its
/// number (its discriminant, checked) and what it draws, and gives it
/// `of(t)`: the variant the theme's token holds (tracked), the default for
/// a number no variant has.
///
/// `nsh/base`'s own enum for the same choice (`MenuPresentation`) is taken
/// as it is, its variants in its order checked against the numbers: given
/// `as name`, the reading is the crate's function `name(t)`, since an
/// outside type cannot have `of`.
macro_rules! host_choice {
    ($ty:ident as $of:ident => $token:path { $( $variant:ident = $n:literal: $doc:literal, )* }) => {
        $crate::theme::host::host_choice!(@convention $ty => $token { $( $variant = $n: $doc, )* });

        /// The variant the theme's token holds (tracked); the default for a
        /// number no variant has.
        pub(crate) fn $of(t: $crate::theme::Theme) -> $ty {
            let n = t.number($token);
            $( if n == $n as f32 { return $ty::$variant; } )*
            $ty::default()
        }
    };
    ($ty:ident => $token:path { $( $variant:ident = $n:literal: $doc:literal, )* }) => {
        $crate::theme::host::host_choice!(@convention $ty => $token { $( $variant = $n: $doc, )* });

        impl $ty {
            /// The variant the theme's token holds (tracked); the default
            /// for a number no variant has.
            pub(crate) fn of(t: $crate::theme::Theme) -> Self {
                let n = t.number($token);
                $( if n == $n as f32 { return Self::$variant; } )*
                Self::default()
            }
        }
    };
    (@convention $ty:ident => $token:path { $( $variant:ident = $n:literal: $doc:literal, )* }) => {
        const _: () = { $( assert!($ty::$variant as u8 == $n); )* };

        impl $crate::theme::host::sealed::Sealed for $ty {}

        impl $crate::theme::HostConvention for $ty {
            const TOKEN: &'static str = $token.name();
            const VALUES: &'static [$crate::theme::HostValue] = &[
                $( $crate::theme::HostValue { value: $n, name: stringify!($variant), doc: $doc }, )*
            ];

            fn to_token_value(self) -> &'static str {
                match self { $( Self::$variant => stringify!($n), )* }
            }

            fn from_token_value(value: &str) -> Option<Self> {
                match $crate::theme::host::token_index(value)? {
                    $( $n => Some(Self::$variant), )*
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use host_choice;

/// A value of [`HostConventions`]: what it sets in a theme.
trait TokenValue {
    fn token_value(self) -> &'static str;
}

impl TokenValue for bool {
    fn token_value(self) -> &'static str {
        switch_to_token_value(self)
    }
}

impl<T: HostConvention> TokenValue for T {
    fn token_value(self) -> &'static str {
        self.to_token_value()
    }
}

macro_rules! host_conventions {
    (
        switches {
            $( $(#[$sdoc:meta])* $sfield:ident = $sdefault:literal => $stoken:path,
                read by [$($sby:literal),*], off $off:literal, on $on:literal; )*
        }
        choices {
            $( $(#[$cdoc:meta])* $cfield:ident: $cty:ident, read by [$($cby:literal),*]; )*
        }
    ) => {
        /// The host conventions a host sets: each field a token, `None` (the
        /// default) leaving it to the theme. [`HostConventions::to_tokens`]
        /// gives the ones set as a theme's `(name, value)` pairs, for the
        /// theme the host gives its apps; [`HostConventions::scope_tokens`]
        /// as a `ThemeScope`'s. Each field has a setter of its name; a new
        /// convention is a new field (`non_exhaustive`).
        ///
        /// ```
        /// # use nsh_longbridge::HostConventions;
        /// let web = HostConventions::default().menu_shortcut_visible(false);
        /// assert_eq!(web.to_tokens(), [("menu-shortcut-visible", "0")]);
        /// ```
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct HostConventions {
            $( $(#[$sdoc])* pub $sfield: Option<bool>, )*
            $( $(#[$cdoc])* pub $cfield: Option<$cty>, )*
        }

        // By the tokens it sets, which tell two apart as its fields do:
        // `nsh/base`'s enums it holds (`MenuPresentation`) are not `Hash`.
        impl std::hash::Hash for HostConventions {
            fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
                self.to_tokens().hash(state);
            }
        }

        impl HostConventions {
            /// Every convention set to its default: the library's own look,
            /// `themes/default.json`'s values.
            pub fn defaults() -> Self {
                Self {
                    $( $sfield: Some($sdefault), )*
                    $( $cfield: Some(<$cty>::default()), )*
                }
            }

            $(
                #[doc = concat!("Sets `", stringify!($sfield), "`.")]
                pub fn $sfield(mut self, value: bool) -> Self {
                    self.$sfield = Some(value);
                    self
                }
            )*
            $(
                #[doc = concat!("Sets `", stringify!($cfield), "`.")]
                pub fn $cfield(mut self, value: $cty) -> Self {
                    self.$cfield = Some(value);
                    self
                }
            )*

            /// The conventions set, as a theme's `(name, value)` pairs, in
            /// the fields' order; none for a field left `None`.
            pub fn to_tokens(&self) -> Vec<(&'static str, &'static str)> {
                let mut out = Vec::new();
                $(
                    if let Some(v) = self.$sfield {
                        out.push(($stoken.name(), TokenValue::token_value(v)));
                    }
                )*
                $(
                    if let Some(v) = self.$cfield {
                        out.push((<$cty as HostConvention>::TOKEN, TokenValue::token_value(v)));
                    }
                )*
                out
            }

            /// Every host convention, switches first: what the generated
            /// tables of `docs/tokens.md` and `docs/host-conventions.json`
            /// are made from. Not public API.
            #[doc(hidden)]
            pub fn decls() -> Vec<HostConventionDecl> {
                vec![
                    $(
                        HostConventionDecl {
                            token: $stoken.name(),
                            kind: HostKind::Switch,
                            enum_name: None,
                            values: &[
                                HostValue { value: 0, name: "Off", doc: $off },
                                HostValue { value: 1, name: "On", doc: $on },
                            ],
                            default: $sdefault as u8,
                            read_by: &[$($sby),*],
                        },
                    )*
                    $(
                        HostConventionDecl {
                            token: <$cty as HostConvention>::TOKEN,
                            kind: HostKind::Choice,
                            enum_name: Some(stringify!($cty)),
                            values: <$cty as HostConvention>::VALUES,
                            default: <$cty>::default()
                                .to_token_value()
                                .parse()
                                .unwrap_or_default(),
                            read_by: &[$($cby),*],
                        },
                    )*
                ]
            }
        }
    };
}

host_conventions! {
    switches {
        /// `menu-item-icon-visible`: whether a menu row leads with its icon
        /// (default `true`).
        menu_item_icon_visible = true => MENU_ITEM_ICON_VISIBLE,
            read by ["DropdownMenu", "ContextMenu"],
            off "No leading icon, leading element or `inset` blank in a menu row",
            on "A menu row's leading icon, leading element and `inset` blank";
        /// `menu-group-separator-visible`: whether a line divides a menu's
        /// groups (default `true`).
        menu_group_separator_visible = true => MENU_GROUP_SEPARATOR_VISIBLE,
            read by ["DropdownMenu", "ContextMenu", "Command"],
            off "No line, and no space, between a menu's groups",
            on "A line between a menu's groups";
        /// `menu-shortcut-visible`: whether a menu row shows its keyboard
        /// shortcut (default `true`).
        menu_shortcut_visible = true => MENU_SHORTCUT_VISIBLE,
            read by ["DropdownMenu", "ContextMenu", "Command"],
            off "No keyboard shortcut at a row's end",
            on "A row's keyboard shortcut at its end";
        /// `link-cursor`: whether the pointer over a link is the pointing hand
        /// (default `true`), else the arrow.
        link_cursor = true => LINK_CURSOR,
            read by ["Button", "BreadcrumbLink"],
            off "The arrow over a link",
            on "The pointing hand over a link";
        /// `link-hover-underline`: whether a link underlines under the pointer
        /// (default `true`).
        link_hover_underline = true => LINK_HOVER_UNDERLINE,
            read by ["Button"],
            off "No underline on a link under the pointer",
            on "A link underlines under the pointer";
        /// `accordion-trigger-hover-underline`: whether an accordion's title
        /// underlines under the pointer (default `true`).
        accordion_trigger_hover_underline = true => ACCORDION_TRIGGER_HOVER_UNDERLINE,
            read by ["AccordionTrigger"],
            off "No underline on an accordion's title under the pointer",
            on "An accordion's title underlines under the pointer";
        /// `dialog-close-button-visible`: whether a dialog shows its "×"
        /// (default `true`); `showCloseButton={false}` takes it away.
        dialog_close_button_visible = true => DIALOG_CLOSE_BUTTON_VISIBLE,
            read by ["DialogContent"],
            off "No \"×\", whatever `showCloseButton` says",
            on "The \"×\" at the top right";
        /// `sheet-close-button-visible`: whether a sheet shows its "×"
        /// (default `true`); `showCloseButton={false}` takes it away.
        sheet_close_button_visible = true => SHEET_CLOSE_BUTTON_VISIBLE,
            read by ["SheetContent"],
            off "No \"×\", whatever `showCloseButton` says",
            on "The \"×\" at the top right";
        /// `table-row-stripe-visible`: whether every other body row of a
        /// table is filled (default `false`).
        table_row_stripe_visible = false => TABLE_ROW_STRIPE_VISIBLE,
            read by ["TableRow", "DataTable"],
            off "No row filled; lines divide the rows",
            on "Every other body row filled with `table-row-stripe`";
        /// `input-clear-button-visible`: whether an input whose `cleanable`
        /// is left out has a button that clears its text (default `false`).
        input_clear_button_visible = false => INPUT_CLEAR_BUTTON_VISIBLE,
            read by ["Input"],
            off "No clear button (when `cleanable` is left out)",
            on "A button at the field's end that clears its text, while it holds some";
        /// `menu-sheet-header-visible`: whether a list's sheet starts with
        /// a header row, its title and (as `menu-sheet-close-button-visible`
        /// says) a "×" (default `false`).
        menu_sheet_header_visible = false => MENU_SHEET_HEADER_VISIBLE,
            read by ["DatePicker"],
            off "No header row in a list's sheet",
            on "A header row at the top of a list's sheet: its title, and the \"×\" if shown";
        /// `menu-sheet-close-button-visible`: whether a list's sheet's header
        /// shows a "×" (default `false`); needs `menu-sheet-header-visible`.
        menu_sheet_close_button_visible = false => MENU_SHEET_CLOSE_BUTTON_VISIBLE,
            read by ["DatePicker"],
            off "No \"×\" in a list's sheet's header",
            on "A \"×\" at the end of a list's sheet's header, closing it without a choice";
        /// `menu-sheet-grabber-visible`: whether a list's sheet shows a
        /// grabber at its top (default `false`).
        menu_sheet_grabber_visible = false => MENU_SHEET_GRABBER_VISIBLE,
            read by ["DatePicker"],
            off "No grabber on a list's sheet",
            on "A grabber at the top of a list's sheet";
    }
    choices {
        /// `dialog-header-align`: how a dialog's title and description
        /// align.
        dialog_header_align: DialogHeaderAlign,
            read by ["DialogHeader", "AlertDialogHeader"];
        /// `dialog-footer-layout`: how a dialog's buttons are laid out.
        dialog_footer_layout: DialogFooterLayout,
            read by ["DialogFooter", "AlertDialogFooter"];
        /// `dialog-footer-order`: the order of a dialog's buttons.
        dialog_footer_order: DialogFooterOrder,
            read by ["DialogFooter", "AlertDialogFooter"];
        /// `dialog-presentation`: how a centered dialog is presented.
        dialog_presentation: DialogPresentation,
            read by ["DialogContent", "AlertDialogContent"];
        /// `sheet-footer-layout`: how a `SheetFooter` lays out its buttons,
        /// and a dialog's footer presented as a bottom sheet.
        sheet_footer_layout: SheetFooterLayout,
            read by ["SheetFooter", "DialogFooter", "AlertDialogFooter"];
        /// `toast-placement`: where a `Toaster` puts its stack.
        toast_placement: ToastPlacement,
            read by ["Toaster"];
        /// `toast-close-button-visible`: whether a toast shows its "×";
        /// its or its `Toaster`'s `closeButton={false}` takes it away.
        toast_close_button_visible: ToastCloseButton,
            read by ["Toaster"];
        /// `toast-motion`: how toasts come and go.
        toast_motion: ToastEntrance,
            read by ["Toaster"];
        /// `menu-item-icon-side`: which side of a menu row its `icon` is on.
        menu_item_icon_side: MenuItemIconSide,
            read by ["DropdownMenu", "ContextMenu"];
        /// `menu-item-check-side`: which side of a row its check is on.
        menu_item_check_side: MenuItemCheckSide,
            read by ["DropdownMenu", "ContextMenu", "Select", "Combobox", "Command"];
        /// `menu-presentation`: how a menu presents itself.
        menu_presentation: MenuPresentation,
            read by ["DropdownMenu", "ContextMenu"];
        /// `menu-list-presentation`: how a list of values (a `Select`'s,
        /// a `Combobox`'s, a `DatePicker`'s calendar) presents itself.
        list_presentation: ListPresentation,
            read by ["Select", "Combobox", "DatePicker"];
        /// `select-cover`: where a `Select`'s list opens when `cover` is
        /// left out.
        select_cover: SelectCover,
            read by ["Select"];
        /// `select-trigger-icon`: the icon at a `Select` trigger's end.
        select_trigger_icon: SelectTriggerIcon,
            read by ["Select"];
        /// `date-picker-icon-side`: which side of a `DatePicker`'s field
        /// its calendar icon is on.
        date_picker_icon_side: DatePickerIconSide,
            read by ["DatePicker"];
        /// `number-input-controls`: where a `NumberInput`'s buttons are
        /// when `controlsRight` is left out.
        number_input_controls: NumberInputControls,
            read by ["NumberInput"];
        /// `accordion-trigger-icon-side`: which side of an accordion's
        /// trigger its chevron is on.
        accordion_trigger_icon_side: AccordionTriggerIconSide,
            read by ["AccordionTrigger"];
        /// `tabs-list-overflow`: what a horizontal tab list does with the
        /// tabs its parent has no room for.
        tabs_list_overflow: TabsListOverflow,
            read by ["TabsList"];
        /// `radio-group-item-indicator`: what marks a radio group's checked
        /// item.
        radio_group_item_indicator: RadioGroupItemIndicator,
            read by ["RadioGroupItem"];
    }
}

impl HostConventions {
    /// The conventions set, as a `ThemeScope`'s tokens.
    pub fn scope_tokens(&self) -> ScopeTokens {
        self.to_tokens()
            .into_iter()
            .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, value))
    }
}
