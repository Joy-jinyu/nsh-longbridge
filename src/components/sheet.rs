//! `Sheet`: a panel that slides in from an edge of the window over a
//! dimmed page. It is `Dialog`'s modal root (the open state, the trigger,
//! `nsh/base`'s `Dialog` modal with its focus trap, Escape and back, the
//! title and description wiring, the toasts) with the sheet's own panel and
//! slide; the overlay and the "×" are `Dialog`'s. API:
//! `docs/components/sheet.md`.

use std::rc::Rc;

use nsh_base::OpenChangeReason;
use nsh_core::{
    element::{Style, StyleRefinement},
    prelude::*,
};

use super::{
    button::ButtonEvent,
    dialog::{
        CloseLook, CloseShown, DialogCloseProps, DialogContext, Motion, OpenState, RootEvent,
        RootProps, close_button, close_with, dialog_context, overlay_part, register_description,
        register_title, root_moving, share_width, takes_presses, wide,
    },
};
use crate::{
    foundation::{
        icon::provide_text_color,
        shadow,
        typography::{line_height, reset_inherited, semibold},
    },
    theme::host::host_choice,
    theme::{
        Theme,
        seeds::{DURATION, SPACING},
        semantic::{
            BACKGROUND, BORDER, BORDER_WIDTH, FOREGROUND, ICON_SIZE_MD, MUTED_FOREGROUND, OVERLAY,
            TEXT_BASE, TEXT_SM,
        },
        theme,
    },
    tokens,
};

tokens! {
    /// The panel's fill (`bg-background`).
    SHEET: Color = "sheet" => |t| t.color(BACKGROUND),
    /// The panel's text.
    SHEET_FOREGROUND: Color = "sheet-foreground" => |t| t.color(FOREGROUND),
    /// The panel's edge, on its side toward the page.
    SHEET_BORDER: Color = "sheet-border" => |t| t.color(BORDER),
    /// The overlay that dims the page behind it.
    SHEET_OVERLAY: Color = "sheet-overlay" => |t| t.color(OVERLAY),
    /// The panel's shadow level (4: `lg`).
    SHEET_SHADOW: Number = "sheet-shadow" => |t| t.value(4.0),
    /// A side panel's widest (`left`, `right`) from 640 wide
    /// (`sm:max-w-sm`); narrower, it is three quarters of the window.
    SHEET_MAX_WIDTH: Length = "sheet-max-width" => |t| t.length(SPACING) * 96.0,
    /// The gap between the panel's parts (`gap-4`).
    SHEET_GAP: Length = "sheet-gap" => |t| t.length(SPACING) * 4.0,
    /// The padding of a `SheetHeader` and a `SheetFooter` (`p-4`).
    SHEET_PADDING: Length = "sheet-padding" => |t| t.length(SPACING) * 4.0,
    /// The gap between a `SheetHeader`'s title and description (`gap-1.5`).
    SHEET_HEADER_GAP: Length = "sheet-header-gap" => |t| t.length(SPACING) * 1.5,
    /// The gap between a `SheetFooter`'s buttons (`gap-2`).
    SHEET_FOOTER_GAP: Length = "sheet-footer-gap" => |t| t.length(SPACING) * 2.0,
    /// The title's size: Tailwind's `text-base`.
    SHEET_TITLE_FONT_SIZE: Length = "sheet-title-font-size" => |t| t.length(TEXT_BASE),
    /// The description's size: Tailwind's `text-sm`.
    SHEET_DESCRIPTION_FONT_SIZE: Length = "sheet-description-font-size" => |t| t.length(TEXT_SM),
    /// The description's text.
    SHEET_DESCRIPTION_FOREGROUND: Color = "sheet-description-foreground" => |t| t.color(MUTED_FOREGROUND),
    /// How far the close button sits inside the panel's right edge (on the
    /// header's trailing edge, `sheet-padding`, by default) and from its
    /// top to the title's first line, on whose middle it is centered.
    SHEET_CLOSE_OFFSET: Length = "sheet-close-offset" => |t| t.length(SHEET_PADDING),
    /// The close button's opacity at rest (1 under the pointer or focused).
    SHEET_CLOSE_OPACITY: Number = "sheet-close-opacity" => |t| t.value(0.7),
    /// How long the overlay and the panel take to come and go, in
    /// milliseconds.
    SHEET_DURATION: Number = "sheet-duration" => |t| t.number(DURATION) * 2.0,
    /// Whether sheets slide in and out (1) or show and go in one frame (0).
    SHEET_ANIMATE: Number = "sheet-animate" => |t| t.value(1.0),
    /// Whether a `SheetContent` shows the "×" at its top right (1) or not (0),
    /// for a host whose sheets close with their own buttons, a swipe or the
    /// back gesture. A content's `showCloseButton`, `false`, takes it away.
    SHEET_CLOSE_BUTTON_VISIBLE: Number = "sheet-close-button-visible" => |t| t.value(1.0),
    /// The radius of the panel's corners away from the window's edge: a
    /// bottom panel's top corners, a top panel's bottom ones, a side
    /// panel's inner ones; all four of a floating one
    /// (`sheet-float-max-width`). 0: square, as at an edge.
    SHEET_RADIUS: Length = "sheet-radius" => |t| t.px(0.0),
    /// The close button's icon, which is the button's side.
    SHEET_CLOSE_ICON_SIZE: Length = "sheet-close-icon-size" => |t| t.length(ICON_SIZE_MD),
    /// The close button's icon color (at `sheet-close-opacity` at rest).
    SHEET_CLOSE_FOREGROUND: Color = "sheet-close-foreground" => |t| t.color(SHEET_FOREGROUND),
    /// The grabber's fill: the bar a bottom sheet the user can swipe
    /// closed shows at its top (`SheetContent`'s `grabber`).
    SHEET_GRABBER: Color = "sheet-grabber" => |t| t.color(BORDER),
    /// The grabber's width.
    SHEET_GRABBER_WIDTH: Length = "sheet-grabber-width" => |t| t.length(SPACING) * 9.0,
    /// The grabber's height; its ends are round (half of it).
    SHEET_GRABBER_HEIGHT: Length = "sheet-grabber-height" => |t| t.length(SPACING),
    /// How a `SheetFooter`'s buttons are laid out, with
    /// `dialog-footer-layout`'s values: 0 a column on a window narrower
    /// than 640 and a row at the end from 640, 1 a row at the end, 2 a row
    /// of buttons sharing the panel's width, 3 a column, the first on top.
    SHEET_FOOTER_LAYOUT: Number = "sheet-footer-layout" => |t| t.value(3.0),
    /// The widest a bottom panel is on a touch screen in a regular width
    /// (a tablet, an unfolded phone), where it floats: centered, its
    /// corners all `sheet-radius`, `sheet-float-gap` above the bottom safe
    /// area. 0: it does not float, as wide as the window at its bottom.
    SHEET_FLOAT_MAX_WIDTH: Length = "sheet-float-max-width" => |t| t.px(0.0),
    /// How far a floating bottom panel stands above the bottom safe area
    /// (or the software keyboard), and the least room it keeps from the
    /// window's sides and top.
    SHEET_FLOAT_GAP: Length = "sheet-float-gap" => |t| t.length(SPACING) * 4.0,
}

/// How a `SheetFooter`'s buttons are laid out: `sheet-footer-layout`'s
/// values, in their numbers' order, as `dialog-footer-layout`'s (public
/// API: never renumbered).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SheetFooterLayout {
    /// A column on a window narrower than 640, a row at the end from 640.
    Auto = 0,
    /// A row at the end.
    Row = 1,
    /// A row of buttons sharing the panel's width.
    Fill = 2,
    /// A column, each button as wide as the panel, the first on top.
    #[default]
    Column = 3,
}

host_choice!(SheetFooterLayout => SHEET_FOOTER_LAYOUT {
    Auto = 0: "A column on a window narrower than 640, a row at the end from 640",
    Row = 1: "A row at the end",
    Fill = 2: "A row of buttons sharing the panel's width",
    Column = 3: "A column, each button as wide as the panel, the first on top",
});

/// The layout `sheet-footer-layout` gives a bottom sheet's buttons, its
/// `Auto` resolved by the window's width (tracked): never `Auto`. A
/// `SheetFooter`'s, and a dialog's footer presented as a bottom sheet.
pub(crate) fn sheet_footer_layout(t: Theme) -> SheetFooterLayout {
    match SheetFooterLayout::of(t) {
        SheetFooterLayout::Auto if wide() => SheetFooterLayout::Row,
        SheetFooterLayout::Auto => SheetFooterLayout::Column,
        other => other,
    }
}

/// How far down a released swipe closes a bottom sheet, as a share of its
/// height, or how fast (points per second): `nsh/base`'s `Sheet`'s rule,
/// so a swipe closes the same sheets in both.
const SWIPE_SHARE: f32 = 0.3;
const SWIPE_VELOCITY: f32 = 800.0;

/// What a modal root gives its content for the swipe that closes it:
/// whether it may (`closeOnSwipe`), and the `onCancel` a closing swipe
/// reports before it asks to close. A `Sheet`'s; a `Dialog`'s and an
/// `AlertDialog`'s too (an alert's never swipes), so a content finds its
/// own root's, never one around it.
#[derive(Clone)]
pub(crate) struct SheetSwipe {
    pub(crate) enabled: Prop<bool>,
    pub(crate) cancel: Rc<dyn Fn()>,
}

/// The share of the window's width a side panel takes (`w-3/4`).
const SIDE_SHARE: f32 = 0.75;

/// The props of [`Sheet`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetProps {
    /// Open (controlled): the app owns the value and changes it in
    /// `onOpenChange`. Left out, the sheet keeps its own state.
    pub open: Prop<Option<bool>>,
    /// Open at first, while `open` is not set.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// What opens it (a `Button`, usually): pressing it asks to open the
    /// sheet. It is `expanded` while the sheet is open.
    pub trigger: Prop<Option<Slot>>,
    /// Escape and the Android back button close it (default true); either
    /// way `onCancel` hears them.
    #[prop(default = true)]
    pub close_on_escape: Prop<bool>,
    /// A press on the overlay closes it (default true); either way
    /// `onCancel` hears it.
    #[prop(default = true)]
    pub close_on_backdrop_press: Prop<bool>,
    /// A bottom sheet (`SheetContent`'s `side="bottom"`) follows a
    /// downward swipe and closes on release past 30% of its height or 800
    /// points per second (default false), reason `"swipe"`, after
    /// `onCancel`. On iOS a scroll inside it hands the same drag over at
    /// its top. `nsh/base`'s `Sheet`'s prop.
    #[prop(default)]
    pub close_on_swipe: Prop<bool>,
    /// Opening it gives the keyboard focus to its first control, on the
    /// desktops and the web (default true). False opens it with no control
    /// focused, until Tab moves the focus in. Closing still gives the focus
    /// back.
    #[prop(default = true)]
    pub auto_focus: Prop<bool>,
    /// Its name for screen readers, when it has no `SheetTitle` or the
    /// title should not be its name; else the title's text.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Toasts show above it while it is the topmost open modal (default
    /// true). False keeps them where they would be without it, under its
    /// overlay.
    #[prop(default = true)]
    pub toasts: Prop<bool>,
    /// Its content: usually one `SheetContent`, made on each opening.
    #[prop(lazy)]
    pub children: Prop<Children>,
}

/// The events of a [`Sheet`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SheetEvent {
    /// The user asks to open or close it, with why: the trigger
    /// (`"triggerPress"`), Escape, back or the "×" (`"cancel"`), the
    /// overlay (`"backdropPress"`), a `SheetClose` (`"select"`), a swipe
    /// down (`"swipe"`, with `closeOnSwipe`). Set `open` to follow it. Not
    /// when the app changes `open`.
    #[args(open, reason)]
    OpenChange(bool, OpenChangeReason),
    /// It is all there: refs inside it name their views, so focusing one
    /// here moves the keyboard focus into it.
    Open,
    /// It is all gone, after its exit (whoever closed it).
    Close,
    /// The user tried to close it without choosing (Escape, back, the
    /// overlay, the "×", a swipe that closes it), whether or not it closed.
    Cancel,
}

impl From<RootEvent> for SheetEvent {
    fn from(e: RootEvent) -> Self {
        match e {
            RootEvent::OpenChange(open, reason) => SheetEvent::OpenChange(open, reason),
            RootEvent::Open => SheetEvent::Open,
            RootEvent::Close => SheetEvent::Close,
            RootEvent::Cancel => SheetEvent::Cancel,
        }
    }
}

/// A panel that slides in from an edge of the window over a dimmed page:
/// navigation, filters, the details of a row. It keeps the keyboard focus
/// and screen readers inside it until it closes, then gives the focus
/// back. Escape, back, the overlay, the "×", a `SheetClose` and, at the
/// bottom with `closeOnSwipe`, a swipe down close it. Its trigger is a
/// slot; it draws nothing else in place.
#[component]
pub fn Sheet(props: SheetProps, cx: Scope<SheetEvent>) -> impl IntoElement {
    provide_context(SheetSwipe {
        enabled: props.close_on_swipe,
        cancel: Rc::new(move || cx.emit(SheetEvent::Cancel)),
    });
    root_moving(
        RootProps {
            open: props.open,
            default_open: props.default_open,
            trigger: props.trigger,
            close_on_escape: props.close_on_escape,
            close_on_backdrop_press: Some(props.close_on_backdrop_press),
            auto_focus: props.auto_focus,
            accessibility_label: props.accessibility_label,
            press_position: Prop::new(None),
            toasts: props.toasts,
            children: props.children,
        },
        false,
        Motion {
            animate: SHEET_ANIMATE,
            duration: SHEET_DURATION,
        },
        move |e| cx.emit(SheetEvent::from(e)),
    )
}

/// The props of [`SheetContent`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetContentProps {
    /// The edge of the window the panel is at and slides in from: `right`
    /// (the default), `left`, `top` or `bottom` (`nsh/base`'s `Sheet`'s
    /// name and type).
    #[prop(default = Placement::Right)]
    pub side: Prop<Placement>,
    /// `false`: no "×" button at the panel's top right; `true` (the
    /// default): as `sheet-close-button-visible` says (shown, by default).
    /// The host's convention decides whether panels have one; a content can
    /// take it away, never add it.
    #[prop(default = true)]
    pub show_close_button: Prop<bool>,
    /// A grabber at the panel's top, centered above the header (default
    /// false): a short bar (`sheet-grabber`) saying the panel can be
    /// swiped down. Drawn only where it can: at the bottom
    /// (`side="bottom"`) of a `Sheet` that `closeOnSwipe` lets the user
    /// swipe closed. Decorative: screen readers close the sheet with
    /// Escape, back or the "×". `nsh/base`'s `Sheet`'s prop.
    #[prop(default)]
    pub grabber: Prop<bool>,
    /// Tailwind classes of the panel, after its own look
    /// (`sm:max-w-[540px]`).
    pub class: Prop<Option<SharedString>>,
    /// The inline style of the panel, after its own look and classes.
    #[prop(default)]
    pub style: Prop<Style>,
    /// Tailwind classes of the overlay behind the panel.
    pub overlay_class: Prop<Option<SharedString>>,
    /// The inline style of the overlay.
    #[prop(default)]
    pub overlay_style: Prop<Style>,
    /// Tailwind classes of the "×" button.
    pub close_class: Prop<Option<SharedString>>,
    /// The inline style of the "×" button.
    #[prop(default)]
    pub close_style: Prop<Style>,
    /// The panel's content: `SheetHeader`, the body, `SheetFooter`.
    pub children: Prop<Children>,
}

/// A sheet's overlay and panel: put it in a `Sheet`, its parts in it.
/// Outside a `Sheet` it draws its panel in place (a preview of the look).
#[component]
pub fn SheetContent(props: SheetContentProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    provide_text_color();
    let t = theme();
    // A `SheetHeader` inside leaves the "×" its room.
    let asked = props.show_close_button;
    let shown = computed(move || asked.get() && t.number(SHEET_CLOSE_BUTTON_VISIBLE) != 0.0);
    provide_context(CloseShown(shown));
    let side = props.side;
    let close_parts = props_close(&props);
    let Some(d) = dialog_context() else {
        let no_grabber = computed(|| false);
        return panel(t, &props, false, no_grabber)
            .child(when(
                move || shown.get(),
                move || close(t, close_parts, side, false, no_grabber, None),
            ))
            .into_element();
    };
    let swipe = use_context::<SheetSwipe>();
    let may_swipe = swipe.as_ref().map(|s| s.enabled);
    let swipes = move || may_swipe.is_some_and(|p| p.get()) && side.get() == Placement::Bottom;
    let asked_grabber = props.grabber;
    let grabber = computed(move || asked_grabber.get() && swipes());
    // A sheet comes from its edge, not from the point pressed.
    d.pressed.replace(None);
    let dim = overlay_part(&d, props.overlay_class, props.overlay_style, move || {
        t.color(SHEET_OVERLAY)
    });
    let cancel = d.cancel.clone();
    let layer = overlay()
        .inset_0()
        .pointer_events(PointerEvents::BoxNone)
        .child(
            sliding(
                panel(t, &props, true, grabber),
                t,
                &d,
                side,
                swipe.map(|s| s.cancel),
                swipes,
                SHEET_MOTION,
            )
            .child(when(
                move || shown.get(),
                move || close(t, close_parts, side, true, grabber, Some(cancel.clone())),
            )),
        );
    d.in_modal(view().child(dim).child(layer).into_element())
}

/// A sheet's motion: `sheet-animate`, `sheet-duration`.
const SHEET_MOTION: Motion = Motion {
    animate: SHEET_ANIMATE,
    duration: SHEET_DURATION,
};

/// `panel`, in a modal at `side`'s edge, sliding in from beyond it as the
/// presence comes and back as it goes, and, while `swipes` (a bottom
/// panel whose root lets it), following a downward drag and closing on a
/// release past `nsh/base`'s threshold (`cancel`, then `"swipe"`); a drag
/// that does not close it goes back over `motion`'s duration. A
/// `SheetContent`'s panel, and a `DialogContent`'s or an
/// `AlertDialogContent`'s presented as a bottom sheet.
pub(crate) fn sliding(
    panel: View,
    t: Theme,
    d: &DialogContext,
    side: Prop<Placement>,
    cancel: Option<Rc<dyn Fn()>>,
    swipes: impl Fn() -> bool + Copy + 'static,
    motion: Motion,
) -> View {
    let (x, y, laid_out) = slide(d, side);
    let drag = Drag::new(t, d, cancel, motion);
    let y = y.add(&drag.follow());
    let (open, closing) = (d.open, d.presence.closing);
    panel
        .bind_translate_x(&x)
        .bind_translate_y(&y)
        .pointer_events(takes_presses(d.presence))
        .on_layout(move |frame: &Bounds<Points>| {
            drag.laid_out(frame.size.height);
            laid_out(frame.size)
        })
        .pan_values(None, Some(&drag.y))
        .pan_enabled(move || swipes() && open.get() && !closing.get())
        .pan_scroll_handoff(swipes)
        // As `nsh/base`'s `Sheet`: the keyboard would cover the panel the
        // finger is moving.
        .on_pan_start(move |_: &PanEvent| {
            drag.grab();
            dismiss_keyboard();
        })
        .on_pan_end(move |e: &PanEvent| drag.release(e, swipes()))
}

/// What a closing swipe calls: the `Sheet`'s `onCancel`, then the
/// dialog's close.
type SwipeClose = (Rc<dyn Fn()>, Rc<dyn Fn(OpenChangeReason)>);

/// A bottom sheet's swipe: how far the finger has pulled the panel down
/// (`y`, which the platform moves natively, with no engine work per
/// frame), the panel's height, and what closes it.
#[derive(Clone, Copy)]
struct Drag {
    t: Theme,
    y: AnimatedValue,
    height: AnimatedValue,
    laid: Stored<Points>,
    /// A drag moved it since it last came back to its place.
    moved: Stored<bool>,
    open: OpenState,
    /// The `Sheet`'s `onCancel` and the dialog's close.
    close: Stored<Option<SwipeClose>>,
    /// What a drag that does not close it goes back by.
    motion: Motion,
}

impl Drag {
    fn new(t: Theme, d: &DialogContext, cancel: Option<Rc<dyn Fn()>>, motion: Motion) -> Self {
        let drag = Self {
            t,
            y: animated_value(0.0),
            height: animated_value(1.0),
            laid: stored(Points(1.0)),
            moved: stored(false),
            open: d.open,
            close: stored(cancel.map(|cancel| (cancel, d.close.clone()))),
            motion,
        };
        // Opened again on its way out after a swipe closed it: back to its
        // place as it comes in.
        let open = d.open;
        effect(move || {
            if open.get() {
                untracked(|| drag.back());
            }
        });
        drag
    }

    /// The panel's translation down by the drag: what the finger pulled,
    /// never up past its place nor down past its own height.
    fn follow(self) -> AnimatedNode {
        self.y
            .div(&self.height)
            .interpolate(&[0.0, 1.0], &[0.0, 1.0])
            .mul(&self.height)
    }

    fn laid_out(self, height: Points) {
        let height = height.max(Points(1.0));
        if self.laid.replace(height) != height {
            self.height.set(height.0);
        }
    }

    fn grab(self) {
        self.moved.replace(true);
    }

    /// Back to its place over its motion's duration (`sheet-duration`; at
    /// once without motion), after a drag moved it.
    fn back(self) {
        if !self.moved.replace(false) {
            return;
        }
        let t = self.t;
        let motion = self.motion;
        if t.number(motion.animate) == 0.0 || reduce_motion() {
            self.y.set(0.0);
        } else {
            let _ = self
                .y
                .timing(0.0, t.number(motion.duration).max(0.0), Easing::EaseOut);
        }
    }

    /// The finger let go: past `nsh/base`'s threshold (a share of the
    /// height, or a flick), a closing swipe (`onCancel`, then a request to
    /// close with `"swipe"`); else, or while a controlled sheet's app keeps
    /// it open, back to its place.
    fn release(self, e: &PanEvent, swipes: bool) {
        let distance = e.value_y.unwrap_or(0.0).max(0.0);
        let far = distance >= self.laid.get().0 * SWIPE_SHARE || e.velocity_y >= SWIPE_VELOCITY;
        if swipes
            && self.open.get_untracked()
            && !e.cancelled
            && distance > 0.0
            && far
            && let Some((cancel, close)) = self.close.get()
        {
            cancel();
            close(OpenChangeReason::Swipe);
        }
        if self.open.get_untracked() {
            self.back();
        }
    }
}

/// The panel's translation as the presence's `fade` runs 0 → 1: from
/// beyond its edge (its own width or height away; the window's until it
/// is laid out) to its place, and back as it goes. Returns the x and y
/// translations and what takes the panel's laid-out size.
fn slide(
    d: &DialogContext,
    side: Prop<Placement>,
) -> (AnimatedNode, AnimatedNode, impl Fn(Size<Points>) + 'static) {
    let size = signal(untracked(window));
    let away_x = animated_value(0.0);
    let away_y = animated_value(0.0);
    let set = stored((f32::NAN, f32::NAN));
    let place = move |side: Placement, size: Size<Points>| {
        let (x, y) = away(side, size);
        let before = set.replace((x, y));
        if before.0 != x {
            away_x.set(x);
        }
        if before.1 != y {
            away_y.set(y);
        }
    };
    untracked(|| place(side.get(), size.get()));
    effect(move || {
        let (p, s) = (side.get(), size.get());
        untracked(|| place(p, s));
    });
    let remaining = d.presence.fade.interpolate(&[0.0, 1.0], &[1.0, 0.0]);
    (
        away_x.mul(&remaining),
        away_y.mul(&remaining),
        move |laid: Size<Points>| {
            if size.get_untracked() != laid {
                size.set(laid);
            }
        },
    )
}

/// The translation that puts a panel of `size` out of sight past
/// `side`'s edge.
fn away(side: Placement, size: Size<Points>) -> (f32, f32) {
    match side {
        Placement::Right => (size.width.0, 0.0),
        Placement::Left => (-size.width.0, 0.0),
        Placement::Top => (0.0, -size.height.0),
        Placement::Bottom => (0.0, size.height.0),
    }
}

/// Whether a panel at `side` touches the window's top edge.
fn touches_top(side: Placement) -> bool {
    side != Placement::Bottom
}

/// Whether a panel at `side` touches the window's right edge.
fn touches_right(side: Placement) -> bool {
    side != Placement::Left
}

/// How far a panel standing on the window's bottom edge sits above it while
/// the software keyboard is up: as far as the keyboard reaches past the
/// bottom safe area, which its height includes.
fn keyboard_lift() -> Points {
    (keyboard_height() - safe_area().bottom).max(Points::ZERO)
}

/// The panel's edge on its side toward the page (all round when it
/// `floating`) and, with a `sheet-radius`, its corners away from the
/// window's edge (all four floating). A `SheetContent`'s, a dialog's
/// presented as a bottom sheet.
pub(crate) fn edge_and_corners(
    s: StyleRefinement,
    t: Theme,
    side: Placement,
    floating: bool,
) -> StyleRefinement {
    let edge = t.length(BORDER_WIDTH);
    let s = match side {
        _ if floating => s.border(edge),
        Placement::Right => s.border_l(edge),
        Placement::Left => s.border_r(edge),
        Placement::Top => s.border_b(edge),
        Placement::Bottom => s.border_t(edge),
    };
    // Only a radius set: the default panel's style stays as it was.
    let radius = t.length(SHEET_RADIUS);
    if radius <= Points::ZERO {
        return s;
    }
    let r = Length::from(radius);
    match side {
        _ if floating => s.rounded(r),
        Placement::Right => s.rounded_l(r),
        Placement::Left => s.rounded_r(r),
        Placement::Top => s.rounded_b(r),
        Placement::Bottom => s.rounded_t(r),
    }
}

/// A modal panel's place at the window's bottom (tracked): standing on
/// its bottom edge, as wide as the window, padded by the safe area there
/// and above a software keyboard; or, `floating`, off the edges. A
/// `SheetContent`'s at `side="bottom"`, a dialog's presented as a bottom
/// sheet (which pads by its own padding past the same safe area).
pub(crate) fn at_bottom(s: StyleRefinement, t: Theme, floating: bool) -> StyleRefinement {
    // The keyboard's height takes in the bottom safe area, which the panel
    // pads by with or without it: it stands only as far as the keyboard
    // reaches past that area. It is no taller than the room it has, so its
    // header and "×" stay on the screen and its body scrolls.
    let safe = safe_area();
    let lift = keyboard_lift();
    let screen = window().height;
    if floating {
        // Off the window's edges: centered between the side safe areas
        // (which differ in landscape beside a notch), as wide as
        // `sheet-float-max-width` at most, `sheet-float-gap` above the
        // bottom safe area or the keyboard, whichever reaches higher, and
        // that far from the sides and the top safe area at least. No safe
        // area to pad by inside.
        let gap = t.length(SHEET_FLOAT_GAP);
        let width = window().width;
        let room = width - safe.left - safe.right - gap * 2.0;
        let w = t.length(SHEET_FLOAT_MAX_WIDTH).min(room).max(Points::ZERO);
        let bottom = keyboard_height().max(safe.bottom) + gap;
        return s
            .w(w)
            .left(safe.left + gap + ((room - w) / 2.0).max(Points::ZERO))
            .bottom(Length::from(bottom))
            .max_h((screen - safe.top - gap - bottom).max(Points::ZERO));
    }
    s.bottom(Length::from(lift))
        .left_0()
        .right_0()
        .max_h((screen - safe.top - lift).max(Points::ZERO))
        .pb(safe.bottom)
        .pl(safe.left)
        .pr(safe.right)
}

/// The panel: its look at its edge, then the app's classes and style.
/// `in_modal`: placed at the window's edge, padded by the safe area there
/// and ending above a software keyboard (at most the window's height less
/// the keyboard at the top or the bottom); else drawn in place.
fn panel(t: Theme, p: &SheetContentProps, in_modal: bool, grabber: Memo<bool>) -> View {
    let side = p.side;
    let (class, style) = (p.class, p.style);
    reset_inherited(view())
        .flex_col()
        .gap(move || t.length(SHEET_GAP))
        .border_color(move || t.color(SHEET_BORDER))
        .bg(move || t.color(SHEET))
        .text_color(move || t.color(SHEET_FOREGROUND))
        .text_size(move || t.length(TEXT_SM))
        .line_height(move || line_height(t.length(TEXT_SM)))
        .style_with(move |s| {
            s.shadow(shadow::box_shadows(
                t,
                shadow::level(t.number(SHEET_SHADOW)),
            ))
        })
        .style_with(move |s| {
            let floating = in_modal && floats(t, side.get());
            let s = if in_modal { s.absolute() } else { s.relative() };
            let vertical = matches!(side.get(), Placement::Left | Placement::Right);
            let s = if vertical {
                let max = t.length(SHEET_MAX_WIDTH);
                if in_modal {
                    let share = window().width * SIDE_SHARE;
                    let s = s.w(share);
                    if wide() { s.max_w(max) } else { s }
                } else {
                    s.w(max)
                }
            } else {
                s.w_full()
            };
            let s = edge_and_corners(s, t, side.get(), floating);
            if !in_modal {
                return s;
            }
            // At the window's edges: inside its safe area there, ending
            // above a software keyboard (see `at_bottom`).
            let safe = safe_area();
            let above = Length::from(keyboard_lift());
            match side.get() {
                Placement::Right => s
                    .top_0()
                    .bottom(above)
                    .right_0()
                    .pt(safe.top)
                    .pb(safe.bottom)
                    .pr(safe.right),
                Placement::Left => s
                    .top_0()
                    .bottom(above)
                    .left_0()
                    .pt(safe.top)
                    .pb(safe.bottom)
                    .pl(safe.left),
                Placement::Top => s
                    .top_0()
                    .left_0()
                    .right_0()
                    .max_h((window().height - keyboard_height()).max(Points::ZERO))
                    .pt(safe.top)
                    .pl(safe.left)
                    .pr(safe.right),
                Placement::Bottom => at_bottom(s, t, floating),
            }
        })
        // Standing on the keyboard already (but at the top), what the app
        // pads by `env(keyboard-inset-height)` in it reads 0: it is never
        // lifted twice.
        .when(in_modal, |v| {
            v.clears_keyboard(move || side.get() != Placement::Top)
        })
        .app_class(class)
        .inline_style(move || style.get())
        .child(when(move || grabber.get(), move || grabber_bar(t)))
        .child(p.children)
}

/// Whether a panel at `side` floats: at the bottom, with a
/// `sheet-float-max-width`, on a touch screen in a regular width (a
/// tablet, an unfolded phone). Tracked: a window resized across its size
/// class changes it.
pub(crate) fn floats(t: Theme, side: Placement) -> bool {
    side == Placement::Bottom
        && t.length(SHEET_FLOAT_MAX_WIDTH) > Points::ZERO
        && !is_desktop()
        && horizontal_size_class() == SizeClass::Regular
}

/// The grabber in a band as tall as `sheet-padding` at the panel's top,
/// taking the place of the panel's gap below it: so the header's padding,
/// not a gap more, separates it from the title.
fn grabber_bar(t: Theme) -> impl IntoElement {
    grabber_band(
        t,
        move || t.length(SHEET_PADDING),
        move || t.length(SHEET_GAP),
    )
}

/// The grabber (`sheet-grabber`, its width and height), centered in a band
/// `band` tall that takes the place of the panel's `gap` below it. A
/// `SheetContent`'s, a dialog's presented as a bottom sheet (whose band is
/// its top padding). Decorative: hidden from screen readers.
pub(crate) fn grabber_band(
    t: Theme,
    band: impl Fn() -> Points + 'static,
    gap: impl Fn() -> Points + 'static,
) -> View {
    let height = move || t.length(SHEET_GRABBER_HEIGHT);
    view()
        .flex_shrink_0()
        .h(band)
        .mb(move || Points::ZERO - gap())
        .items_center()
        .justify_center()
        .accessible(false)
        .accessibility_elements_hidden(true)
        .child(
            view()
                .w(move || t.length(SHEET_GRABBER_WIDTH))
                .h(height)
                .rounded(move || height() / 2.0)
                .bg(move || t.color(SHEET_GRABBER)),
        )
}

/// The "×"'s parts of a content's props.
#[derive(Clone, Copy)]
struct CloseParts {
    class: Prop<Option<SharedString>>,
    style: Prop<Style>,
}

fn props_close(p: &SheetContentProps) -> CloseParts {
    CloseParts {
        class: p.close_class,
        style: p.close_style,
    }
}

/// The "×" button: `Dialog`'s, its end on the header's trailing edge
/// (`sheet-close-offset`) and centered on the title's first line, inside
/// the safe area where the panel touches the window's edges (`in_modal`).
fn close(
    t: Theme,
    parts: CloseParts,
    side: Prop<Placement>,
    in_modal: bool,
    grabber: Memo<bool>,
    cancel: Option<Rc<dyn Fn()>>,
) -> impl IntoElement {
    let offset = move || t.length(SHEET_CLOSE_OFFSET);
    let title_line = move || line_height(t.length(SHEET_TITLE_FONT_SIZE));
    let size = move || t.length(SHEET_CLOSE_ICON_SIZE);
    let top = move || {
        let inset = if in_modal && touches_top(side.get()) {
            safe_area().top
        } else {
            Points::ZERO
        };
        // Below the grabber's band (which takes the panel's gap's place),
        // on the title's line still.
        let band = if grabber.get() {
            t.length(SHEET_PADDING)
        } else {
            Points::ZERO
        };
        offset() + (title_line() - size()) / 2.0 + inset + band
    };
    let right = move || {
        let floating = in_modal && floats(t, side.get());
        let inset = if in_modal && touches_right(side.get()) && !floating {
            safe_area().right
        } else {
            Points::ZERO
        };
        offset() + inset
    };
    close_button(
        t,
        CloseLook {
            class: parts.class,
            style: parts.style,
            top: Rc::new(top),
            right: Rc::new(right),
            size: Rc::new(size),
            color: Rc::new(move || t.color(SHEET_CLOSE_FOREGROUND)),
            opacity: Rc::new(move || t.number(SHEET_CLOSE_OPACITY)),
        },
        cancel,
    )
}

/// The props of [`SheetHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetHeaderProps {
    /// Its parts: a `SheetTitle` and a `SheetDescription`.
    pub children: Prop<Children>,
}

/// A padded column holding a sheet's title and description, start-aligned.
/// Beside the "×" its end leaves the button's room from the panel's edge
/// (`sheet-close-offset` and the button) and a gap (`spacing × 2`), so a
/// long title wraps before it rather than under it.
#[component]
pub fn SheetHeader(props: SheetHeaderProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let close = use_context::<CloseShown>().map(|c| c.0);
    // At its end: its padding, or as far in as the "×" reaches from the
    // panel's edge (`sheet-close-offset` and the button) and a gap.
    let end = move || {
        let padding = t.length(SHEET_PADDING);
        if close.is_some_and(|c| c.get()) {
            let reach = t.length(SHEET_CLOSE_OFFSET)
                + t.length(SHEET_CLOSE_ICON_SIZE)
                + t.length(SPACING) * 2.0;
            padding.max(reach)
        } else {
            padding
        }
    };
    view()
        .flex_col()
        .gap(move || t.length(SHEET_HEADER_GAP))
        .p(move || t.length(SHEET_PADDING))
        .pr(end)
        .text_left()
        .child(props.children)
}

/// The props of [`SheetTitle`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetTitleProps {
    /// The title: text.
    pub children: Prop<Children>,
}

/// A sheet's title: its name for screen readers, and a heading.
#[component]
pub fn SheetTitle(props: SheetTitleProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let node = register_title();
    let font_size = move || t.length(SHEET_TITLE_FONT_SIZE);
    text("")
        .element_ref(&node)
        .role(AccessibilityRole::Header)
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .font_weight(semibold(t))
        .text_color(move || t.color(SHEET_FOREGROUND))
        .child(props.children)
}

/// The props of [`SheetDescription`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetDescriptionProps {
    /// The description: text.
    pub children: Prop<Children>,
}

/// What a sheet is about, under its title: muted text, and the sheet's
/// description for screen readers.
#[component]
pub fn SheetDescription(props: SheetDescriptionProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let node = register_description();
    let font_size = move || t.length(SHEET_DESCRIPTION_FONT_SIZE);
    text("")
        .element_ref(&node)
        .text_size(font_size)
        .line_height(move || line_height(font_size()))
        .text_color(move || t.color(SHEET_DESCRIPTION_FOREGROUND))
        .child(props.children)
}

/// The props of [`SheetFooter`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct SheetFooterProps {
    /// Its buttons.
    pub children: Prop<Children>,
}

/// A padded column of a sheet's buttons at the panel's bottom
/// (`margin-top: auto`), each as wide as the panel less its padding, the
/// first on top; or a row, as `sheet-footer-layout` says.
#[component]
pub fn SheetFooter(props: SheetFooterProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let t = theme();
    let children = props.children;
    let gap = move || t.length(SHEET_FOOTER_GAP);
    let layout = computed(move || sheet_footer_layout(t));
    // What the buttons are placed in: made again only when sharing the
    // width starts or stops (not as a window's width turns a column into a
    // row), so a button keeps its focus.
    let fill = computed(move || layout.get() == SheetFooterLayout::Fill);
    view()
        .mt(auto())
        .gap(gap)
        .p(move || t.length(SHEET_PADDING))
        .style_with(move |s| match layout.get() {
            SheetFooterLayout::Row => s.flex_row().justify_end(),
            SheetFooterLayout::Fill => s.flex_row(),
            _ => s.flex_col(),
        })
        .child(dynamic(move || {
            if fill.get() {
                share_width(view().flex_row().flex_1().min_w(px(0.0)).gap(gap), children)
                    .into_element()
            } else {
                children.into_element()
            }
        }))
}

/// A `Button` (`outline` by default) that closes its sheet: a press asks
/// to close it (`reason` `"select"`), then reaches `onPress`. It takes
/// `DialogClose`'s props.
#[component]
pub fn SheetClose(props: DialogCloseProps, cx: Scope<ButtonEvent>) -> impl IntoElement {
    close_with(props, cx)
}
