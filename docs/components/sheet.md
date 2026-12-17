# Sheet

Status: implemented (P2). A panel that slides in from an edge of the window (the right by default, or the left, the
top or the bottom) over a dimmed page: navigation, filters, the details of a row, a form beside the page it edits. It
keeps the keyboard focus and screen readers inside it until it closes, as a [`Dialog`](dialog.md) does.

It is a modal layer of the library: it follows the rules every overlay shares, settled in dialog.md ("Overlays: what
every layer shares"), and is drawn on the same modal root as `Dialog`.

## Usage

- Navigation on a narrow window (a menu that slides in from the left), filters beside a list, the details or the
  edit form of a row, settings of the current page: content the user works with next to the page, which is put back
  when it closes.
- Search terms: sheet, side sheet, side panel, slide-over, off-canvas, flyout panel, navigation drawer.

## When not to use

| Need | Use instead |
|---|---|
| A form or a decision in the middle of the window | `Dialog` |
| Confirm a destructive or irreversible action | `AlertDialog` |
| A bottom sheet the user drags between heights (detents) | `nsh/base`'s `Sheet` (this library's `Drawer` comes later, on it). A bottom `Sheet` here takes a grabber and a swipe down that closes it (`grabber`, `closeOnSwipe`), not detents |
| Content next to what opened it, that does not block the page | `Popover` |
| A panel that stays beside the page while the user works in both (a sidebar, an inspector) | The app's own layout (`nsh/base`'s `SplitView`, a resizable pane) |
| A full page on a phone | `nsh/base`'s `NavStack` page |

## Built on

The modal layer is `nsh/base`'s `Dialog` (the core's `Modal`), through the library's `Dialog` root: the same open
state, trigger, presence, closing, title and description wiring and toasts outlet (dialog.md "Built on"). What NSH
provides is unchanged: the native layer above the window, the focus trap and its return, Escape and back, the
`dialog` role, what is under it out of reach of screen readers. `nsh/base`'s own `Sheet` is built on the same modal,
with no platform animation and no native closing, as the library's `Dialog` and `Sheet` are.

What this library's `Sheet` adds to `Dialog`'s root: the panel at an edge with its look, its slide, and the layout
parts (`SheetHeader`, `SheetFooter`) of a panel as tall (or wide) as the window.

### Compared with `nsh/base`'s `Sheet`

`nsh/base`'s `Sheet` is a panel at an edge over a backdrop, the same modal, with a slide of its own; it looks like
nothing until styled, and its specialty is the bottom sheet a finger drags between detents. This library's `Sheet`
takes the edge panel's behavior, not its detents: those are the later `Drawer`'s (Decisions 1).

| `nsh/base` `Sheet` | This library | Why |
|---|---|---|
| `open`, `defaultOpen`, `onOpenChange({ open, reason })` | `Sheet`'s, the same | A1 |
| `closeOnEscape`, `closeOnBackdropPress`, `autoFocus`, `accessibilityLabel` | `Sheet`'s, the same names, types and defaults | A1 |
| `onOpen`, `onClose`, `onCancel` | `Sheet`'s, the same | A1 |
| `side` (`Placement`, default `"bottom"`) | `SheetContent`'s `side` (`Placement`, default `"right"`) | The same name and type (A1; an exception to N7 in `tests/api.rs`, Decisions 3); on the part that owns the layout, as `DialogContent`'s `placement` is (dialog.md Decisions 10). The default is the right: a bottom sheet is usually the dragged one (`Drawer`) |
| `popupClass` / `popupStyle` | `SheetContent`'s `class` / `style` | The panel is the part `SheetContent` draws, as `DialogContent`'s `class` is its panel (P1) |
| `backdropClass` / `backdropStyle` | `SheetContent`'s `overlayClass` / `overlayStyle` | The same part `DialogContent` names `overlay`; one name in the library's modal family |
| `footer` slot, `footerClass` / `footerStyle` | `SheetFooter`, a part placed last in `SheetContent` | Composition over switches (L4), as `DialogFooter`; it keeps to the panel's bottom by its own `margin-top: auto` |
| `children` (lazy) | `Sheet`'s `children` (lazy), usually one `SheetContent` | — |
| `closeOnSwipe` (default false) | `Sheet`'s `closeOnSwipe`, the same name, type, default and release rule (30% of the height or 800 points per second), reason `"swipe"` | A1; on the root beside `closeOnEscape` and `closeOnBackdropPress`, as `nsh/base`'s; it acts at the bottom alone, as `nsh/base`'s (Decisions 13) |
| `grabber` (default false) | `SheetContent`'s `grabber`, drawn by the library (`sheet-grabber*` tokens), only at the bottom of a sheet that swipes closed; decorative | A1 for the name; on the part that draws it and owns `side`; no detents to adjust, so not `nsh/base`'s adjustable handle (Decisions 14) |
| `detents`, `detent`, `defaultDetent`, `onDetentChange`, `grabberClass` / `grabberStyle`, `grabberContent`, `grabberAccessibilityLabel` | Not exposed | Detents are the later `Drawer`'s (Decisions 1); the grabber's look is tokens |
| No trigger | `trigger` slot | As `Dialog`'s: it opens the sheet and is `expanded` while it is open |
| No title, description or close button | `SheetTitle` (the sheet's name), `SheetDescription` (its description), the "×" (`showCloseButton`), `SheetClose` | As `Dialog`'s parts |
| Toasts under it | `toasts` (default true): toasts show above it while it is the topmost | As `Dialog`'s (toast.md "Above dialogs") |
| Its own slide (280 in, 200 out, fixed) | The library's slide over `sheet-duration`, off with `sheet-animate: 0`, none with reduced motion | The overlays' motion rule (conventions.md "Overlays") |

### Structure

```
Sheet                         root: `Dialog`'s root (the open state, the trigger slot, the children while open)
├─ trigger                    the app's element (a slot): pressing it opens the sheet
└─ SheetContent               made while open or closing
   └─ modal (nsh/base Dialog) made by the content, as `Dialog`'s; animation none, closeOnEscape false, closeOnSwipe false
      ├─ overlay              inset 0, `sheet-overlay` fill, fades; presses: a close attempt ("backdropPress")
      ├─ layer                inset 0, pointer-events box-none
      │  └─ panel             at the `side` edge: SheetHeader, the body, SheetFooter, the close button; follows a swipe down (`closeOnSwipe`)
      │     ├─ grabber        a bar centered at the top (`grabber`, bottom sheets that swipe closed)
      │     └─ close          the "×" button at the top right (`showCloseButton`)
      └─ toasts               the toast stack, while this is the topmost library modal
```

`SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetFooter` and `SheetClose` are parts the app places in
`SheetContent`, in its order. `SheetContent` outside a `Sheet` draws its panel in place, without the overlay: a
preview of the look (the gallery's), its buttons closing nothing.

As `Dialog`, there is no `SheetTrigger` (a `trigger` slot: NSH has no `asChild`, and a child component cannot fill its
parent's slot), no `SheetPortal` and no `SheetOverlay` component. Coming from a part-based API:

| Part-based | This library |
|---|---|
| `<Sheet><SheetTrigger asChild><Button>Open</Button></SheetTrigger><SheetContent>…</SheetContent></Sheet>` | `<Sheet trigger={<Button>Open</Button>}><SheetContent>…</SheetContent></Sheet>` |
| `<SheetContent side="left">` | The same |
| `<SheetContent showCloseButton={false}>` | The same (Decisions 4) |
| `<SheetClose asChild><Button variant="outline">Close</Button></SheetClose>` | `<SheetClose>Close</SheetClose>` (a `Button`, `outline` by default) |
| `SheetHeader`, `SheetTitle`, `SheetDescription`, `SheetFooter` | The same |
| `SheetOverlay`, `SheetPortal` | `SheetContent`'s `overlayClass` / `overlayStyle`; no portal |
| `onOpenChange={(open) => …}` | `onOpenChange={({ open, reason }) => …}` |

### Implementation

`Sheet` is `Dialog`'s root (`dialog::root`) with the sheet's motion tokens; `SheetContent` uses `Dialog`'s overlay
and "×" with its own panel and slide; `SheetTitle` and `SheetDescription` register with the root as `DialogTitle` and
`DialogDescription` do (the modal's name and description); `SheetClose` is `DialogClose` under the sheet's name.
`SheetHeader`, `SheetFooter`, the title and the description are their own components because their layout and
tokens differ from `Dialog`'s (padded header and footer, a footer column at the panel's bottom).

## API

### Components

| Component | TSX | Rust | Description |
|---|---|---|---|
| `Sheet` | `<Sheet>` | `sheet()` | The root: open state, trigger, the modal while open |
| `SheetContent` | `<SheetContent>` | `sheet_content()` | The overlay and the panel at an edge; its children are the panel's content |
| `SheetHeader` | `<SheetHeader>` | `sheet_header()` | A padded column holding the title and the description |
| `SheetTitle` | `<SheetTitle>` | `sheet_title()` | The title: the sheet's accessible name; a `header` |
| `SheetDescription` | `<SheetDescription>` | `sheet_description()` | What the sheet is about: its accessible description |
| `SheetFooter` | `<SheetFooter>` | `sheet_footer()` | A padded column of buttons at the panel's bottom |
| `SheetClose` | `<SheetClose>` | `sheet_close()` | A `Button` that closes the sheet |

`nsh/base` also exports a `Sheet` (and Rust's `nsh_base::sheet()`, `SheetEvent`); an app using both renames one
(`import { Sheet as BaseSheet } from "nsh/base"`), as the conventions say.

### `Sheet` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `open` | `open` | `boolean?` / `Prop<Option<bool>>` | uncontrolled | Open (controlled): the app owns it and changes it in `onOpenChange` |
| `defaultOpen` | `default_open` | `boolean` | `false` | Open at first, while `open` is not set |
| `trigger` | `trigger` | element (slot) | — | What opens it: pressing it requests `open: true` (`"triggerPress"`); `expanded` while open |
| `closeOnEscape` | `close_on_escape` | `boolean` | `true` | Escape and back close it; either way `onCancel` hears them |
| `closeOnBackdropPress` | `close_on_backdrop_press` | `boolean` | `true` | A press on the overlay closes it; either way `onCancel` hears it |
| `closeOnSwipe` | `close_on_swipe` | `boolean` | `false` | A bottom sheet (`side="bottom"`) follows a downward swipe and closes on release past 30% of its height or 800 points per second: `onCancel`, then `onOpenChange` with `"swipe"`. On iOS a scroll inside hands the drag over at its top. No effect at the other edges (`nsh/base`'s `Sheet` prop) |
| `autoFocus` | `auto_focus` | `boolean` | `true` | Opening it gives the keyboard focus to its first control (desktops and the web, NSH's); `false` opens it with no control focused until Tab. Closing still gives the focus back (`nsh/base`'s `Sheet` prop, dialog.md Decisions 12) |
| `accessibilityLabel` | `accessibility_label` | `string?` | the title's text | Its name for screen readers, when there is no `SheetTitle` or it should say something else |
| `toasts` | `toasts` | `boolean` | `true` | Toasts show above it while it is the topmost open modal; `false` keeps them below it, under its overlay |
| `children` | `.child(..)` | elements | — | Usually one `SheetContent`; made on each opening (lazy) |

No `class` / `style`: the root draws nothing; the panel's are `SheetContent`'s.

### `SheetContent` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `side` | `side` | `"right" \| "left" \| "top" \| "bottom"` / `Placement` (NSH's) | `"right"` | The edge the panel is at and slides in from (`nsh/base`'s `Sheet`'s name and type). See "Sides" |
| `showCloseButton` | `show_close_button` | `boolean` | `true` | `false`: no "×" button at the panel's top right; `true`: as `sheet-close-button-visible` says (shown, by default). It can take the "×" away, never add one the host leaves out (Decisions 12) |
| `grabber` | `grabber` | `boolean` | `false` | A grabber centered at the panel's top, above the header. Drawn only at the bottom (`side="bottom"`) of a `Sheet` with `closeOnSwipe`; decorative (Decisions 14) |
| `class` / `style` | `class` / `style` | | | The panel, merged last (`class="sm:max-w-[540px]"`, `class="w-[480px] sm:max-w-none"`: "Variants and sizes") |
| `overlayClass` / `overlayStyle` | `overlay_class` / `overlay_style` | | | The overlay behind the panel |
| `closeClass` / `closeStyle` | `close_class` / `close_style` | | | The "×" button |
| `children` | `.child(..)` | elements | — | The panel's content: header, body, footer |

### Other parts' props

`SheetHeader`, `SheetTitle`, `SheetDescription` and `SheetFooter` take `children`, `class` and `style` (each part is a
component: NSH's host props). String children of `SheetTitle` and `SheetDescription` are wrapped in a text that takes
their styles.

`SheetClose` takes `DialogClose`'s props and events (`DialogCloseProps`, `ButtonEvent`; dialog.md "Other parts'
props"): `Button`'s props but `selected`, `expanded`, `role` and `hitSlop`, with `variant` defaulting to `"outline"`;
`onPress(e)`, `onFocus`, `onBlur`. A press requests `open: false` with `reason` `"select"`, then calls the app's
`onPress`.

### Events (`Sheet`)

| TSX | Rust (`SheetEvent`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }`: `"triggerPress"` (the trigger), `"cancel"` (Escape, back, the "×"), `"backdropPress"` (the overlay), `"select"` (a `SheetClose`), `"swipe"` (a swipe down, `closeOnSwipe`) | Every request of the user to open or close, before it applies; not the app's own `open` changes |
| `onOpen` | `Open` | — | It is all there, after its entrance started (refs inside name their views) |
| `onClose` | `Close` | — | It is all gone, after its exit, whoever closed it |
| `onCancel` | `Cancel` | — | Each attempt to close it without choosing (Escape, back, the overlay, the "×", a swipe past the release rule), whether or not it closed |

The same events, payloads and reasons as `Dialog`'s, and `"swipe"` (`nsh/base`'s `Sheet`'s) for a bottom sheet with
`closeOnSwipe`.

### Rust

```rust
sheet()
    .open(move || Some(open.get()))
    .on_open_change(move |e: &SheetEvent| if let SheetEvent::OpenChange(next, _) = e { open.set(*next) })
    .trigger(button().variant(ButtonVariant::Outline).child("Filters"))
    .child(sheet_content().side(Placement::Left).child(/* … */))
```

## Variants and sizes

- No `variant`: one look.
- No `size`: a side panel (`left`, `right`) is three quarters of the window wide (`w-3/4`), and from 640 wide no wider
  than `sheet-max-width` (384, `sm:max-w-sm`); a top or bottom panel is as wide as the window and as tall as its
  content, at most the room it has (see the `top` and `bottom` rows below).
- A wider sheet sets it on `SheetContent`: a larger maximum (`class="sm:max-w-[540px]"`), or a fixed width with the
  maximum lifted (`class="w-[480px] sm:max-w-none"`, `style={{ width: 480, maxWidth: 480 }}`). A fixed width alone
  (`class="w-[480px]"`) is still held to `sheet-max-width` from 640 wide.

### Look

| Part | Classes | Layout |
|---|---|---|
| overlay | `fixed inset-0 z-50 bg-black/50` | `inset-0`, fill `sheet-overlay` (`overlay`, black at 50%), fades with the panel |
| panel | `fixed z-50 flex flex-col gap-4 bg-background shadow-lg` | A column, gap `sheet-gap` (16); fill `sheet`; text `sheet-foreground`, 14 (as a dialog's panel); shadow tier `sheet-shadow` (4); no corners; inside the window's safe area on the edges it touches (padding) |
| panel, `right` | `inset-y-0 right-0 h-full w-3/4 border-l sm:max-w-sm` | As tall as the window (above a software keyboard), at its right; 75% of its width, at most `sheet-max-width` from 640 wide; a `border-width` × `sheet-border` edge on its left |
| panel, `left` | `inset-y-0 left-0 h-full w-3/4 border-r sm:max-w-sm` | The same, at the left, its edge on the right |
| panel, `top` | `inset-x-0 top-0 h-auto border-b` | As wide as the window, as tall as its content, at its top, at most the window's height above a software keyboard; its edge below |
| panel, `bottom` | `inset-x-0 bottom-0 h-auto border-t` | The same at the bottom, above a software keyboard, at most the window's height below its top safe area; its edge above |
| panel, `sheet-radius` | — | 0 by default: square. Set, the corners away from the edge are rounded: a bottom panel's top two, a top panel's bottom two, a side panel's inner two (all four while floating). The panel does not clip its content: its header and footer are padded (`sheet-padding`, 16), so their content stays inside the curve; a full-bleed child at a rounded corner rounds itself by `sheet-radius` (concentric: the inset is 0) |
| panel, floating (`sheet-float-max-width` > 0) | — | At the bottom, on a touch screen in a regular horizontal size class (a tablet, an unfolded phone): `min(sheet-float-max-width, window − side safe areas − 2 × sheet-float-gap)` wide, centered between the side safe areas, its bottom `sheet-float-gap` (16) above the bottom safe area or the software keyboard (whichever is higher), at most as tall as the room above that and below the top safe area less the gap; an edge of `border-width` all round; every corner `sheet-radius`; no safe-area padding inside. 0 (the default): never floats |
| grabber | — | A band `sheet-padding` (16) tall at the panel's top that takes the panel's gap's place (margin-bottom −`sheet-gap`), holding a `sheet-grabber-width` × `sheet-grabber-height` (36 × 4) bar centered in it, its ends round (half its height), filled `sheet-grabber` (`border`); the header below starts 16 lower and the "×" moves down with it; hidden from screen readers |
| close | `absolute top-4 right-4 rounded-xs opacity-70 … size-4` | `Dialog`'s "×" (an icon at `sheet-close-icon-size` (`icon-size-md`, 16) in `sheet-close-foreground` (`sheet-foreground`), `radius-xs`, the library's focus ring, named "Close"), its end `sheet-close-offset` (16, `sheet-padding`) inside the panel's right edge and centered on the title's first line (16 + (24 − 16) / 2 = 20 from the top: the title's line is 24); opacity `sheet-close-opacity` (0.7), 1 under the pointer, while focused and while held (sunk to `scale-active-sm`, 0.9, then) |
| `SheetHeader` | `flex flex-col gap-1.5 p-4` | A column, gap `sheet-header-gap` (6), padding `sheet-padding` (16), start-aligned; beside the "×" its end leaves the button's reach from the panel's edge (`sheet-close-offset` + 16) and `spacing × 2` (8): 40 by default |
| `SheetTitle` | `font-semibold text-foreground` | Size `sheet-title-font-size` (`text-base`, 16), its line height from foundation (24), `font-weight-semibold`, `sheet-foreground` |
| `SheetDescription` | `text-sm text-muted-foreground` | Size `sheet-description-font-size` (`text-sm`, 14), line height from foundation (20), color `sheet-description-foreground` (`muted-foreground`) |
| `SheetFooter` | `mt-auto flex flex-col gap-2 p-4` | At the panel's bottom (`margin-top: auto`), gap `sheet-footer-gap` (8), padding `sheet-padding`; laid out as `sheet-footer-layout` says: 3 (the default) a column, its buttons as wide as the panel less its padding, the first on top; 2 one row of buttons sharing the width equally, in their written order; 1 a row at the end; 0 a column narrower than 640 and a row at the end from 640 (`dialog-footer-layout`'s values) |

The body between the header and the footer is the app's: it pads itself to the header's edge (`class="px-4"`), and a
long one is a `Scroll` with `flex-auto`, so the header and the footer stay and the body scrolls between them, at every
edge (`flex-1` would leave it no height in a top or bottom panel, which is as tall as its content).

### Sides

| | Panel | Use |
|---|---|---|
| `side="right"` (default) | A column at the right, the window's height | Details, an edit form, filters |
| `side="left"` | A column at the left | Navigation |
| `side="top"` | A band at the top, its content's height | A search, a notice with actions |
| `side="bottom"` | A band at the bottom, its content's height, above a software keyboard | Actions or a short form on a desktop; a dragged bottom sheet is the later `Drawer` |

The edges are physical (a `right` sheet is at the right in a right-to-left layout too), as NSH's `Placement` and
`nsh/base`'s `Sheet` are. The side is read as the panel is laid out, so an app may change it while the sheet is
open (a navigation sheet that becomes a bottom band on a narrow window); the slide follows the new edge.

### Motion

| | |
|---|---|
| Overlay | Opacity 0 → 1 / 1 → 0 over `sheet-duration` (300) |
| Panel | Slides in from beyond its edge, by its own width (`left`, `right`) or height (`top`, `bottom`), and back out, over `sheet-duration`; no fade or zoom |
| Reduced motion | No motion: shown and gone at once |

One duration for the overlay and the panel, in and out (shadcn/ui's 500 in and 300 out felt slow on a desktop beside
the dialogs' 200; one value is simpler to tune: dialog.md Decisions 7). The values are animated values (`Dialog`'s
presence: the core's `animated_value`, `bind_opacity` and `bind_translate_x` / `_y`), so the motion runs on the
platform's animation graph; easing `foundation::motion`'s curve (Tailwind's `ease-in-out`). The distance is the
panel's laid-out size, so the slide starts out of sight whatever its width; until the panel is laid out, it is the
window's. Closing: the modal stays mounted, taking no presses, until the exit's animation ends; opened again on its way
out, it slides back from where it is (not covered by the headless tests: their engine ends an exit's animation at
once). `sheet-animate: 0` turns the motion off. A sheet does not grow out of the point
pressed (`dialog-from-press`): it comes from its edge.

## States

| State | Look |
|---|---|
| Entering / exiting | See "Motion" |
| Close button hover, focus-visible, pressed | As `Dialog`'s "×" |

The panel has no hover, focus or disabled state. The trigger is `expanded` while the sheet is open: a library `Button`
keeps its hover fill then (button.md, "States").

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Form | A panel at an edge, 384 wide at most | The same; a side panel three quarters of the window wide |
| Close | Escape (from a text field in it too: dialog.md Decisions 14), the overlay, the "×", the app's buttons | Back (Android), the overlay, the "×", the app's buttons |
| "×" hit area | Its 16 square | `max(0, (touch-target − 16) / 2)` on each side (44 square) |
| Software keyboard | — | A side or bottom panel ends above it, its content right above it: it stands as far as the keyboard reaches past the bottom safe area (`nsh/base`'s keyboard lift), and declares it clears the keyboard, so what the app pads by `env(keyboard-inset-height)` in it is not lifted twice; a top panel ends above it at most |
| Swipe | — | With `closeOnSwipe`, a bottom panel follows the finger down (never up past its place) and closes on release past 30% of its height or 800 points per second; a shorter or cancelled drag, or a controlled sheet its app keeps open, puts it back over `sheet-duration`. The overlay does not fade with the finger, only as the sheet goes. The software keyboard goes as the drag starts. Without it, or at another edge, the panel is not dragged; keep the "×" or a `SheetClose` on devices without a back button |
| Floating | — | Only with `sheet-float-max-width`: a bottom panel on a tablet or an unfolded phone in a regular width floats, centered (see "Look") |

## Accessibility

- The modal is a `dialog` for screen readers, named by `accessibilityLabel`, else by the text of its `SheetTitle`, and
  described by its `SheetDescription`, as a `Dialog` is (dialog.md "Accessibility", NSH gaps 1).
- `SheetTitle` has the `header` role.
- A sheet without a title and without `accessibilityLabel` logs a warning in development builds.
- The "×" button is a `button` named "Close" (`labels`).
- The focus is trapped and returned by NSH; on the desktops and the web it moves in as the sheet opens, to its first
  enabled control, unless `autoFocus` is `false`.
- The overlay is hidden from screen readers.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.

<!-- tokens:sheet -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `sheet` | color | `background` |  |
| `sheet-foreground` | color | `foreground` |  |
| `sheet-border` | color | `border` |  |
| `sheet-overlay` | color | `overlay` |  |
| `sheet-shadow` | number | `4` | 4 |
| `sheet-max-width` | length | `spacing × 96` | 384 |
| `sheet-gap` | length | `spacing × 4` | 16 |
| `sheet-padding` | length | `spacing × 4` | 16 |
| `sheet-header-gap` | length | `spacing × 1.5` | 6 |
| `sheet-footer-gap` | length | `spacing × 2` | 8 |
| `sheet-title-font-size` | length | `text-base` | 16 |
| `sheet-description-font-size` | length | `text-sm` | 14 |
| `sheet-description-foreground` | color | `muted-foreground` |  |
| `sheet-close-offset` | length | `sheet-padding` | 16 |
| `sheet-close-opacity` | number | `0.7` | 0.7 |
| `sheet-duration` | number | `duration × 2` | 300 |
| `sheet-animate` | number | `1` | 1 |
| `sheet-close-button-visible` | number | `1` | 1 |
| `sheet-radius` | length | `0` | 0 |
| `sheet-close-icon-size` | length | `icon-size-md` | 16 |
| `sheet-close-foreground` | color | `sheet-foreground` |  |
| `sheet-grabber` | color | `border` |  |
| `sheet-grabber-width` | length | `spacing × 9` | 36 |
| `sheet-grabber-height` | length | `spacing` | 4 |
| `sheet-footer-layout` | number | `3` | 3 |
| `sheet-float-max-width` | length | `0` | 0 |
| `sheet-float-gap` | length | `spacing × 4` | 16 |
<!-- /tokens -->
- `sheet` is not a semantic token, so the panel's fill is the component's (`background`, `bg-background`) and the text
  on it `sheet-foreground`. A sheet the color of the sidebar sets `"sheet": "var(--sidebar)"`.
- `sheet-overlay` is the semantic `overlay`, as `dialog-overlay` is, unless a theme changes it for sheets alone.
- `sheet-duration` is a number of milliseconds derived from the `duration` seed (twice 150), so a theme that slows
  everything slows sheets too.
- `sheet-radius`, `sheet-float-max-width` and `sheet-close-foreground` default to today's look (square corners, no
  floating, the "×" in `sheet-foreground` at `sheet-close-opacity`). A phone host's look: `sheet-radius: 20`,
  `sheet-close-icon-size: 20`, `sheet-close-foreground: var(--muted-foreground)` with `sheet-close-opacity: 1`,
  `sheet-footer-layout: 2` with `sheet-footer-gap: 12`, `sheet-float-max-width: 560`; the grabber and the swipe are
  each sheet's (`grabber`, `closeOnSwipe`).
- `sheet-footer-layout` is a choice ([tokens.md](../tokens.md), "Host conventions"), Rust `SheetFooterLayout`
  (`nsh_longbridge::components::sheet`), with `dialog-footer-layout`'s numbers; its default is 3, the column a sheet
  always had (Decisions 15). A `Dialog` or `AlertDialog` presented as a bottom sheet (`dialog-presentation`) lays
  out its footer by it too, and reads `sheet-radius`, the grabber's tokens and `sheet-float-*` (dialog.md
  "Presentation").
- Other tokens it reads: `border-width`, `radius-xs`, `font-weight-semibold`, `icon-size-md`, `spacing`, `ring-width`,
  `ring`, `ring-opacity`, `touch-target`, `shadow`, `text-sm`.

## Examples

TSX:

```tsx
import { signal, View } from "nsh";
import { Button, Input, Label, Sheet, SheetClose, SheetContent, SheetDescription, SheetFooter, SheetHeader, SheetTitle } from "nsh-longbridge";

// Uncontrolled, at the right, opened by its trigger.
<Sheet trigger={<Button variant="outline">Edit profile</Button>}>
  <SheetContent>
    <SheetHeader>
      <SheetTitle>Edit profile</SheetTitle>
      <SheetDescription>Make changes to your profile here. Click save when you're done.</SheetDescription>
    </SheetHeader>
    <View class="gap-3 px-4">
      <Label>Name</Label>
      <Input defaultValue="Pedro Duarte" />
    </View>
    <SheetFooter>
      <Button onPress={save}>Save changes</Button>
      <SheetClose>Close</SheetClose>
    </SheetFooter>
  </SheetContent>
</Sheet>

// Navigation from the left, controlled.
const open = signal(false);
<Sheet open={open()} onOpenChange={({ open: next }) => open.set(next)}>
  <SheetContent side="left" showCloseButton={false}>…</SheetContent>
</Sheet>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, SheetEvent, button, sheet, sheet_close, sheet_content, sheet_description, sheet_footer,
    sheet_header, sheet_title,
};

let open = signal(false);

sheet()
    .open(move || Some(open.get()))
    .on_open_change(move |e: &SheetEvent| {
        if let SheetEvent::OpenChange(next, _reason) = e {
            open.set(*next);
        }
    })
    .trigger(button().variant(ButtonVariant::Outline).child("Filters"))
    .child(
        sheet_content()
            .side(Placement::Left)
            .child(
                sheet_header()
                    .child(sheet_title().child("Filters"))
                    .child(sheet_description().child("Narrow the list down.")),
            )
            .child(/* fields */)
            .child(sheet_footer().child(sheet_close().child("Done"))),
    )
```

## NSH gaps

`Sheet` shares `Dialog`'s (dialog.md "NSH gaps": the name read from the title, the focus moved in, the private popup
machinery re-implemented once in the library, the inherited text styles, a pressable trigger taking the press,
Escape in a text field leaving the field first, NSH's order, which the library departs from: one Escape closes the
sheet from a library text field too, dialog.md Decisions 14). Its own:

1. **The swipe that closes a bottom sheet is not exported by `nsh/base`.** `nsh/base`'s `Sheet` follows the finger
   and decides on release (30% of the height or 800 points per second) in its private `SheetMotion`
   (`crates/nsh-base/src/popup.rs`, `pub(crate)`) and its component body (`crates/nsh-base/src/sheet.rs`,
   `on_pan_end`), and the library cannot wrap that `Sheet` (Decisions 2). The library builds the same swipe on the
   core's public pan values (`pan_values`, `pan_enabled`, `pan_scroll_handoff`, `on_pan_end`) in `SheetContent`,
   with `nsh/base`'s rule; the overlay fades only as the sheet goes, not with the finger, and Android's
   `sheet_scroll_handoff` (hidden in the core) is not used. Fix in nsh: export a swipe-to-close helper (the drag
   value, its clamp and the release rule) for a panel on a modal; the library then uses it.
2. **The grabber is drawn by the library.** `nsh/base`'s grabber is part of its `Sheet` and an adjustable handle for
   detents; there is no standalone grabber to place in another panel.

## Decisions

1. **`Sheet` and `Drawer` are two components.** shadcn/ui has both: a `Sheet` is a dialog at an edge (a side panel,
   closed by its buttons, Escape and the overlay), a `Drawer` a bottom sheet the finger drags, with snap points.
   NSH's split is the same: the detents are `nsh/base`'s `Sheet`'s specialty, and the later `Drawer` wraps it for
   them. This `Sheet` takes only the two that a phone's bottom sheet needs without detents, `closeOnSwipe` and
   `grabber` (Decisions 13, 14; this decision used to leave them out too).
2. **Built on `Dialog`'s root rather than wrapping `nsh/base`'s `Sheet`.** Both sit on `nsh/base`'s `Dialog` modal,
   so NSH's behavior (focus, Escape, back, screen readers) is the same either way. `Dialog`'s root also gives what
   `nsh/base`'s `Sheet` cannot: the toast stack above the panel (it puts its children inside the panel, where the
   stack's outlet cannot go), the description wired to the modal (`accessibilityDescribedBy`), the trigger slot with
   its `expanded` state, `SheetClose` and the "×" through the dialog context, and a slide whose duration and switch
   are tokens. The modal machinery is shared with `Dialog`, not copied (conventions.md "Overlays": a modal layer is
   `nsh/base`'s `Dialog` with the library's own motion and closing).
3. **`side` on `SheetContent`, `nsh/base`'s name and type (`Placement`), default `"right"`.** A1 takes
   `nsh/base`'s `Sheet`'s `side` as it is, although N7 lists `side` among the words for an edge not to use and
   `DialogContent` says `placement`: a maintainer's decision, so an app moving between `nsh/base`'s `Sheet` and this
   one (and shadcn/ui's, which says `side` too) keeps the name. `tests/api.rs` lists it in `NAMES`. It is on the
   content, which owns the layout (dialog.md Decisions 10). Right by default, as shadcn/ui's `Sheet`: the bottom is
   the `Drawer`'s.
4. **`showCloseButton`, as `DialogContent`'s.** N2 would name the part's visibility after the part (`closeButton`,
   the `Toaster`'s); a maintainer's decision keeps one name for the same "×" across the modal family (and
   shadcn/ui's `SheetContent`). `tests/api.rs` lists it in `NAMES`, beside `DialogContent`'s.
5. **Header and footer padded, the panel not.** As shadcn/ui's `Sheet`: the body between them runs to the panel's
   edges (a list, a navigation, a full-width image), and pads itself where it is text or fields.
6. **The footer is a column, its first button on top**, at the panel's bottom: a narrow side panel has no room for a
   row of buttons, and its primary action reads first.
7. **The title is 16 (`text-base`)**, not a dialog's 18: a panel at an edge is a part of the screen, not a window of
   its own, and its header is closer to a page section's.
8. **One `sheet-duration` (300)** for the overlay and the panel, in and out: a larger move than a dialog's zoom takes a
   little longer.
9. **Physical edges.** `left` and `right` do not swap in a right-to-left layout, as NSH's `Placement` does not.
10. **On a phone, `nsh/base`'s `Sheet`'s placement.** A side or bottom panel stands on the software keyboard by its
    lift (its height less the bottom safe area, which the panel pads by either way), so its content ends right above
    the keyboard; it clears the keyboard for what the app pads by `env(keyboard-inset-height)`; a bottom panel is at
    most the window's height below the top safe area, so its header and "×" stay on the screen.
11. **`SheetHeader`'s room for the "×" follows `sheet-close-offset`**, so a theme that moves the "×" in does not put it
    over a long title. `DialogHeader` still leaves `dialog-padding`'s room, as before: a change there is `Dialog`'s.
12. **The "×" is a host's to leave out, with `sheet-close-button-visible`** ([tokens.md](../tokens.md), "Host
    conventions"). shadcn/ui's sheets and Material 3's modal side sheets show a close button; Apple's sheets close
    with Cancel and Done buttons in their toolbar and, on iOS, a vertical swipe
    ([Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets), "Anatomy", "iOS, iPadOS"), and
    Material 3's bottom sheets with a swipe or the back gesture. `showCloseButton={false}` takes the "×" away;
    `true`, the default, leaves it to the token (api-design.md D6), as `DialogContent`'s.
13. **`closeOnSwipe` on `Sheet`, default false, bottom only.** `nsh/base`'s name, type, default, place (the root,
    with the other ways to close) and release rule (A1), so a sheet closes alike in both; default false keeps every
    existing sheet as it was. It acts at the bottom alone, as `nsh/base`'s: a side panel's horizontal swipe is the
    platform's back gesture. A closing swipe reports `onCancel` first, as `nsh/base`'s does. A swipe is a choice of
    each sheet (a list to pick from, not a form that would lose its input), not a host token.
14. **`grabber` on `SheetContent`, drawn only where a swipe closes the sheet.** A grabber promises a drag, so it shows
    only at the bottom of a sheet with `closeOnSwipe`; elsewhere `grabber` draws nothing. It is on the content, the
    part that draws it and owns `side`. With no detents it adjusts nothing, so it is decorative and hidden from
    screen readers (they close the sheet with Escape, back or the "×"), not `nsh/base`'s adjustable handle. It sits in
    a band as tall as `sheet-padding` that takes the panel's gap's place, so the header's own padding separates it
    from the title, with no new spacing token.
15. **`sheet-footer-layout` takes `dialog-footer-layout`'s values, its own default.** One set of choices across the
    modal family; a sheet's default is 3, the column it always had (Decisions 6), where a dialog's is 0. In a sheet a
    column has its first button on top (its primary action reads first), as before; a row keeps the written order.
    The gap stays `sheet-footer-gap`.
16. **Radius and floating are tokens whose defaults draw nothing new.** `sheet-radius` 0 and `sheet-float-max-width`
    0 keep the square, edge-to-edge panel; a host sets them for a phone's look. Floating is decided by the platform
    (a touch screen in a regular horizontal size class, read in a binding so a window resized across it follows),
    not by the app, as Apple's and Material 3's bottom sheets keep a width limit on large screens. The panel does not
    clip to its corners: a clip would also clip its shadow on iOS.

## Open questions

- **Logical edges** (`start` / `end`, swapping in a right-to-left layout): NSH's `Placement` has none; a
  `SheetPlacement` of its own could add them later, as a widening of the type.
