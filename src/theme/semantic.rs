//! Semantic tokens: the base names (whose defaults are `nsh/base`'s
//! theme, the `neutral` palette), the colors this library adds, and the scales
//! the seeds derive.

use crate::{
    theme::seeds::{CONTROL_HEIGHT, CONTROL_HEIGHT_TOUCH, DURATION, RADIUS, TEXT_CONTROL},
    tokens,
};

tokens! {
    /// The app's background.
    BACKGROUND: Color = "background",
    /// Text and icons on `background`.
    FOREGROUND: Color = "foreground",
    /// Cards.
    CARD: Color = "card",
    /// Text on `card`.
    CARD_FOREGROUND: Color = "card-foreground",
    /// Popovers, menus, tooltips.
    POPOVER: Color = "popover",
    /// Text on `popover`.
    POPOVER_FOREGROUND: Color = "popover-foreground",
    /// The main action.
    PRIMARY: Color = "primary",
    /// Text on `primary`.
    PRIMARY_FOREGROUND: Color = "primary-foreground",
    /// Secondary actions.
    SECONDARY: Color = "secondary",
    /// Text on `secondary`.
    SECONDARY_FOREGROUND: Color = "secondary-foreground",
    /// Muted surfaces.
    MUTED: Color = "muted",
    /// Secondary text: hints, captions, placeholders.
    MUTED_FOREGROUND: Color = "muted-foreground",
    /// What is hovered or highlighted: menu items, ghost buttons.
    ACCENT: Color = "accent",
    /// Text on `accent`.
    ACCENT_FOREGROUND: Color = "accent-foreground",
    /// Destructive actions and errors.
    DESTRUCTIVE: Color = "destructive",
    /// Borders and dividers.
    BORDER: Color = "border",
    /// The borders of inputs (and outline buttons in the dark).
    INPUT: Color = "input",
    /// Focus rings.
    RING: Color = "ring",
    /// A chart's first series.
    CHART_1: Color = "chart-1",
    /// A chart's second series.
    CHART_2: Color = "chart-2",
    /// A chart's third series.
    CHART_3: Color = "chart-3",
    /// A chart's fourth series.
    CHART_4: Color = "chart-4",
    /// A chart's fifth series.
    CHART_5: Color = "chart-5",
    /// The sidebar.
    SIDEBAR: Color = "sidebar",
    /// Text on `sidebar`.
    SIDEBAR_FOREGROUND: Color = "sidebar-foreground",
    /// The sidebar's main action.
    SIDEBAR_PRIMARY: Color = "sidebar-primary",
    /// Text on `sidebar-primary`.
    SIDEBAR_PRIMARY_FOREGROUND: Color = "sidebar-primary-foreground",
    /// What is hovered in the sidebar.
    SIDEBAR_ACCENT: Color = "sidebar-accent",
    /// Text on `sidebar-accent`.
    SIDEBAR_ACCENT_FOREGROUND: Color = "sidebar-accent-foreground",
    /// The sidebar's borders.
    SIDEBAR_BORDER: Color = "sidebar-border",
    /// Focus rings in the sidebar.
    SIDEBAR_RING: Color = "sidebar-ring",

    /// Text on `destructive`: white.
    DESTRUCTIVE_FOREGROUND: Color = "destructive-foreground" => |t| t.css("oklch(1 0 0)"),
    /// Success: a confirmed result, a positive state.
    SUCCESS: Color = "success" => |t| t.light_dark(t.css("oklch(0.627 0.194 149.214)"), t.css("oklch(0.723 0.219 149.579)")),
    /// Text on `success`.
    SUCCESS_FOREGROUND: Color = "success-foreground" => |t| t.light_dark(t.css("oklch(0.985 0 0)"), t.css("oklch(0.266 0.065 152.934)")),
    /// Warning: something needs attention.
    WARNING: Color = "warning" => |t| t.light_dark(t.css("oklch(0.769 0.188 70.08)"), t.css("oklch(0.828 0.189 84.429)")),
    /// Text on `warning`.
    WARNING_FOREGROUND: Color = "warning-foreground" => |t| t.css("oklch(0.279 0.077 45.635)"),
    /// Information.
    INFO: Color = "info" => |t| t.light_dark(t.css("oklch(0.546 0.245 262.881)"), t.css("oklch(0.623 0.214 259.815)")),
    /// Text on `info`.
    INFO_FOREGROUND: Color = "info-foreground" => |t| t.css("oklch(0.985 0 0)"),
    /// The veil behind a modal (`bg-black/50`).
    OVERLAY: Color = "overlay" => |t| t.css("oklch(0 0 0 / 50%)"),
    /// The color of shadows; each shadow level scales its alpha.
    SHADOW: Color = "shadow" => |t| t.css("oklch(0 0 0)"),

    /// The smallest corners (a dialog's close button, Tailwind's
    /// `rounded-xs`): `radius` − 8, never below 0.
    RADIUS_XS: Length = "radius-xs" => |t| t.max(t.length(RADIUS) - 8.0, t.px(0.0)),
    /// Small corners (badges, checkboxes): `radius` − 4.
    RADIUS_SM: Length = "radius-sm" => |t| t.length(RADIUS) - 4.0,
    /// Controls' corners (buttons, inputs): `radius` − 2.
    RADIUS_MD: Length = "radius-md" => |t| t.length(RADIUS) - 2.0,
    /// Larger surfaces (popovers): `radius`.
    RADIUS_LG: Length = "radius-lg" => |t| t.length(RADIUS),
    /// Cards and dialogs: `radius` + 4.
    RADIUS_XL: Length = "radius-xl" => |t| t.length(RADIUS) + 4.0,

    /// Extra small controls with a pointer: `control-height` − 8.
    CONTROL_HEIGHT_XS: Length = "control-height-xs" => |t| t.length(CONTROL_HEIGHT) - 8.0,
    /// Small controls with a pointer: `control-height` − 4.
    CONTROL_HEIGHT_SM: Length = "control-height-sm" => |t| t.length(CONTROL_HEIGHT) - 4.0,
    /// Medium controls with a pointer: `control-height`.
    CONTROL_HEIGHT_MD: Length = "control-height-md" => |t| t.length(CONTROL_HEIGHT),
    /// Large controls with a pointer: `control-height` + 4.
    CONTROL_HEIGHT_LG: Length = "control-height-lg" => |t| t.length(CONTROL_HEIGHT) + 4.0,
    /// Extra small controls on touch screens: `control-height-touch` − 8.
    CONTROL_HEIGHT_TOUCH_XS: Length = "control-height-touch-xs" => |t| t.length(CONTROL_HEIGHT_TOUCH) - 8.0,
    /// Small controls on touch screens: `control-height-touch` − 4.
    CONTROL_HEIGHT_TOUCH_SM: Length = "control-height-touch-sm" => |t| t.length(CONTROL_HEIGHT_TOUCH) - 4.0,
    /// Medium controls on touch screens: `control-height-touch`.
    CONTROL_HEIGHT_TOUCH_MD: Length = "control-height-touch-md" => |t| t.length(CONTROL_HEIGHT_TOUCH),
    /// Large controls on touch screens: `control-height-touch` + 8.
    CONTROL_HEIGHT_TOUCH_LG: Length = "control-height-touch-lg" => |t| t.length(CONTROL_HEIGHT_TOUCH) + 8.0,
    /// The smallest target a finger gets: a smaller control takes presses
    /// this far around it, without looking bigger.
    TOUCH_TARGET: Length = "touch-target" => |t| t.px(44.0),

    /// Extra small controls' text: `text-control` − 2.
    TEXT_CONTROL_XS: Length = "text-control-xs" => |t| t.length(TEXT_CONTROL) - 2.0,
    /// Small controls' text: `text-control`.
    TEXT_CONTROL_SM: Length = "text-control-sm" => |t| t.length(TEXT_CONTROL),
    /// Medium controls' text: `text-control`.
    TEXT_CONTROL_MD: Length = "text-control-md" => |t| t.length(TEXT_CONTROL),
    /// Large controls' text: `text-control` + 2.
    TEXT_CONTROL_LG: Length = "text-control-lg" => |t| t.length(TEXT_CONTROL) + 2.0,
    /// Extra small controls' icons: `text-control` − 2 (12).
    ICON_SIZE_XS: Length = "icon-size-xs" => |t| t.length(TEXT_CONTROL) - 2.0,
    /// Small controls' icons: `text-control` (14).
    ICON_SIZE_SM: Length = "icon-size-sm" => |t| t.length(TEXT_CONTROL),
    /// Medium controls' icons: `text-control` + 2 (16, `size-4`).
    ICON_SIZE_MD: Length = "icon-size-md" => |t| t.length(TEXT_CONTROL) + 2.0,
    /// Large controls' icons: `text-control` + 2 (16: buttons keep `size-4` at
    /// every size but `xs`).
    ICON_SIZE_LG: Length = "icon-size-lg" => |t| t.length(TEXT_CONTROL) + 2.0,

    /// The smallest text, below Tailwind's scale: badges' counts, tiny
    /// figures.
    TEXT_2XS: Length = "text-2xs" => |t| t.px(10.0),
    /// `text-2xs`'s line height: its size × 7/5 (14).
    TEXT_2XS_LINE_HEIGHT: Length = "text-2xs--line-height" => |t| t.length(TEXT_2XS) * 7.0 / 5.0,
    /// Tailwind's `text-xs`.
    TEXT_XS: Length = "text-xs" => |t| t.px(12.0),
    /// `text-xs`'s line height, Tailwind's: its size × 4/3 (16).
    TEXT_XS_LINE_HEIGHT: Length = "text-xs--line-height" => |t| t.length(TEXT_XS) * 4.0 / 3.0,
    /// Tailwind's `text-sm`.
    TEXT_SM: Length = "text-sm" => |t| t.px(14.0),
    /// `text-sm`'s line height, Tailwind's: its size × 10/7 (20).
    TEXT_SM_LINE_HEIGHT: Length = "text-sm--line-height" => |t| t.length(TEXT_SM) * 10.0 / 7.0,
    /// Tailwind's `text-base`.
    TEXT_BASE: Length = "text-base" => |t| t.px(16.0),
    /// `text-base`'s line height, Tailwind's: its size × 3/2 (24).
    TEXT_BASE_LINE_HEIGHT: Length = "text-base--line-height" => |t| t.length(TEXT_BASE) * 3.0 / 2.0,
    /// Tailwind's `text-lg`.
    TEXT_LG: Length = "text-lg" => |t| t.px(18.0),
    /// `text-lg`'s line height, Tailwind's: its size × 14/9 (28).
    TEXT_LG_LINE_HEIGHT: Length = "text-lg--line-height" => |t| t.length(TEXT_LG) * 14.0 / 9.0,
    /// Tailwind's `text-xl`.
    TEXT_XL: Length = "text-xl" => |t| t.px(20.0),
    /// `text-xl`'s line height, Tailwind's: its size × 7/5 (28).
    TEXT_XL_LINE_HEIGHT: Length = "text-xl--line-height" => |t| t.length(TEXT_XL) * 7.0 / 5.0,
    /// Tailwind's `text-2xl`.
    TEXT_2XL: Length = "text-2xl" => |t| t.px(24.0),
    /// `text-2xl`'s line height, Tailwind's: its size × 4/3 (32).
    TEXT_2XL_LINE_HEIGHT: Length = "text-2xl--line-height" => |t| t.length(TEXT_2XL) * 4.0 / 3.0,
    /// Tailwind's `text-3xl`.
    TEXT_3XL: Length = "text-3xl" => |t| t.px(30.0),
    /// `text-3xl`'s line height, Tailwind's: its size × 6/5 (36).
    TEXT_3XL_LINE_HEIGHT: Length = "text-3xl--line-height" => |t| t.length(TEXT_3XL) * 6.0 / 5.0,
    /// Body text: `text-sm` (14).
    TEXT_BODY: Length = "text-body" => |t| t.length(TEXT_SM),
    /// Body text's line height: `text-sm`'s (20).
    TEXT_BODY_LINE_HEIGHT: Length = "text-body--line-height" => |t| t.length(TEXT_SM_LINE_HEIGHT),
    /// The body of a long read (an article, a post): `text-base` (16).
    TEXT_ARTICLE: Length = "text-article" => |t| t.length(TEXT_BASE),
    /// A long read's line height: its size × 7/4 (28), as Tailwind
    /// Typography's `prose`.
    TEXT_ARTICLE_LINE_HEIGHT: Length = "text-article--line-height" => |t| t.length(TEXT_ARTICLE) * 7.0 / 4.0,
    /// Medium weight: controls' labels.
    FONT_WEIGHT_MEDIUM: Number = "font-weight-medium" => |t| t.value(500.0),
    /// Semibold weight: titles.
    FONT_WEIGHT_SEMIBOLD: Number = "font-weight-semibold" => |t| t.value(600.0),

    /// Borders' width.
    BORDER_WIDTH: Length = "border-width" => |t| t.px(1.0),
    /// The focus ring's width (`ring-[3px]`).
    RING_WIDTH: Length = "ring-width" => |t| t.px(3.0),
    /// The focus ring's opacity over `ring` (`ring-ring/50`).
    RING_OPACITY: Number = "ring-opacity" => |t| t.value(0.5),
    /// The ring of a focused control whose value the app rejects:
    /// `destructive` at 20 % (40 % in the dark).
    RING_INVALID: Color = "ring-invalid" => |t| t.light_dark(t.color(DESTRUCTIVE).opacity(0.2), t.color(DESTRUCTIVE).opacity(0.4)),
    /// A disabled control's opacity.
    OPACITY_DISABLED: Number = "opacity-disabled" => |t| t.value(0.5),
    /// How far a control (a button, a toggle) sinks while pressed, as a
    /// scale: 1 draws no sink. None with reduced motion.
    SCALE_ACTIVE: Number = "scale-active" => |t| t.value(0.97),
    /// How far a small control (a checkbox, a radio, a tab's close button,
    /// whatever its `size`) sinks while pressed: `scale-active`'s sink ×
    /// 10/3 (0.9), so 1 there turns it off too. Kept between 0.8 and 1: a
    /// deeper `scale-active` would shrink a small control to half its size,
    /// and one above 1 (a press that grows) leaves small controls still; a
    /// theme sets this token itself for either.
    SCALE_ACTIVE_SM: Number = "scale-active-sm" => |t| t.min(t.max(t.value(1.0) - (t.value(1.0) - t.number(SCALE_ACTIVE)) / 0.3, t.value(0.8)), t.value(1.0)),

    /// Whether a link takes the pointing hand under the pointer (1) or the
    /// arrow (0): `Button`'s `link` variant, a `BreadcrumbLink`. The hand by
    /// default; a host whose links keep the arrow turns it off. Touch screens
    /// have no pointer.
    LINK_CURSOR: Number = "link-cursor" => |t| t.value(1.0),
    /// Whether a link underlines under the pointer (1) or not (0): `Button`'s
    /// `link` variant. Underlined by default; a host whose links do not
    /// underline turns it off.
    LINK_HOVER_UNDERLINE: Number = "link-hover-underline" => |t| t.value(1.0),

    /// Quick transitions in milliseconds: `duration` × 2/3.
    DURATION_FAST: Number = "duration-fast" => |t| t.number(DURATION) * (2.0 / 3.0),
    /// Slow transitions in milliseconds: `duration` × 5/3.
    DURATION_SLOW: Number = "duration-slow" => |t| t.number(DURATION) * (5.0 / 3.0),
}
