# Dialog

Status: implemented (P2). A modal window over the app: a panel in the middle of the window over a dimmed
overlay, keeping the keyboard focus and screen readers inside it until it closes.

This spec also settles what every overlay of the library shares (the layers, stacking, dismissal, focus, the theme
scope, shadows, radii and motion): see "Overlays: what every layer shares" under "Built on". `AlertDialog`,
`Popover` and `Toast` refer to it, and so do the menus (`DropdownMenu`, `Select`).

## Usage

- A form or a decision that interrupts the current task and needs an answer before the user goes on: edit a
  profile, rename a file, configure an export, a short wizard step.
- Search terms: dialog, modal, modal window, popup window, lightbox.

## When not to use

| Need | Use instead |
|---|---|
| Confirm a destructive or irreversible action ("Delete 3 files?") | `AlertDialog`: no close by the overlay, the focus starts on Cancel |
| The platform's own alert (an `NSAlert`, a `UIAlertController`), with no look of this library | `nsh/base`'s `AlertDialog.show({ … })` |
| Content next to what opened it, that does not block the page | `Popover` |
| A panel sliding in from an edge of the window (navigation, filters, a row's details) | [`Sheet`](sheet.md) |
| A bottom sheet the user drags between heights (detents) | `nsh/base`'s `Sheet` (this library's `Drawer` comes later) |
| A message that needs no answer ("Saved") | `toast()` |
| A full page on a phone (settings, a compose screen) | `nsh/base`'s `NavStack` page, or `nsh/base`'s `Dialog` with `presentation="pageSheet"` |

## Built on

The modal layer is `nsh/base`'s `Dialog` (Rust `nsh_base::dialog()`, the core's `Modal`): a native layer over the
whole window (a transparent layer over the window on the desktops, Android and the web; a presented view controller
with a clear background on iOS), above every page and the surface's overlays. The library uses it as `nsh/base`'s
`Sheet` does: with no platform animation and no native closing, so the look, the motion and the closing are the
library's, while the behavior below stays NSH's.

| Provided by NSH (not rewritten here) | |
|---|---|
| Layer | The modal's native layer, above the window's content and the overlays shown there; a newer modal above an older one |
| Focus trap | The newest modal is the focus scope: Tab and Shift+Tab stay inside it, Return and Space press only stops inside it, the window's own keys give way to it |
| Focus return | When the modal goes, the keyboard focus goes back to where it was when it opened (the trigger, usually), on every platform |
| Escape and back | Escape, the Android back button and VoiceOver's escape gesture reach the modal's `onCancel` |
| Screen readers | Role `dialog` (`alertdialog` with `role`), named by its `label`, described by `accessibilityDescribedBy`; what is under it is out of reach |
| Inside | Overlays inside it (a `Popover`, a `Select`'s list, a `Tooltip`) show in the modal's root view, above it |
| Terminal | A modal in the terminal's look; this library's look does not apply |

What this library adds: the open state (controlled or not) and its events, the trigger, the overlay and the panel
with their look, the motion, the close button, the closing on Escape and on the overlay, the title and description
wired to the modal's name and description, the layout parts.

### Structure

```
Dialog                        root: the open state, a view holding the trigger (as `nsh/base`'s `Popover`), the children while open
├─ trigger                    the app's element (a slot): pressing it opens the dialog
└─ DialogContent              made while open or closing
   └─ modal (nsh/base Dialog) made by the content; animation none, closeOnEscape false, closeOnSwipe false
      ├─ overlay              inset 0, `dialog-overlay` fill; presses: a close attempt ("backdropPress")
      ├─ layer                inset 0, centered, pointer-events box-none, bottom padded by the software keyboard
      │  └─ panel             the dialog's box: DialogHeader, content, DialogFooter, the close button; no taller than the window's room
      │     └─ close          the "×" button at the top right (`showCloseButton`)
      └─ toasts               the toast stack, while this is the topmost library dialog (toast.md, "Above dialogs")
```

The content makes the modal, not the root: children passed from TSX are made a commit after the place that holds
them, and NSH moves the focus to a dialog's first control in the commit its modal is made (see "Accessibility"). Made
with its content, the modal has that control from Rust and from TSX alike. The dialog opens (`onOpen`, an alert's
focus, its name read from its title) once its content is there.

`DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter` and `DialogClose` are parts the app places in
`DialogContent`, in its order. `DialogContent` (and `AlertDialogContent`) outside a dialog draws its panel in place,
without the overlay: a preview of the look (the gallery's scenes), its buttons closing nothing.

### Why the trigger is a slot

- **No `DialogTrigger`: a `trigger` slot on `Dialog`**, as `nsh/base`'s `Popover` and `Sheet` take theirs and this
  library's `Popover` does. NSH has no `asChild`: a `DialogTrigger` wrapping the app's `Button` would be a second
  pressable around the first, which takes the press. The slot's element gets the press listener and the
  accessibility state (`hasPopup`, `expanded`) as `nsh/base`'s `Popover` gives its trigger. A library `Button`
  there takes the press itself; the dialog gives it its toggle through `foundation::trigger` (NSH gaps 7). A dialog
  opened by the app (`open`) needs no trigger.
- **No `DialogPortal`, no `DialogOverlay` component**: the modal is the portal, and the overlay is a part of
  `DialogContent` (`overlayClass` / `overlayStyle`): the overlay belongs to the panel it sits behind.
- **`DialogClose` is a `Button`** that closes the dialog, rather than a wrapper around one: it takes `Button`'s props,
  `variant="outline"` by default.

Coming from a part-based API:

| Part-based | This library |
|---|---|
| `<Dialog><DialogTrigger asChild><Button>Open</Button></DialogTrigger><DialogContent>…</DialogContent></Dialog>` | `<Dialog trigger={<Button>Open</Button>}><DialogContent>…</DialogContent></Dialog>` |
| `<DialogClose asChild><Button variant="outline">Cancel</Button></DialogClose>` | `<DialogClose>Cancel</DialogClose>` (a `Button`, `outline` by default) |
| `<DialogContent showCloseButton={false}>`, `DialogHeader`, `DialogTitle`, `DialogDescription`, `DialogFooter` | The same |
| `DialogOverlay`, `DialogPortal` | `DialogContent`'s `overlayClass` / `overlayStyle`; no portal |
| `onOpenChange={(open) => …}` | `onOpenChange={({ open, reason }) => …}` (NSH's event shape) |
| `<DialogContent onOpenAutoFocus={(e) => e.preventDefault()}>` | `<Dialog autoFocus={false}>` (`nsh/base`'s prop, on the root; Decisions 12) |

A child component cannot fill its parent's slot in NSH, so the trigger is a prop, not a `DialogTrigger` child.

**The trigger shows that it is open.** While the dialog is open the trigger has `accessibilityState.expanded` (as
`nsh/base`'s `Popover` and `Menu` set on theirs), which screen readers announce and NSH's `expanded` styles follow
(`aria-expanded:` in classes, `.expanded_style(..)` in Rust). The library's `Button` keeps its hover fill while
expanded (button.md, "States"), so a `Button` trigger stays lit while its dialog, popover or menu is open. An app's
own trigger styles `aria-expanded:` itself.

### Overlays: what every layer shares

Every overlay of the library (`Dialog`, `AlertDialog`, `Sheet`, `Popover`, `Toast`, and the menus `DropdownMenu` and
`Select`, specified by their own group) follows these rules. `docs/conventions.md`'s "Overlays" section is the short
form; this is the full one.

**Two kinds of layers.**

| | Modal layer | Popup layer |
|---|---|---|
| Who | `Dialog`, `AlertDialog`, `CommandDialog`, `Sheet` (later `Drawer`) | `Popover`, `DropdownMenu`, `Select`'s list, `Tooltip`, `ContextMenu`, `Combobox`, `HoverCard` |
| NSH element | `nsh/base`'s `Dialog` (the core's `Modal`), with the library's own motion and closing, as `nsh/base`'s `Sheet` | The core's overlay, through the `nsh/base` component (`Popover`, `Menu`, `Select`, `Tooltip`), whose presence (`popupStartingClass` / `popupEndingClass`) runs the motion |
| Blocks the page | Yes: the overlay dims it and takes its presses; focus and screen readers stay inside | No: Tab goes on past it (its content follows its trigger in the Tab order); on the desktops a press outside closes it and goes on to what is under the pointer |
| Surface | `dialog` fill (`background`), `border`, `radius-lg`, shadow 4 (`lg`) | `popover` fill, `border`, `radius-md`, shadow 3 (`md`); owned by `Popover`'s tokens (see [popover.md](popover.md)) |
| Motion | Overlay fades; panel fades and zooms from 95%, out of the point pressed when a pointer opened it; `dialog-duration` (200). A `Sheet`'s panel slides in from its edge over `sheet-duration` (300) | Fades and zooms from 95%, slides 8 from the trigger's side; `duration` (150). A `Tooltip` fades and zooms from its center, without a slide (tooltip.md "Motion") |

**Stacking**, bottom to top, each layer above the ones opened before it:

1. The page, and the popups opened on it (overlays of the surface's root view).
2. Each open modal, the newest on top (native layers).
3. The popups opened inside a modal (overlays of that modal's root view: a `Select` in a dialog shows above it).
4. Toasts: the `Toaster` draws its stack in the topmost open modal of this library, else on the page (see
   [toast.md](toast.md), "Built on"), so a toast is never under a dialog's overlay.

Within one root view NSH orders overlays by when they were shown (no z-index): a popup opened after the toasts
showed covers them. A tooltip shows above the popup it belongs to only if NSH puts it there: see "NSH gaps".

**Dismissal.** Each layer closes on its own, the topmost first:

- Escape and the Android back button go to the topmost layer listening (NSH routes them so): Escape in a `Select`
  inside a dialog closes the list, a second Escape the dialog. Each layer has `closeOnEscape` (default true) and
  reports every attempt in `onCancel`, closed or not, while it is open: an Escape pressed again during its exit is
  not another attempt. With the focus in one of the library's text fields (`Input`, `Textarea`, a `Combobox`'s
  field with its list closed) one Escape closes the modal too, where NSH's own order leaves the field first
  (Decisions 14). An input method composing keeps Escape, and a field that takes Escape itself (a `Command`'s:
  its query first) keeps it.
- A press outside: a popup closes (`closeOnPressOutside`), on the desktops letting the press go on, on touch
  screens taking it (`nsh/base`'s transparent backdrop). A modal's overlay press closes it (`closeOnBackdropPress`,
  default true; false and not a prop in `AlertDialog`). A popup closes as the pointer goes down outside it (the
  core's press outside); a modal's overlay only on a press, the pointer going down and coming up on the overlay
  (Decisions 13): a drag from the panel out onto the overlay, or from the overlay into the panel, closes nothing.
- The app closes any layer by its `open` prop at any time; its exit runs.
- Every request is reported once, as `onOpenChange({ open, reason })` with `nsh/base`'s `OpenChangeReason`
  (`"triggerPress"`, `"pressOutside"`, `"backdropPress"`, `"cancel"`, `"select"`, …), before the state changes; a
  controlled layer waits for the app's `open`. `onOpen` follows when it is all there (refs inside it name their
  views, so `focus()` there works), `onClose` when it is all gone, after its exit.

**Focus.** A modal traps the focus (NSH's newest-modal focus scope) and gives it back as it goes (NSH). A popup does not
trap it: `nsh/base` gives it back to the trigger as the popup starts to go, except after a press outside (which put it
where it pressed). The library moves the focus in only where an alert needs it and NSH does not do it already:
`AlertDialog` focuses its `AlertDialogCancel` as it opens. Otherwise, the app focuses what it wants in `onOpen` (an
`Input`'s `autoFocus` also works), or opens a `Dialog` or an `AlertDialog` with no control focused
(`autoFocus={false}`).

**The theme scope.** An overlay's content is made by the component, under the component's place in the tree: its
reactive owner and context are those of where the app put the component, whatever native layer it is drawn in
(NSH's overlays and modals keep their parent's owner and context). So `theme()` in the content finds the
`ThemeScope` around the `Dialog` / `Popover` / trigger, and a dark scope gets a dark dialog. The `Toaster`'s stack,
drawn inside a modal, provides the `Toaster`'s own scope to its toasts (see [toast.md](toast.md)). Guarded by tests
(a scope around the trigger reaches the panel; a forced appearance reaches it).

**Text styles.** Overlays and modals keep their parent's inherited text styles (a popover in a bold label would be
bold). Each surface resets them as `Tooltip`'s bubble does (normal wrapping, regular weight, no underline, no case
change, no letter spacing) and sets its own size, line height and color.

**Shadows and radii.** Modal panels take shadow tier 4 (`lg`) and `radius-lg` (a `Sheet`'s, against the window's edges, no corners); popup surfaces tier 3 (`md`) and
`radius-md`; a toast tier 3 and `radius-lg`. Each is its component's
token (`dialog-shadow`, `popover-shadow`, `toast-shadow`), drawn by `foundation`'s `shadow()` as an inline style.

**Motion.** Entrances and exits use the transitions `foundation::motion` already has (`transition_all`'s easing,
`cubic-bezier(0.4, 0, 0.2, 1)`); a popup's over `duration` (150), a modal's over `dialog-duration` (200, `duration-200`:
a larger layer moves a little longer), a sheet's slide over `sheet-duration` (300). With reduced motion every overlay shows and goes at once (the conventions' rule;
`nsh/base`'s presence skips the states). Each component's `<component>-animate` token (1 / 0) turns its motion off, as
`tooltip-animate` does. A popup's transitions are of its look (opacity, scale, the slide, colors): its place, which
the core sets as the popup follows its trigger (a scroll, a resize), is not a style, so a popup moves with its trigger
at once rather than trailing it (NSH transitions no layout; on the web the popup's `left` / `top` are not among the
transitioned properties).

**Touch screens.** A layer keeps its form unless the platform's habit differs and `nsh/base` already does it: menus
and `Select`'s list become bottom sheets (`nsh/base`); a `Popover` stays anchored (`nsh/base`); a `Dialog` stays a
centered panel by default (iOS and Android alerts and dialogs are centered; a bottom-sheet form the user drags is a
different component, the later `Drawer`), and a host whose phone apps confirm in a bottom sheet docks it at the
window's bottom with `dialog-presentation` ("Presentation", Decisions 17); toasts span the width of a narrow window.

## API

### Components

| Component | TSX | Rust | Description |
|---|---|---|---|
| `Dialog` | `<Dialog>` | `dialog()` | The root: open state, trigger, the modal while open |
| `DialogContent` | `<DialogContent>` | `dialog_content()` | The overlay and the panel; its children are the panel's content |
| `DialogHeader` | `<DialogHeader>` | `dialog_header()` | A column holding the title and the description |
| `DialogTitle` | `<DialogTitle>` | `dialog_title()` | The title: the dialog's accessible name; a `header` |
| `DialogDescription` | `<DialogDescription>` | `dialog_description()` | What the dialog is about: its accessible description |
| `DialogFooter` | `<DialogFooter>` | `dialog_footer()` | The row of buttons at the bottom |
| `DialogClose` | `<DialogClose>` | `dialog_close()` | A `Button` that closes the dialog |

`nsh/base` also exports a `Dialog` (the bare modal) and Rust's `nsh_base::dialog()`; an app using both renames one
(`import { Dialog as BaseDialog } from "nsh/base"`), as the conventions say.

### `Dialog` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `open` | `open` | `boolean?` / `Prop<Option<bool>>` | uncontrolled | Open (controlled): the app owns it and changes it in `onOpenChange` |
| `defaultOpen` | `default_open` | `boolean` | `false` | Open at first, while `open` is not set |
| `trigger` | `trigger` | element (slot) | — | What opens it: pressing it requests `open: true` (`"triggerPress"`) |
| `closeOnEscape` | `close_on_escape` | `boolean` | `true` | Escape and back close it; either way `onCancel` hears them |
| `closeOnBackdropPress` | `close_on_backdrop_press` | `boolean` | `true` | A press on the overlay closes it; either way `onCancel` hears it |
| `closeOnSwipe` | `close_on_swipe` | `boolean` | `false` | Presented as a bottom sheet (`dialog-presentation`, "Presentation"), the panel follows a downward swipe and closes on release past 30% of its height or 800 points per second, reason `"swipe"`, after `onCancel`; on iOS a scroll inside it hands the same drag over at its top. A centered panel is never swiped. `nsh/base`'s `Sheet`'s prop, as `Sheet` takes it (Decisions 17) |
| `autoFocus` | `auto_focus` | `boolean` | `true` | Opening it gives the keyboard focus to its first control (desktops and the web, NSH's). `false` opens it with no control focused until Tab moves the focus in, for a confirmation that content the user does not control can open (a web page asking to open a link): a Return or Space the user was pressing confirms nothing. Closing still gives the focus back (Decisions 12) |
| `accessibilityLabel` | `accessibility_label` | `string?` | the title's text | The dialog's name for screen readers, when there is no `DialogTitle` or it should say something else |
| `pressPosition` | `press_position` | `Point?` / `Prop<Option<Point<Points>>>` | `null` | Where, in the window, a pointer pressed what opens it when that is not its trigger (a menu item, a button outside the slot, a command palette's row): the press's `pagePosition`. A centered panel the app opens with `open` grows out of it and goes back into it, as one its trigger's press opens; `null` (opened from the keyboard, by an assistive technology or by the app on its own) zooms from its center. Read as the panel is made; the trigger's own openings do not use it. See "Motion" and Decisions 15 |
| `toasts` | `toasts` | `boolean` | `true` | Toasts show above it while it is the topmost open dialog; `false` keeps them below it, under its overlay (a command palette whose field sits where the stack is; Decisions 11) |
| `children` | `.child(..)` | elements | — | Usually one `DialogContent`; made on each opening (lazy) |

No `class` / `style`: the root draws nothing. The trigger is the app's element and takes its own classes. A non-modal
mode is not offered: a non-modal panel is a `Popover`.

### `DialogContent` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `placement` | `placement` | `"center" \| "top" \| "fullScreen"` / `DialogPlacement` | `"center"` | Where the panel is: in the middle of the window, `dialog-top-offset` (96) below its top whatever the panel's height, or the whole window (no margin, corners, border or shadow; `dialog-max-width` is not used). See "Placement" |
| `showCloseButton` | `show_close_button` | `boolean` | `true` | `false`: no "×" button at the panel's top right; `true`: as `dialog-close-button-visible` says (shown, by default). It can take the "×" away, never add one the host leaves out (Decisions 16) |
| `grabber` | `grabber` | `boolean` | `false` | A grabber at the panel's top, centered in its top padding: a short bar (`sheet-grabber`) saying the panel can be swiped down. Drawn only where it can: presented as a bottom sheet, in a `Dialog` whose `closeOnSwipe` lets the user swipe it closed. Decorative: screen readers close the dialog with Escape, back or the "×". `nsh/base`'s `Sheet`'s prop, as `SheetContent` takes it (Decisions 17) |
| `class` / `style` | `class` / `style` | | | The panel, merged last |
| `overlayClass` / `overlayStyle` | `overlay_class` / `overlay_style` | | | The overlay behind the panel |
| `closeClass` / `closeStyle` | `close_class` / `close_style` | | | The "×" button |
| `children` | `.child(..)` | elements | — | The panel's content: header, body, footer |

`DialogContent` outside a `Dialog` renders its panel in place (no modal) and logs a warning in development builds,
as `CardAction` outside a `CardHeader`.

### Other parts' props

`DialogHeader`, `DialogTitle`, `DialogDescription` and `DialogFooter` take `children`, `class` and `style` (each part
is a component, so there are no `headerClass`-like props, as `Card`'s). String children of `DialogTitle` and
`DialogDescription` are wrapped in a text that takes their styles.

`DialogClose` takes `Button`'s props but `selected`, `expanded`, `role` and `hitSlop` (a close button is none of
those, and takes the automatic press area): `variant` (defaulting to `"outline"`), `size`, `iconOnly`, `icon`,
`iconEnd`, `loading`, `disabled`, `invalid`, `accessibilityLabel`, `accessibilityHint`, `labelClass` / `labelStyle`,
`iconClass` / `iconStyle` and `children`; and `Button`'s events: `onPress(e)` with the press's `PressEvent`
([button.md](button.md)), `onFocus` and `onBlur`. A press requests `open: false` with `reason` `"select"` (the app's
own button closed it), then calls the app's `onPress`.

### Events (`Dialog`)

| TSX | Rust (`DialogEvent`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }`: `"triggerPress"` (the trigger), `"cancel"` (Escape, back, the "×" button), `"backdropPress"` (the overlay), `"select"` (a `DialogClose`), `"swipe"` (a swipe down, presented as a bottom sheet with `closeOnSwipe`) | Every request of the user to open or close, before it applies; not the app's own `open` changes |
| `onOpen` | `Open` | — | It is all there, after its entrance started (the commit after its content was made: refs inside name their views) |
| `onClose` | `Close` | — | It is all gone, after its exit, whoever closed it |
| `onCancel` | `Cancel` | — | Each attempt to close it without choosing (Escape, back, the overlay, the "×" button, a swipe that closes it), whether or not `closeOnEscape` / `closeOnBackdropPress` let it close; none on its way out |

The "×" button is reported as `"cancel"`, as Escape: both close without an answer. These are `nsh/base`'s popups'
names and reasons; no reason is added.

### Rust

```rust
dialog()
    .open(move || Some(open.get()))
    .on_open_change(move |e: &DialogEvent| if let DialogEvent::OpenChange(next, _) = e { open.set(*next) })
    .trigger(button().variant(ButtonVariant::Outline).child("Edit profile"))
    .child(dialog_content().child(/* … */))
```

The builder setters follow the props; `trigger` takes any element, as `nsh/base`'s `popover().trigger(..)`.

## Variants and sizes

- No `variant`: one look.
- No `size`: the panel is as wide as `dialog-max-width` (512, `sm:max-w-lg`) and no wider than the window
  less `dialog-margin` on each side (`max-w-[calc(100%-2rem)]`). A wider or narrower dialog sets a width on
  `DialogContent` (`class="max-w-[640px]"`, `class="max-w-md"`).

### Look

| Part | Classes | Layout |
|---|---|---|
| overlay | `fixed inset-0 z-50 bg-black/50` | `inset-0`, fill `dialog-overlay` (`overlay`, black at 50%) |
| layer | `fixed top-[50%] left-[50%] translate-…` | `inset-0`, centered both ways, `pointer-events: box-none`; bottom padding the software keyboard's height (`keyboard_height()`) so the panel stays centered above a software keyboard |
| panel | `grid w-full max-w-[calc(100%-2rem)] gap-4 rounded-lg border bg-background p-6 shadow-lg sm:max-w-lg` | A column, gap `dialog-gap` (16), padding `dialog-padding` (24), width 100% of the layer up to `dialog-max-width` (512) with `dialog-margin` (16) kept on each side; no taller than the window's room (see "Long content"), what it holds past that cut at its edge (`overflow: hidden`); corners `dialog-radius` (`radius-lg`, 10); border `border-width` × `dialog-border`; fill `dialog`; text `dialog-foreground`, 14 (`text-sm`, see Decisions 4); shadow tier `dialog-shadow` (4) |
| close | `absolute top-4 right-4 rounded-xs opacity-70 transition-opacity hover:opacity-100 focus:ring-2 focus:ring-ring focus:ring-offset-2 … size-4` | An `nsh/base` `Button` with the `x` icon at `icon-size-md` (16), absolutely placed with its end `dialog-close-offset` (24, `dialog-padding`) inside the panel's right edge, on the content's trailing edge, and centered on the title's first line (`dialog-close-offset` + (`dialog-title-font-size` − 16) / 2 = 25 from the top: the title's line is its font size; Decisions 9); opacity `dialog-close-opacity` (0.7), 1 under the pointer, while focused and while held (sunk to `scale-active-sm`, 0.9, then: "States"); corners `radius-xs` (2, Tailwind's `rounded-xs`); focus ring: the library's (`ring-width` 3, `ring` at `ring-opacity`, outside), not a 2 + offset one; named "Close" (`labels`) |
| `DialogHeader` | `flex flex-col gap-2 text-center sm:text-left` | A column, gap `dialog-header-gap` (8); text centered while the window is narrower than 640 (Tailwind's `sm`), start-aligned from 640 (`dialog-header-align` 1 or 2: always start-aligned or centered); beside the "×" (`showCloseButton`) it leaves the button's 16 and `spacing × 2` (8) at its end, at both ends while centered |
| `DialogTitle` | `text-lg leading-none font-semibold` | Size `dialog-title-font-size` (`text-lg`, 18), line height 1 (18, `leading-none`), `font-weight-semibold` |
| `DialogDescription` | `text-sm text-muted-foreground` | Size `dialog-description-font-size` (`text-sm`, 14), line height from foundation (20), color `dialog-description-foreground` (`muted-foreground`) |
| `DialogFooter` | `flex flex-col-reverse gap-2 sm:flex-row sm:justify-end` | Narrower than 640: a column in reverse order (the first button at the bottom, each as wide as the panel), gap `dialog-footer-gap` (8); from 640: a row at the end. `dialog-footer-layout` 1, 2, 3: always a row at the end, a row of buttons sharing the width, a column; `dialog-footer-order` 1 reverses the order (Decisions 16) |

### Placement

| | Panel | Use |
|---|---|---|
| `placement="center"` (default) | Centered both ways, above a software keyboard | A question, a short form |
| `placement="top"` | Centered across, its top `dialog-top-offset` (96) below the window's top (its safe area) | A panel whose height changes while it is open (a command palette, a search with its results): centered, it would jump with each result; at the top, its top edge stays where it is and it grows down |
| `placement="fullScreen"` | The layer's whole box: no `dialog-margin`, no `dialog-max-width`, corners 0, no border, no shadow; its padding `dialog-padding` inside the window's safe area | An editor, a preview, a flow that needs the whole window. It is still a modal (Escape, back and the "×" close it); a page the user navigates to is `nsh/base`'s `NavStack` |

- It is read as the panel is laid out, so an app may switch it while the dialog is open (a panel that goes
  full screen on a narrow window: `placement={narrow() ? "fullScreen" : "center"}`); the entrance is chosen as the
  dialog opens.
- At the top, the panel's `class` / `style` still set its width and a smaller `max-h`; the dialog holds its height to
  the room below its top (see "Long content"). A software keyboard takes the layer's bottom, not the panel's top.
- Full screen, the overlay is covered, so `closeOnBackdropPress` has nothing to press; keep the "×"
  (`showCloseButton`) or a `DialogClose` on touch devices other than Android, which have no back button.

- `sm:` is the window's width, as NSH's Tailwind breakpoints are (NSH supports `sm:` in classes; the library reads
  the window's width in a binding with the same 640).

### Presentation

`dialog-presentation`, a host's convention (Rust `DialogPresentation`; [tokens.md](../tokens.md), "Host conventions"),
says how a centered panel (`placement="center"`, and every `AlertDialogContent`) is presented:

| Value | Name | Presented |
|---|---|---|
| 0 (default) | `Center` | The centered panel described above, on every device |
| 1 | `Sheet` | A bottom sheet, on every device |
| 2 | `Auto` | A bottom sheet on a touch screen in a compact width (a phone: iOS's horizontal size class, elsewhere a window narrower than 600); the centered panel on the desktops and on a touch screen in a regular width (a tablet, an unfolded phone) |

As a bottom sheet, the panel is the same dialog (the same modal, focus trap and return, Escape, back, overlay, parts and
events) laid out at the window's bottom edge, as [`Sheet`](sheet.md)'s `side="bottom"` panel, whose drawing it reuses:

| | Bottom sheet |
|---|---|
| Place | Its bottom on the window's bottom edge, as wide as the window (`dialog-max-width`, an alert's `alert-dialog-max-width-sm` and `dialog-margin` do not apply), standing on a software keyboard; no taller than the window below its top safe area (above the keyboard), what it holds past that cut at its edge, as "Long content" says. With `sheet-float-max-width`, on a touch screen in a regular width (only reached with `Sheet`), it floats as a floating `Sheet` does: centered, that wide at most, `sheet-float-gap` above the bottom safe area, its corners all rounded |
| Padding | `dialog-padding` on every side, beyond the safe area at the bottom, left and right (none to clear when floating) |
| Surface | The dialog's own tokens: fill `dialog`, text `dialog-foreground`, edge `dialog-border` (`border-width`, along its top only, all round when floating), shadow tier `dialog-shadow`, gap `dialog-gap`, overlay `dialog-overlay` |
| Corners | Its top corners `sheet-radius` (0, square, by default), the radius of the host's bottom sheets; its bottom ones square against the edge |
| Grabber | With `grabber`, in a `Dialog` that `closeOnSwipe` lets the user swipe closed: a `sheet-grabber-width` × `sheet-grabber-height` bar in `sheet-grabber`, centered in the panel's top padding; the header does not move |
| "×" | As on a centered panel, `dialog-close-offset` inside the content's edge, plus the right safe area |
| Header | `dialog-header-align` 0 start-aligns it at every width (as a `SheetHeader`); 1 and 2 as they say. An `AlertDialogContent` at size `sm` stays centered |
| Footer | Laid out as `sheet-footer-layout` says (by default 3: a column, each button as wide as the panel), the layout the host's bottom sheets give their buttons, in the dialog's order: written dismissing first, a column draws the confirming button on top, a row at its end; `dialog-footer-order` 1 reverses it. `dialog-footer-layout` is the centered panel's. An `AlertDialogContent` at size `sm` keeps its two equal columns |
| Motion | The panel slides up from below by its own height and back down, the overlay fading, over `dialog-duration` (`dialog-animate` 0: at once); no zoom, and no growth from the press (`pressPosition` is not used) |
| Swipe | With `closeOnSwipe` (`Dialog` only), as a bottom `Sheet`'s: it follows a downward drag, closes on release past 30% of its height or a flick (`onCancel`, then `"swipe"`), and otherwise goes back over `dialog-duration` |

- The form is chosen as the panel is made, on each opening: a window resized across its size class while the dialog is
  open keeps the form it opened in (changing it would make the panel's content again, losing the focus and what was
  typed). Within the bottom sheet, its place (docked or floating, the safe area, the keyboard) follows the window.
- `placement="top"` and `"fullScreen"` keep their layout whatever the token says: a command palette stays at the
  window's top, an editor fills it.
- `DialogContent` outside a `Dialog` (a preview) draws the bottom sheet's look in place when the token says so: as wide
  as its parent, its top corners rounded, its edge on top.
- Under the default (0) nothing of this applies: the panel, its styles and its motion are as before the token.

### Long content

The panel is never taller than the room the window leaves it, so its header, its "×" and its footer stay on the
screen on a short window, a phone held sideways or above a software keyboard:

| Placement | The panel's greatest height |
|---|---|
| `center` | The window above a software keyboard, less `dialog-margin` (16) beyond the safe area at the top and beyond the keyboard (else the bottom safe area) at the bottom, as the layer centers it there: twice the shorter of the two half-heights, so it stays centered |
| `top` | The window below `dialog-top-offset` (96, below the top safe area) and above the keyboard (else the bottom safe area), less `dialog-margin` at the bottom |
| `fullScreen` | The layer's whole box (it fills it) |

It follows the window, the keyboard and the safe area as they change. What the panel holds past that height is cut at
its edge (`overflow: hidden`, inside its corners) rather than drawn past it. A body that can be long is the app's
`Scroll` with `flex-auto` between the header and the footer: it shrinks to the room they leave and scrolls, while the
header and the footer, which do not shrink, stay where they are (as a [`Sheet`](sheet.md)'s long body). A control the
keyboard reaches in it (Tab, or `focus()`) scrolls into view: NSH brings a focused stop into view in the scroll views
around it. A panel with a `max-h-*` class keeps the smaller of the two, as its own class wins over the dialog's height
(the panel's own height, not a window's room, is then the app's to keep on the screen).

```tsx
<DialogContent>
  <DialogHeader>…</DialogHeader>
  <Scroll class="flex-auto" contentClass="gap-4">{/* a long form */}</Scroll>
  <DialogFooter>…</DialogFooter>
</DialogContent>
```

The dialog does not wrap its children in a scroll view itself: the header and the footer are the app's children
among the others, and only the app knows which of them is the body. Without a `Scroll` a body taller than the room is
cut at the panel's bottom, the footer with it.

### Motion

| | |
|---|---|
| Overlay | Opacity 0 → 1 / 1 → 0 over `dialog-duration` |
| Panel | Opacity 0 → 1 and scale 0.95 → 1, back on exit, over `dialog-duration` (200), from the panel's center |
| Panel, pressed open | Grows out of the point the pointer pressed on the trigger, or, opened by the app, out of its `pressPosition`: its center starts there at `dialog-from-press-scale` (0.2) and moves to its place as it grows to 1; on exit it goes back into that point |
| Panel, `placement="top"` | Fades and zooms from 95% in place, pressed open or not: it does not travel from the press to the top |
| Panel, `placement="fullScreen"` | Fades only: a panel that covers the window does not zoom (its edges would show the page for the length of the entrance) |
| Reduced motion | No motion: shown and gone at once |

One duration for both (150 for the overlay and 200 for the panel could not be told apart, and one value is simpler to
tune). The values are animated values (the core's `animated_value`, bound with `bind_opacity` / `bind_scale` as
`nsh/base`'s `Sheet` binds its own), so the motion runs on the platform's animation graph. Easing:
`foundation::motion`'s curve. Closing: the modal stays mounted (taking no presses: the overlay and the panel turn
`pointer-events: none`) until the exit's animation ends, then goes, and `onClose` follows. The keyboard focus stays in
the panel until then (NSH's modal keeps its focus scope while it is there), so the library's buttons in it
(`DialogClose`, the "×", `AlertDialogCancel`, `AlertDialogAction`) drop the keys' presses too on its way out, as
`nsh/base`'s popups take no keys on theirs: a Return pressed again during the exit does not reach `onPress` twice.
Escape and back are not reported again either. The app's own controls in the panel keep their keys. Opened again on its way out,
it animates back from where it is, and neither `onClose` nor `onOpen` fires. `dialog-animate: 0` turns the motion off.

**Growing from the press.** When a pointer (the mouse, a finger, a pen) presses the trigger open, the panel comes out
of the point it pressed, as a window grows out of what opened it, so the eye follows it from there. The dialog's own
view around the trigger slot hears the pointer go down on the trigger or inside it (`onTouch`, which desktops report
the mouse through, so a library `Button` there, which takes the press itself, counts too) and keeps where, in the
window, and when it comes up; the press that opens the dialog takes it if that pointer is still down (within a
second of going down) or came up a moment ago (250 ms: a pointer's press comes as it comes up). A pointer that went
down on the trigger and came up off it pressed nothing, so the keyboard's press after it, even within the second,
finds no point; the system taking the touch over (a scroll) forgets it. It listens around the slot, not on it: in the nsh
releases apps build with (0.7.0), a slot filled from TSX hears no touches until it is placed again, so the first press
would find no point. The panel then moves by that point less its place (the middle of the window above a
software keyboard, where the layer centers it) times `1 − fade`, before it is scaled, so its center runs straight from
the point to its place while it grows. Opened from the keyboard or by an assistive technology there is no point and it
zooms from 95% in place, as does every dialog with `dialog-from-press: 0`; opened by the app (`open`), it grows out of
`pressPosition` when the app gives one (below), else it zooms in place too. The point is taken as the panel is made:
it closes back into the same point, even if the window changed since.

**Opened from elsewhere.** The trigger slot hears only the presses on the trigger. A dialog the app opens with `open`
from somewhere else (a menu item, a toolbar button outside the slot, a command palette's row, a shortcut) has no
trigger press, and the library cannot tell which press, if any, made the opening. The app can: it gives the press's
`pagePosition` (its `PressEvent`'s, or a pointer it heard go down) as `pressPosition` with the `open` it sets, and
`null` when no pointer made the opening (a `PressEvent` with `pointerType: null`, a key, an assistive technology).
The panel takes it as it takes the trigger's point: as it is made, centered panels only (`placement="top"` and
`"fullScreen"` do not use it), off with `dialog-from-press: 0`, and it closes back into the same point. An opening by
the trigger uses the trigger's own point (none from the keyboard), never `pressPosition`, so a value the app left set
does not stand in for a keyboard press on the trigger; a request of the trigger that a controlled dialog's app
declines is forgotten once the app has answered. The point is in the window: a press in another dialog is in that
dialog's root view, which covers the window too.

## States

| State | Look |
|---|---|
| Entering / exiting | See "Motion" |
| Close button hover | Opacity 1 (pointer only) |
| Close button focus-visible | Opacity 1 and the focus ring |
| Close button pressed | Opacity 1, and it sinks to `scale-active-sm` (0.9, a small control's sink; none with reduced motion): a touch screen, with no hover to light it first, shows the press too |

The panel has no hover, focus or disabled state. The trigger is `expanded` while the dialog is open: a library
`Button` keeps its hover fill then (button.md, "States"), and screen readers hear it expanded.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Form | A centered panel, 512 wide at most | The same panel, as wide as the window less 16 on each side; header centered and footer stacked below 640 wide. With `dialog-presentation` 1, or 2 on a phone: a bottom sheet ("Presentation") |
| Close | Escape (from a text field in it too), the overlay, the "×", the app's buttons | Back (Android), the overlay, the "×", the app's buttons |
| "×" hit area | Its 16 square | `max(0, (touch-target − 16) / 2)` on each side (44 square); the look unchanged |
| Software keyboard | — | The panel stays centered in the room above it (`keyboard_height()`), no taller than that room less its margins ("Long content") |
| Swipe | — | None on a centered panel (it is not swiped away on either platform; `nsh/base`'s `Sheet` is). Presented as a bottom sheet with `closeOnSwipe`: a swipe down closes it |

The buttons in the footer take `control-height-touch-*` on touch screens by themselves.

## Accessibility

- The modal is a `dialog` for screen readers, named by `accessibilityLabel`, else by the text of its `DialogTitle`
  (read with `ElementRef::text_content` once the content is made, on each opening; see NSH gaps 1), and
  described by its `DialogDescription` (`accessibilityDescribedBy` on the modal, the description's element). The web
  links them with `aria-labelledby` / `aria-describedby`; see NSH gaps 1.
- `DialogTitle` has the `header` role (as `CardTitle`).
- A dialog without a title and without `accessibilityLabel` logs a warning in development builds: screen readers would
  have nothing to announce.
- The "×" button is a `button` named "Close" (`labels`: a new `Label::Close`, `"close"`).
- The focus is trapped and returned by NSH (see "Built on"). On the desktops and the web NSH also moves it in as the
  dialog opens, to the first enabled control inside in tree order (see NSH gaps 2), unless `autoFocus` is `false`:
  then no control has it until Tab.
- The overlay is hidden from screen readers (`accessible(false)`): it is decoration, not content.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:dialog -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `dialog` | color | `background` |  |
| `dialog-foreground` | color | `foreground` |  |
| `dialog-border` | color | `border` |  |
| `dialog-overlay` | color | `overlay` |  |
| `dialog-radius` | length | `radius-lg` | 10 |
| `dialog-shadow` | number | `4` | 4 |
| `dialog-padding` | length | `spacing × 6` | 24 |
| `dialog-gap` | length | `spacing × 4` | 16 |
| `dialog-margin` | length | `spacing × 4` | 16 |
| `dialog-max-width` | length | `spacing × 128` | 512 |
| `dialog-top-offset` | length | `spacing × 24` | 96 |
| `dialog-header-gap` | length | `spacing × 2` | 8 |
| `dialog-footer-gap` | length | `spacing × 2` | 8 |
| `dialog-title-font-size` | length | `text-lg` | 18 |
| `dialog-description-font-size` | length | `text-sm` | 14 |
| `dialog-description-foreground` | color | `muted-foreground` |  |
| `dialog-close-offset` | length | `dialog-padding` | 24 |
| `dialog-close-opacity` | number | `0.7` | 0.7 |
| `dialog-duration` | number | `duration × 4 / 3` | 200 |
| `dialog-animate` | number | `1` | 1 |
| `dialog-from-press` | number | `1` | 1 |
| `dialog-from-press-scale` | number | `0.2` | 0.2 |
| `dialog-close-button-visible` | number | `1` | 1 |
| `dialog-header-align` | number | `0` | 0 |
| `dialog-footer-layout` | number | `0` | 0 |
| `dialog-footer-order` | number | `0` | 0 |
| `dialog-presentation` | number | `0` | 0 |
<!-- /tokens -->
- `dialog` is not a semantic token, so the panel's fill is the component's (`background`, `bg-background`)
  and the text on it `dialog-foreground`. A dialog the color of cards sets `"dialog": "var(--card)"`.
- `dialog-overlay` is the semantic `overlay` (black at 50%, `bg-black/50`) unless a theme changes it for
  dialogs alone. `AlertDialog` uses the same tokens (it is drawn by the same parts).
- `dialog-title-font-size` and `dialog-description-font-size` default to the semantic `text-lg` and `text-sm`
  (Tailwind's fixed sizes): a title and body text, not a control's (tokens.md). A theme that changes `text-lg`
  changes dialog titles too.
- `dialog-duration` is a number of milliseconds derived from the `duration` seed (4/3 of 150), so a theme that
  slows everything slows dialogs too.
- `dialog-close-button-visible`, `dialog-header-align`, `dialog-footer-layout` and `dialog-footer-order` are a host's
  conventions (Decisions 16), numbers whose defaults are the look above; `AlertDialog` reads the last three too.
- `dialog-presentation` is a host's convention too (Decisions 17): 0 `Center` (the default, the look above), 1
  `Sheet`, 2 `Auto`; `AlertDialogContent` reads it too. Presented as a bottom sheet, the panel also reads `Sheet`'s
  `sheet-radius`, `sheet-grabber`, `sheet-grabber-width`, `sheet-grabber-height`, `sheet-footer-layout`,
  `sheet-float-max-width` and `sheet-float-gap` ("Presentation").
- Other tokens it reads: `border-width`, `radius-xs` (the semantic `max(radius − 8, 0)`, 2, Tailwind's
  `rounded-xs`; added with this component, see Decisions 5), `font-weight-semibold`, `icon-size-md`, `ring-width`,
  `ring`, `ring-opacity`, `touch-target`, `shadow`.

## Examples

TSX:

```tsx
import { signal, View } from "nsh";
import { Button, Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, Input, type InputRef, Label } from "nsh-longbridge";

const name = signal("Pedro Duarte");
const nameField = signal<InputRef>(); // read by the Label above it: kept in a signal

// Uncontrolled, opened by its trigger.
<Dialog trigger={<Button variant="outline">Edit profile</Button>}>
  <DialogContent class="max-w-md">
    <DialogHeader>
      <DialogTitle>Edit profile</DialogTitle>
      <DialogDescription>Make changes to your profile here. Click save when you're done.</DialogDescription>
    </DialogHeader>
    <View class="gap-3">
      <Label htmlFor={nameField()}>Name</Label>
      <Input ref={nameField} value={name()} onChange={({ value }) => name.set(value)} />
    </View>
    <DialogFooter>
      <DialogClose>Cancel</DialogClose>
      <Button onPress={save}>Save changes</Button>
    </DialogFooter>
  </DialogContent>
</Dialog>

// Controlled, opened by the app, the first field focused once it is there.
const open = signal(false);
<Dialog open={open()} onOpenChange={({ open: next }) => open.set(next)} onOpen={() => nameField()?.focus()}>
  <DialogContent showCloseButton={false}>…</DialogContent>
</Dialog>

// At the top: a panel whose height follows its results keeps its top where it is.
<Dialog trigger={<Button variant="outline">Search</Button>}>
  <DialogContent placement="top" showCloseButton={false} class="p-0">
    <Input placeholder="Search…" />
    {/* results */}
  </DialogContent>
</Dialog>

// A long form: the body scrolls between the header and the footer.
<Dialog trigger={<Button variant="outline">Preferences</Button>}>
  <DialogContent>
    <DialogHeader>…</DialogHeader>
    <Scroll class="flex-auto" contentClass="gap-4">{/* the fields */}</Scroll>
    <DialogFooter>…</DialogFooter>
  </DialogContent>
</Dialog>

// The whole window, on a narrow one.
<DialogContent placement={narrow() ? "fullScreen" : "center"}>…</DialogContent>

// Opened from elsewhere: it grows out of the point pressed, and zooms in place when the keyboard opened it.
const renaming = signal(false);
const pressedAt = signal<Point | null>(null); // `Point` from "nsh"
<Button variant="ghost" onPress={(e) => { pressedAt.set(e.pointerType ? e.pagePosition : null); renaming.set(true); }}>
  Rename
</Button>
<Dialog open={renaming()} pressPosition={pressedAt()} onOpenChange={({ open: next }) => renaming.set(next)}>
  <DialogContent>…</DialogContent>
</Dialog>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, DialogEvent, button, dialog, dialog_close, dialog_content, dialog_description, dialog_footer,
    dialog_header, dialog_title,
};

let open = signal(false);

dialog()
    .open(move || Some(open.get()))
    .on_open_change(move |e: &DialogEvent| {
        if let DialogEvent::OpenChange(next, _reason) = e {
            open.set(*next);
        }
    })
    .trigger(button().variant(ButtonVariant::Outline).child("Edit profile"))
    .child(
        dialog_content()
            .child(
                dialog_header()
                    .child(dialog_title().child("Edit profile"))
                    .child(dialog_description().child("Make changes to your profile here.")),
            )
            .child(/* fields */)
            .child(
                dialog_footer()
                    .child(dialog_close().child("Cancel"))
                    .child(button().on_press(move |_: &_| save()).child("Save changes")),
            ),
    )
```

## NSH gaps

1. **No `accessibilityLabelledBy`.** A modal's name is a string (`label`); the web names it by its title element.
   Workaround: the library reads the title's text (`ElementRef::text_content`) once the content is made, on each
   opening, and sets the modal's `label`; `accessibilityLabel` wins. A title whose text changes while the dialog is
   open keeps the name it had as it opened (NSH has no change notice for a view's text; a dialog whose title changes
   sets `accessibilityLabel`). The description uses
   `accessibilityDescribedBy`, which NSH has. A `labelledBy` would remove the read-back.
2. **"Focus the first stop inside" (resolved by NSH).** Web dialogs move the focus to the first focusable element
   inside the content as they open. NSH's modal does this on the desktops and the web, and since longbridge/nsh#3924
   (in NSH 0.9.0) it counts the overlay this library draws the panel in, so `Dialog`
   needs no code of its own: its first enabled control takes the focus. The app still picks another control with a
   ref's `focus()` in `onOpen` or an `Input`'s `autoFocus`; `AlertDialog` focuses its `AlertDialogCancel` through
   context (alert-dialog.md).
3. **`nsh/base`'s popup machinery is private.** `OpenState`, `lifecycle`, `PopupPresence`, `keyboard_lift` and
   `focus_back` (hidden) live in `nsh-base`'s private `popup` module. The library re-implements a small open state
   (controlled or not, `request` with the reason), the presence (mounted while open or exiting) and its lifecycle
   events, following `popup.rs`'s rules, and pads by the core's `keyboard_height()` instead of `keyboard_lift`. Exposing
   them (or a styled-modal building block) would remove the copy.
4. **Escape order with a popup inside the dialog**: verified headless on NSH 0.7.0, Escape reaches an open `Popover`
   inside the dialog first, and the next Escape the dialog (a test guards it). No workaround is needed.
5. **The modal keeps the context of where the `Dialog` is placed**: verified headless on NSH 0.7.0, a `ThemeScope`
   with a forced dark appearance and its own `dialog` fill around a `Dialog` reaches the panel (a test guards it). No
   fallback is needed.
6. **Inherited text styles.** The modal's content inherits the text styles where the `Dialog` is placed (as the
   tooltip's hint layer does, Tooltip's gap 7); the panel resets them (see "Text styles" above). Italics and
   alignment have no reset setter and still pass through.
7. **A pressable in the trigger slot takes the press** (Popover's NSH gap 7): a library `Button` as the trigger, from
   TSX, opens the dialog through `foundation::trigger`; the modal's content ends that context, so `DialogClose` and
   the alert's buttons are not the trigger. A TSX test guards it.
8. **Escape in a text field leaves the field first** (NSH's order, which the library departs from). NSH's platform
   docs give Escape this order on macOS, Windows, Linux and the web: leave the focused text field, else clear a text
   selection, then close the newest dialog or go back; its headless driver does the same (the field reports the
   key and gives up the focus). A dialog whose first control is a field, which opens with the focus in it, would
   then need two Escapes. The library closes it on the first (Decisions 14): its text fields bind Escape while they
   have the focus in a dialog, as `nsh/base`'s `Command` binds its own, and the platforms ask the app's keymap
   before the field. A text field the library does not draw (`nsh/base`'s `Input` placed directly in the panel)
   keeps NSH's order.
9. **A reversed footer is reversed only on screen.** Tab and screen readers follow the element tree, and NSH has no
   way to order them otherwise: an element's `Children` cannot be reordered, and its place in the focus order is the
   core's. `dialog-footer-order` 1 and the narrow default's column (the first button at the bottom) reverse what is
   drawn (`flex-row-reverse`, `flex-col-reverse`), so Tab reaches the buttons in the order the app wrote them, the
   other way round from the screen. shadcn/ui's `DialogFooter` makes the same trade with its `flex-col-reverse`, and
   the footer's buttons are few, so the library keeps it; an app that wants both orders to agree writes its buttons
   in the order its host draws them and leaves the token at 0.

The bottom-sheet presentation (Decisions 17) adds no gap of its own: its slide, swipe and scroll hand-over are
`Sheet`'s, on the same core APIs.

## Decisions

Settled in review.

1. **One centered panel on every device by default**, not a bottom sheet on phones: iOS's and Android's own dialogs and
   alerts are centered; a bottom sheet the user drags between heights is a separate component (later `Drawer`, on
   `nsh/base`'s `Sheet`). A host whose phone apps confirm in a bottom sheet says so once with `dialog-presentation`
   (Decisions 17), which docks the same dialog at the bottom; the default keeps it centered.
2. **A `trigger` slot instead of `DialogTrigger`**, and **`DialogClose` as a `Button`**: NSH has no `asChild`
   (see "Why the trigger is a slot").
3. **No initial focus move of its own** in `Dialog`: NSH focuses the first control (gap 2).
4. **The panel's base text is 14 (`text-sm`)**: its parts are `text-sm`; NSH's inherited text would be the trigger's
   surroundings, so the panel sets one size. The app's content may set its own.
5. **`radius-xs` for the close button** (2): a new semantic token `radius-xs` = `max(radius − 8, 0)` (tokens.md), for
   which `NumExpr` gets `max` / `min`; both are added with this component.
6. **`"select"` for `DialogClose`, `"cancel"` for "×"**: no reason is added to `nsh/base`'s set.
7. **One `dialog-duration` (200) for the overlay and the panel.**
8. **A `Button` trigger shows `expanded`** with its hover fill (button.md "States").
9. **The "×" sits in the header's row**: placed 16 from the top and right, it sat 9 points above the title's middle
   and 8 outside the content's trailing edge, a corner ornament rather than a part of the header. Centered on the
   title's first line with its end on the content's edge (`dialog-close-offset` = `dialog-padding`), it shares the
   header's row and the panel's trailing spine, and `DialogHeader` leaves its room so a long title wraps before it.
10. **`placement` on `DialogContent`, not a second component**: a panel at the top or one that fills the window is
    the same dialog (the same modal, closing, focus and parts) laid out elsewhere, so it is a prop of the part that
    owns the layout. Three values: `center`, `top` and `fullScreen`; a panel at the bottom or at a side is a
    [`Sheet`](sheet.md), with its own slide (a dragged bottom sheet: `nsh/base`'s `Sheet`, the later `Drawer`). Covering the window is a value of the same union, not a
    `fullScreen` boolean beside it: it is a mode of how the panel is shown, which may gain values, and a boolean
    would leave `placement` meaning nothing while it is on (api-design.md U1, as NSH's `WindowMode`
    `"normal" | "maximized" | "fullScreen"` replaced a window's full screen toggle). `AlertDialog` has no
    `placement`: a question the user must answer stays in the middle.
    The names are NSH's: where a thing goes is a `placement` (`Popover`'s, `HoverCard`'s), never a `position`,
    which is a point; `fullScreen` is the word NSH's dialogs and windows use for covering it all
    (`presentation="fullScreen"`, a window's `"fullScreen"` mode), as a camelCase value (N5).
11. **`toasts` on `Dialog`, `true` by default**: a toast must not be missed, so the topmost dialog draws the stack
    above itself ([toast.md](toast.md) "Above dialogs"). A dialog at the window's top whose field and results sit
    where the stack is (a command palette, a search) would be covered by it, and a toast there takes the presses
    meant for the field: with `toasts={false}` it does not draw the stack, which stays where it would be without the
    dialog (the page, or the dialog under it), under its overlay. It is on the root, not on `DialogContent`, because
    the stack is drawn in the root's modal, beside the content. A boolean, as whether a part shows is one
    (api-design.md N2, U3), named after what shows. `AlertDialog` has none: a question the user must answer keeps
    the toasts above it.
12. **`autoFocus` on `Dialog`, `true` by default**: `nsh/base`'s `Dialog` prop, taken as it is (api-design.md A1):
    its name, its type and its default, which is `true` where D3 would have a boolean `false`: the default is what
    a dialog does (NSH focuses its first control), and `false` turns that off. It is on the root, not on
    `DialogContent` (where Radix's `onOpenAutoFocus` is), because it is the modal's, which the root makes, as
    `closeOnEscape` and `toasts` (Decisions 11) are; `DialogContent` owns the layout (Decisions 10). A switch, not a
    target: another control is focused with `focus()` in `onOpen` or an `Input`'s `autoFocus`. `AlertDialog` takes
    it too, with the same name, type and default (alert-dialog.md Decisions 5): `true` focuses its Cancel as it
    opens, the choice that loses nothing; `false` turns that off with the modal's focus, for an alert that content
    the user does not control can open (a web page asking to open a link), where the focus must stay where it is
    until the user moves it in.

13. **The overlay closes on a press, not as the pointer goes down.** A press on the overlay is the pointer going down
    and coming up on it, as any press; a popup's press outside acts as the pointer goes down, because it goes on to
    what is under the pointer and the popup holds nothing the user was working on. A dialog holds a form: a drag that
    starts in a field (selecting its text) and ends past the panel's edge, or a press that starts on the overlay and
    is dragged back into the panel, is no request to close it and lose what was typed. Closing as the pointer goes
    down would throw the form away on the first of those drags. `Sheet` and `AlertDialog` (whose overlay press is a
    close attempt it does not act on) share the overlay, and so the rule.
14. **One Escape closes it from a text field inside**, a departure from NSH's order (NSH gaps 8), in `Dialog`,
    `Sheet` and `AlertDialog`. A form dialog opens with the focus in its first field; that the first Escape only
    left the field read as a dialog that did not hear it, and the web's and the desktops' own dialogs close on one.
    So the library's text fields (`Input`, `Textarea`, `Combobox`'s field) bind Escape while they have the focus
    in an open dialog of this library, to the dialog's own Escape: `onCancel`, then closing it as
    `closeOnEscape` says (with `false` it stays open, and the field keeps the focus). What is above the dialog
    still comes first: a popup open in it (a `Select`'s or a `Combobox`'s list, a `Popover`, a `DatePicker`'s
    calendar) closes on that Escape, as the core binds Escape for an open popup after every view's binding. An
    input method composing keeps the key (the platforms' keymaps wait for the composition), a `Command`'s field
    keeps it to clear its query (a `CommandDialog` still clears it, then closes), and on phones, whose fields do
    nothing with Escape, the modal hears it as before. The binding is the focused field's, so it comes before an
    app's own binding of Escape made for that field (`keymap.bind` in TSX; a Rust `on_key` older than the focus):
    inside a dialog, Escape in a library field is the dialog's.
15. **`pressPosition` on the root, given by the app**, not a record the library keeps of the window's last press. A
    dialog opened with `open` (a menu item, a toolbar button outside the trigger slot, a command palette's row, a
    shortcut) grows out of the point pressed only if something knows that point. The library could keep the last
    pointer press anywhere in the window and take it for any opening that follows soon after, but it would be
    guessing which press made the opening: a menu item chosen with the keys a moment after a click elsewhere, a
    shortcut typed while the mouse rests, a press dragged off what it started on (which pressed nothing, the rule the
    trigger keeps). A wrong guess flies the panel in from an unrelated place, worse than zooming in place, and the
    library hears only the presses its own views hear. The app knows what opened the dialog and how, as Material's
    container transform grows from the element the app names; Radix, Base UI and React Aria leave a dialog's
    entrance to the app's styles. So the app passes the point, with the `open` it goes with, and `null` when no
    pointer made the opening, which keeps the keyboard's and assistive technologies' openings zooming in place. It
    is on the root, beside `open`, because it belongs to the opening, not to the layout `DialogContent` owns
    (Decisions 10); `AlertDialog` takes it too (alert-dialog.md). The trigger's own openings keep the trigger's
    point (none from the keyboard), so a value left set never stands in for a key. The name: a point is a
    `<what>Position` (api-design.md N4, NSH's `position` / `pagePosition`), here the press's, as the
    `dialog-from-press` tokens say; it is a point in the window, the one space a dialog covering it has, so the app
    passes a press's `pagePosition`. `Point | null`, `null` by default: not given means no point (D4). `Sheet` does
    not take it: its panel slides in from its edge. `CommandDialog` does not either: its panel is at the top, which
    zooms in place.
16. **A host's dialog conventions are tokens** ([tokens.md](../tokens.md), "Host conventions"). The platforms'
    guidelines lay a dialog out differently, and it is the host, not the screen, that follows one:
    - The buttons' order, `dialog-footer-order`: Windows puts the "do it" button leftmost and the safe one rightmost
      ([Dialog controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs));
      Apple places the default button "on the trailing side of a row or at the top of a stack"
      ([Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts), "Buttons"), as Material 3's
      [Dialogs](https://m3.material.io/components/dialogs/guidelines) and the web's dialogs do. Apps write it
      last (a `DialogClose` "Cancel", then the action), as shadcn/ui's examples do; 1 reverses the order drawn,
      not the order Tab and screen readers follow (NSH gaps 9).
    - The buttons' layout, `dialog-footer-layout`: a row at the end (macOS, Material 3), a row of buttons sharing the
      width (Windows' `ContentDialog`, iOS's two-button alerts), a column (iOS's alerts of three or more), or the
      window-width rule, shadcn/ui's `flex-col-reverse sm:flex-row`, the default.
    - The header's alignment, `dialog-header-align`: centered, as iOS's and macOS's system alerts draw it (the
      guidelines name no rule), start-aligned, as Material 3's and Windows' dialogs are, or the window-width rule,
      shadcn/ui's `text-center sm:text-left`, the default.
    - The "×", `dialog-close-button-visible`: shadcn/ui's dialogs have one; Windows' `ContentDialog`, Material 3's basic
      dialogs and Apple's alerts close with their buttons. `showCloseButton={false}` takes the "×" away on a screen
      that has its own way out; `true`, the default, leaves it to the token: an app can leave out a part of a host's
      convention, never force it in (api-design.md D6).

    Closing on an overlay press is not one of them: the kind of dialog decides it (an `AlertDialog` never closes so,
    a form may choose not to), so it stays `closeOnBackdropPress`. Under the default tokens a `DialogFooter`'s
    buttons are its own children, as before, so an app's classes on them (`mr-auto`, `flex-1`, `self-*`) and on the
    footer (`justify-*`) mean what they meant. A host's other choices put them in a box (reversed: the footer's
    `justify-*` then places the box as it placed the buttons), and each in a box of its own to share the width, so
    sharing it asks nothing of the app's buttons.
17. **A host's presentation, `dialog-presentation`, and the bottom sheet it docks.** Phone apps often confirm in a
    bottom sheet (iOS's action sheets and sheets, Material 3's bottom sheets in a compact width) where desktop apps
    center a dialog; the host, not the screen, follows one habit, so it is a host convention (D6), as
    `menu-presentation` is for menus:
    - **A token, no prop.** No screen has a reason of its own to pick the form whatever the host does; a screen that
      must stay centered sets the token in a `ThemeScope` (as `toast-placement`, api-design.md D6). Its numbers keep
      0 for today's look, so a theme that sets none sees no change: `Center` 0, `Sheet` 1, `Auto` 2 (unlike
      `menu-presentation`, whose `Auto` was the look before its token).
    - **`Auto`** is a bottom sheet on a touch screen in a compact width only: on a desktop, and on a tablet or an
      unfolded phone in a regular width, a dialog stays centered (Material 3 turns a compact width's bottom sheet into
      a dialog on a wider one). It reads the platform and the size class as `menu_as_sheet` does, but where a menu
      also becomes a sheet on an Android tablet, a dialog does not: a question in the middle of a large screen reads
      better than one stretched across its bottom.
    - **Chosen as the panel is made**, on each opening, not followed while it is open: changing the form would make
      the content again and lose the focus and what was typed. Only `placement="center"` is presented so (an
      `AlertDialogContent` is centered): a panel at the top (a command palette) or one that fills the window keeps its
      layout.
    - **The dialog's own surface, `Sheet`'s edge.** It is still a dialog: its fill, text, edge color, shadow, padding,
      gap, overlay, title and description are the `dialog-*` tokens, so a theme that styles dialogs styles it in both
      forms. What the bottom edge changes is drawn by `Sheet`'s code and read from its tokens, so every bottom sheet
      of a host agrees: `sheet-radius` on the corners facing the page, the edge on the top only, the safe area, the
      keyboard, floating with `sheet-float-max-width`, the grabber's look.
    - **The dialog's motion.** It slides like a bottom `Sheet` but over `dialog-duration` and `dialog-animate`: the
      root starts the motion as it opens, before its content (which picks the form) is made, so a component has one
      timing, and a theme that stills or slows dialogs does so in both forms.
    - **`closeOnSwipe` on `Dialog`, `grabber` on `DialogContent`**: `nsh/base`'s `Sheet`'s names and places, as
      `Sheet` takes them (api-design.md A1), `false` by default (D3), and effective only presented as a bottom sheet
      (a centered panel ignores them). Props, not tokens: as closing on the overlay, the kind of dialog decides
      whether a swipe may throw it away (a form holding typed text may not). A closing swipe is reported as `Sheet`'s:
      `onCancel`, then `onOpenChange` with `"swipe"`. `AlertDialog` takes neither: an alert is answered with a button,
      as its overlay never closes it.
    - **Header and footer.** `dialog-header-align` 0 start-aligns the header in a bottom sheet (a `SheetHeader` is
      start-aligned; a phone's bottom sheet is too narrow for the 640 rule to mean anything). The footer takes the
      host's bottom-sheet layout, `sheet-footer-layout` (by default a column of full-width buttons; 2, a row of
      buttons sharing the width), rather than `dialog-footer-layout`, which is the centered panel's; the order stays
      the dialog's (buttons written dismissing first: the confirming one on top of a column, at a row's end;
      `dialog-footer-order` 1 reverses it), not a `SheetFooter`'s first-on-top column.
