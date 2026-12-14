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
    components::accordion::ACCORDION_TRIGGER_HOVER_UNDERLINE,
    foundation::menu::{
        MENU_GROUP_SEPARATOR_VISIBLE, MENU_ITEM_ICON_VISIBLE, MENU_SHORTCUT_VISIBLE,
    },
    theme::semantic::{LINK_CURSOR, LINK_HOVER_UNDERLINE},
};

/// A host convention that chooses among more than two values: an enum, one
/// variant a value. The variants' discriminants are the values' numbers,
/// written out (`TopLeft = 0`): they are public API, so a variant is never
/// renumbered or reordered, and a new one takes the next number. Where a
/// prop chooses the same thing (`Toaster`'s `placement`), the token's
/// numbers are that prop's enum in order.
pub trait HostConvention: Copy + Default + Sized + 'static {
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
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub struct HostConventions {
            $( $(#[$sdoc])* pub $sfield: Option<bool>, )*
            $( $(#[$cdoc])* pub $cfield: Option<$cty>, )*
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
            /// tables of `docs/tokens.md` are made from. Not public API.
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
    }
    choices {}
}

impl HostConventions {
    /// The conventions set, as a `ThemeScope`'s tokens.
    pub fn scope_tokens(&self) -> ScopeTokens {
        self.to_tokens()
            .into_iter()
            .fold(ScopeTokens::new(), |s, (name, value)| s.set(name, value))
    }
}
