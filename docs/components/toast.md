# Toast

Status: implemented (P2). Brief messages that appear at a corner of the window, stack, and go by
themselves: "Event created", "Copied", a failed upload with "Retry".

Two exports: `Toaster`, placed once, draws the toasts; `toast(..)`, called from anywhere, shows one. A modal of the
app's own places a `ToasterOutlet`, so the toasts show above it.

## Usage

- The result of an action the user started and can ignore: saved, copied, sent, failed (with "Retry"), deleted
  (with "Undo").
- Progress of background work that the user may want to see end: a loading toast replaced by its result.
- Search terms: toast, snackbar, notification, flash message.

## When not to use

| Need | Use instead |
|---|---|
| An answer is required before going on | `AlertDialog` |
| An error tied to a field or a form | The field's error line (P3's `Field`) |
| A persistent state of the page (offline, read-only) | A notice in the page ([`Alert`](alert.md)) or a `Badge` |
| A system notification outside the app's window | NSH's notifications module, not this |
| Information the user must not miss: toasts go by themselves and are easy to miss | Put it in the interface |

## Built on

`nsh/base`'s toast pieces (`crates/nsh-base/src/toast/`), which NSH leaves the imperative layer and the look to a
styled library (`docs/dev/components.md` "Toasts"; NSH's gallery builds its own the same way):

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| `ToastManager` | Ordered storage and the lifecycle of each toast: entering, present, ending, removed; `visible(limit)`, `push`, `dismiss`, `dismissAll`, `advance(now, paused)`. Its timeouts are not used (NSH gaps 7) |
| `ToastStack` | Measures the toasts and lays them out from the placement's edge, the newest nearest it: collapsed, overlapping layers `toast-stack-peek` (12) apart, each 5% narrower, 3 shown, the content of those behind the newest hidden by the library (NSH gap 6); expanded (pointer over it, a finger down on it), a list `toast-stack-gap` (12) apart; arrivals, departures and expansion move with springs (`ToastMotion`); `onExpandedChange` pauses the timeouts |
| `Toast` | The semantic root (role `alert`), read once by screen readers as it shows (`accessibilityLabel`); `transitionStatus` with `startingClass` / `endingClass` / `swipingClass` for the entrance and exit; a swipe toward `swipeDirection` past 50 points, or a flick, asks to dismiss it |
| Terminal | Only the newest toast, on the status line; nothing stacks or moves |

What this library adds: the global queue behind `toast()` (per surface), the `Toaster` that places the stack and
draws each toast (icon, title, description, action and cancel buttons, close button), the look, the motion classes,
each toast's time (counted here, NSH gaps 7), the answer (`toast()` resolves with the button that closed it) and the `Toaster`'s exit-start
events (`onDismiss`, `onAutoClose`).

### How `toast()` reaches the `Toaster`

- The queue is a surface global (`nsh_core`'s `global`, as `labels`' translator): one `ToastManager` per app
  surface, the content of each toast by id, and the pending answers. `toast()` pushes to it and works from anywhere
  in the app's runtime (a component, a listener, a task, JS).
- `Toaster` reads the global and renders `manager.visible(visibleToasts)`. While a toast is mounted it advances the
  lifecycle on a 50 ms timer (`nsh/base`'s pattern), and stops when the queue is empty.
- Every toast's time is paused while any of these holds (`paused` in `Toaster`, a `computed` over them):

  | Condition | Source | Platforms |
  |---|---|---|
  | The stack is expanded (pointer over it, a finger down on it) | `ToastStackState::is_expanded()` | all |
  | The keyboard focus is in the stack (a toast's button reached with Tab) | `on_focus_in` / `on_focus_out` on the stack's overlay | all |
  | The app is out of sight (windows minimized, covered or hidden; a hidden browser tab) | `lifecycle() == Lifecycle::Background` | all |
  | The `Toaster`'s window does not have the keyboard focus (another window or app in front) | `window_state()` is `Some` with `focused == false` | desktops (`window_state()` is `None` elsewhere) |

- A change of any condition advances the lifecycle once at that moment (`tick(now)`), so the time counted is
  the time nothing paused it, not rounded to a tick. The keyboard focus is followed on the stack's overlay, wherever
  it is drawn (the page or the topmost dialog); a stack moved or removed with the focus inside no longer holds it.
- A toast's time is counted by the library, not by `nsh/base`'s manager (NSH gaps 7). It runs while the toast is drawn
  (one of the newest `visibleToasts`), is fully in and nothing above pauses it, and starts over when the toast is
  shown again by `id`; when it runs out, the toast's exit starts (`onAutoClose`). A toast waiting behind the drawn
  ones keeps what is left of its time for when it shows, so it does not go as soon as it shows. The remaining-time
  bar reads the same count.
- Toasts pushed before a `Toaster` is mounted wait in the queue and show once one is; their default time is
  `toast-duration`'s default (4000), as the `Toaster`'s `duration` is not known yet. A second `Toaster` logs a
  warning in development builds and draws nothing.
- The lifecycle's ticks that change nothing on screen notify nothing: the queue tells its readers only when a toast
  is added, changes phase or goes.

### Above dialogs

A toast must show above an open dialog (a message the user must not miss), but NSH's overlays show in their
root view and a dialog is a native layer above the page's. So the stack is drawn where the topmost layer is:

- No dialog of this library open: the `Toaster` draws its stack in an overlay of the page (its root view).
- While `Dialog` / `AlertDialog` of this library are open, the topmost one draws the stack inside its modal (an
  overlay in the modal's root view), and the `Toaster`'s own draws nothing. The library keeps the open modals in a
  surface global, newest last; a modal draws the outlet while it is last.
- A dialog (and a `Sheet`) leaves that list as its exit ends, not when its content is torn down: a content made in
  TSX goes when the engine next runs, which may be seconds later, and until then its outlet would keep the stack in a
  modal that is gone, drawn nowhere (a `SheetClose` that shows a toast as it closes the sheet: the toast did not show
  until something else woke the engine). So the stack stays above the dialog while it fades out and goes back to the
  page in the same update as the modal.
- A `Dialog` with `toasts={false}` (a command palette at the window's top, whose field the stack would cover) does not
  join that list: the stack stays where it would be without it, in the dialog under it or on the page, under its
  overlay. A test opens one over the page and over another dialog and checks where the stack is drawn.
- Moving the stack rebuilds its toasts under the new parent; `nsh/base`'s `Toast` does not read a moved toast again
  (its test covers "a stack drawn in the topmost modal"). A toast moved during its entrance starts its entrance again.
- The toasts read the `Toaster`'s `ThemeScope`, not the dialog's: the `Toaster` publishes its drawing of the stack
  with its scope captured, and the outlet provides that scope again. A test opens a dialog in another scope, shows a
  toast from it and checks that the toast is drawn inside the modal, once, in the `Toaster`'s scope, and that it
  moves back to the page as the dialog closes.
- Unmounting the `Toaster` while a modal draws the stack: the modal's outlet drops the stack (`ToasterSlot.draw` is
  `None`); the queue (a surface global) keeps its toasts; a `Toaster` mounted again draws them in the topmost modal.
  The stack's cleanup can run after the `Toaster`'s owner is disposed, so it clears the `Toaster`-owned `focused`
  signal with `try_set`. Test: `a_toaster_taken_down_under_a_dialog_takes_its_stack_without_a_panic`.
- A modal the app draws itself (`nsh/base`'s `Dialog` or `Sheet` with the app's own content, a panel of its own
  design) places a `ToasterOutlet` in its content and takes the stack the same way: the outlet joins the same list of
  open modals, and while it is the newest it draws the stack (in the `Toaster`'s scope) and the `Toaster`'s own
  draws nothing. The outlet is out of the modal's layout (absolutely placed, no size, `pointer-events: box-none`), so
  it adds no gap and covers nothing; its overlay is in the modal's root view. A test opens `nsh/base`'s `Dialog` with
  an outlet and checks the same as the library's dialog, and that the outlet takes no room.
- Modals neither of the library nor with an outlet (`nsh/base`'s `Select` as a sheet on a phone, a modal the app has
  not given an outlet) are not known to the library: a toast shows under them. See NSH gaps 1.

## API

### Exports

| Export | TSX | Rust | Description |
|---|---|---|---|
| `Toaster` | `<Toaster />` | `toaster()` | Draws the toasts; place it once, at the app's root |
| `toast` | `toast(title, options?)` | `toast(title)…show()` | Shows a toast; resolves once it is gone, with the button that closed it |
| `dismissToast` | `dismissToast(id?)` | `dismiss_toast(id)` | Closes the toast `id`, or every toast without one; its exit runs. From TSX it takes effect with the UI's next update, in order with what the app did before it (a `toast()` just before it shows first, then is closed), wherever it is called (a handler, an effect, a timer) |
| `ToasterOutlet` | `<ToasterOutlet />` | `toaster_outlet()` | Where a modal of the app's own draws the toasts while it is open; place it once in the modal's content ("Above dialogs") |

### `toast(title, options?)`

TSX: `toast(title: string, options?: ToastOptions): Promise<{ action: string | null }>`.

| Option | Type | Default | Description |
|---|---|---|---|
| `id` | `string` | a new one | Names the toast. Showing one with the `id` of a toast still shown changes that toast in place (a loading toast becoming its result) and starts its time over |
| `description` | `string` | — | A second line under the title |
| `kind` | `"default"` \| `"success"` \| `"info"` \| `"warning"` \| `"error"` \| `"loading"` | `"default"` | The icon before the text (`toast.success(…)` and the others elsewhere); `"loading"` spins and never times out |
| `duration` | `number` (ms) | `Toaster`'s `duration` (4000) | How long it stays; `Infinity` until dismissed. Paused under the conditions of "How `toast()` reaches the `Toaster`": stack expanded, keyboard focus in it, app out of sight, its window not focused |
| `action` | `{ id: string, label: string }` | — | A button after the text (`Button` `xs`, default variant); a press closes the toast and resolves `{ action: id }` |
| `cancel` | `{ id: string, label: string }` | — | A secondary button before the action (`Button` `xs`, secondary); a press closes it and resolves `{ action: id }` |
| `closeButton` | `boolean` | as its `Toaster` | `false`: no "×" at its corner; left out or `true`, as its `Toaster`'s `closeButton` and `toast-close-button-visible` say. It can take the "×" away, never add one the host leaves out (Decisions 21) |
| `timer` | `boolean` | `Toaster`'s `timer`; left out there too, shown when the toast has an `action` or a `cancel` | The remaining-time bar along its edge; never on a toast that does not time out (`loading`, `Infinity`) |
| `accessibilityLabel` | `string` | its title, then its description | What screen readers read as it shows, and the toast's name; the text shown is unchanged. To add words that are not shown (a shortcut, a hint), give the whole sentence: `"Message archived. Press Z to undo."` |
| `testID` | `string` | — | The id UI tests find the toast (its `alert`) by |
| `actionTestID` | `string` | — | The id UI tests find its action button by |
| `cancelTestID` | `string` | — | The id UI tests find its cancel button by |
| `closeTestID` | `string` | — | The id UI tests find its "×" by |

The promise resolves with `{ action: null }` when the toast goes any other way (its time ran out, a swipe, the "×",
`dismissToast`). Every call that showed or changed the same `id` resolves with the same answer.

A toast shown again by `id` with other test ids is drawn anew (its entrance runs again): an element's test id is set
as the element is made.

Where the API differs from the common toast API (`toast.success(…)`, `onClick` callbacks), and why:

- **`toast.success(…)` and the others are `kind`**: an nshm exports functions and modules, and a function with
  methods of its own (`toast` callable and `toast.success`) is not one of them (see NSH gaps 2). `kind` is the
  option NSH's own gallery toast uses.
- **Buttons answer with an `id` instead of an `onClick` callback**: a JS callback kept by Rust to be called later
  from a press is not how NSH crosses the boundary (the library's `setTranslator` calls its function only during the
  call); the answer is a promise, as `nsh/base`'s `AlertDialog.show` resolves `{ action }`. An app awaits it:
  `const { action } = await toast("Deleted", { action: { id: "undo", label: "Undo" } }); if (action === "undo") …`.
  The promise resolves after the exit (~200 ms). To act at the press, use the `Toaster`'s `onDismiss` (Events).
- **No `toast.promise`**: write it with `id` (`toast("Saving…", { id, kind: "loading" })`, then
  `toast("Saved", { id, kind: "success" })`).
- **No rich colors, `invert`, JSX content or `unstyled`** in P2: one look, colored by the theme. A toast of the
  app's own layout is `nsh/base`'s `Toast`.

Coming from the common toast API:

| Common API | This library |
|---|---|
| `<Toaster position="top-center" />` | `toast-placement` 1, in the host's theme or a `ThemeScope` around the `Toaster`: where the stack is is the host's (Decisions 21) |
| `<Toaster offset={{ top: 72 }} />` (`offset`: number, string or per-side object; `mobileOffset`) | `<Toaster offset={{ top: 72 }} />`, per-side object in points only; the touch default stays `toast-offset`'s (Decisions 20) |
| `toast("Saved", { description })` | The same |
| `toast.success("Saved")`, `.error`, `.warning`, `.info`, `.loading` | `toast("Saved", { kind: "success" })`, … |
| `toast("Deleted", { action: { label: "Undo", onClick: undo } })` | `const { action } = await toast("Deleted", { action: { id: "undo", label: "Undo" } }); if (action === "undo") undo();` |
| `toast(…, { onDismiss, onAutoClose })`; `action.onClick` at the press | `<Toaster onDismiss={({ id, action }) => …} onAutoClose={({ id }) => …} />` (Events, Decisions 18) |
| `toast.dismiss(id)` | `dismissToast(id)` |
| `<Toaster icons={{ error: <CircleX /> }} />` | `<Toaster renderIcon={({ kind }) => …} />` (Decisions 17) |

Rust:

```rust
let answer = toast("Event created")
    .description("Sunday, December 03, 2023 at 9:00 AM")
    .kind(ToastKind::Success)
    .action("undo", "Undo")
    .show();                               // a `ToastAnswer`: awaited, `ToastResult { action: Option<SharedString> }`
spawn(async move {
    if answer.await.action.as_deref() == Some("undo") { undo() }
});
dismiss_toast(Some("upload"));
```

Builder methods: `id`, `description`, `kind`, `duration(Option<Duration>)` (`None`: until dismissed), `action(id,
label)`, `cancel(id, label)`, `close_button(bool)`, `timer(bool)`, `accessibility_label`, `test_id`,
`action_test_id`, `cancel_test_id`, `close_test_id`, then `show()`. Dropping the answer does not dismiss the toast.
`ToastAnswer` is `IntoFuture`, not a `Future` itself, so a toast shown for its message alone is a plain statement
(`toast("Copied").show();`) without an unused-future warning.

### `Toaster` props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `offset` | `offset` | `ToastOffset`: `{ top?, right?, bottom?, left?: number \| null }` (points) | `{}` | The stack's distance from each window edge, inside the safe area. A side given replaces `toast-offset` for that side; a side left out keeps `toast-offset`. Reactive: a change moves the mounted stack (Decisions 20) |
| `visibleToasts` | `visible_toasts` | `number` (`u32`) | `3` | How many are mounted at once; older ones wait, their time standing still until they show |
| `duration` | `duration` | `number` (ms; Rust `Option<f64>`) | `toast-duration` (4000) | The default time a toast stays |
| `closeButton` | `close_button` | `boolean` | `true` | `false`: no toast shows the "×"; `true`: as `toast-close-button-visible` says (none, by default). It can take the "×" away, never add it (Decisions 21) |
| `timer` | `timer` | `boolean` (Rust `Option<bool>`) | left out: shown on toasts with a button | `true`: every toast that times out shows the remaining-time bar; `false`: none does. A toast's own `timer` wins |
| `renderIcon` | `render_icon` | `(icon: ToastIcon) => element` / `Renderer<ToastIcon>` | — | A kind's icon in place of the library's, given `{ kind }`, for the kinds that have one (`success`, `info`, `warning`, `error`); the library still sizes and places it. A loading toast keeps the spinner (Decisions 17) |
| `class` / `style` | `class` / `style` | | | The stack |
| `toastClass` / `toastStyle` | `toast_class` / `toast_style` | | | Each toast's box |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | | | The kind's icon |
| `titleClass` / `titleStyle` | `title_class` / `title_style` | | | The title text |
| `descriptionClass` / `descriptionStyle` | `description_class` / `description_style` | | | The description text |
| `actionClass` / `actionStyle` | `action_class` / `action_style` | | | The action button |
| `cancelClass` / `cancelStyle` | `cancel_class` / `cancel_style` | | | The cancel button |
| `closeClass` / `closeStyle` | `close_class` / `close_style` | | | The "×" button |
| `timerClass` / `timerStyle` | `timer_class` / `timer_style` | | | The remaining-time bar (its fill, its height); its scale and transition are the library's |

Each part (`toast`, `icon`, `title`, `description`, `action`, `cancel`, `close`, `timer`) has the conventions' `<part>Class` /
`<part>Style`. The appearance is the `ThemeScope` (or the app's), the offset and the gap are tokens; rich colors, an
always-expanded stack, `invert`, a hotkey and a text direction are not offered (see "Decisions" and NSH gaps 3).

### `ToasterOutlet` props

None of its own. Host props (`testID`) reach its root, an empty view out of the modal's layout.

### Events

Both are emitted by the drawing `Toaster` when a toast's exit starts, once per toast, synchronously, after the queue
is updated (a listener may call `toast()` or `dismissToast()`), and before that toast's `toast()` promise resolves
(after the exit, ~200 ms). `id` is the toast's `id`, or the generated `toast-<n>` when it was shown without one.

| TSX | Rust | Payload | Emitted for |
|---|---|---|---|
| `onDismiss` | `on_dismiss`, `ToasterEvent::Dismiss` | `ToastDismiss { id: string, action: string \| null }` | Its `action` or `cancel` button (`action` = that button's `id`); the "×", a swipe, `dismissToast(id)`, `dismissToast()` (`action` = `null`) |
| `onAutoClose` | `on_auto_close`, `ToasterEvent::AutoClose` | `ToastAutoClose { id: string }` | Its time running out |

| Trigger | Event | `toast()` resolves with |
|---|---|---|
| `action` / `cancel` pressed | `onDismiss({ id, action: <button id> })` | `{ action: <button id> }` |
| "×", swipe, `dismissToast` | `onDismiss({ id, action: null })` | `{ action: null }` |
| Time ran out | `onAutoClose({ id })` | `{ action: null }` |
| Already exiting, dismissed again | none | unchanged |
| Shown again by `id` (changed in place) | none | the same answer for every call |

Not emitted: by a second `Toaster` (it draws nothing), or when no `Toaster` is mounted. Nothing on
`ToasterOutlet`.

```tsx
<Toaster
  onDismiss={({ id, action }) => { if (action === "undo") undoDelete(id); }}
  onAutoClose={({ id }) => markExpired(id)}
/>
```

```rust
toaster()
    .on_dismiss(move |e: &ToastDismiss| { /* e.id, e.action */ })
    .on_auto_close(move |e: &ToastAutoClose| { /* e.id */ })
```

### Parts

```
Toaster
└─ overlay                       at the placement's edge: per side, `offset`'s value or `toast-offset`, plus the safe area; pointer-events box-none
   └─ stack (nsh/base ToastStack) `toast-width` wide; `class` / `style`
      └─ toast (nsh/base Toast)    a row; `toastClass` / `toastStyle`
         ├─ timer clip             absolute over the box, the box's inner corners, clipping; hidden from accessibility
         │  └─ timer               the remaining-time bar at the placement's edge (`timerClass`)
         ├─ icon                   the kind's icon (`iconClass`; the app's with `renderIcon`)
         ├─ content                a column: title (`titleClass`), description (`descriptionClass`)
         ├─ cancel                 Button xs secondary (`cancelClass`; `cancelTestID`)
         ├─ action                 Button xs default (`actionClass`; `actionTestID`)
         └─ close                  the "×", last in the row at the top-end corner (`closeClass`; `closeTestID`)

ToasterOutlet                    in a modal of the app's own: absolute, no size, out of its layout
└─ overlay …                     the stack as above, while the outlet is the newest open modal
```

The toast's root (`nsh/base`'s `Toast`, the `alert`) takes the toast's `testID`.

## Variants and sizes

No `variant` and no `size`: one look, with `kind` changing only the icon (no colors per kind: a toast's words carry
its kind, and the theme's colors stay calm).

### Look

A toast is a popup surface (`popover`, `popover-foreground`, `border`) with `radius-lg` corners.

| Part | Look |
|---|---|
| toast | A row centered vertically (at its top while `toast-align` is 1), gap `toast-gap` (12) between the icon, the content and the buttons, padding `toast-padding-x` at the start and end and `toast-padding-y` above and below (both `toast-padding`, 16), as wide as the stack (`toast-width`, 356; as wide as its content between `toast-min-width` and `toast-max-width` while `toast-fit` is 1); fill `toast` (`popover`), text `toast-foreground` (`popover-foreground`), 13 (`toast-font-size`); border `border-width` × `toast-border`; corners `toast-radius` (`radius-lg`, 10); shadow tier `toast-shadow` (3, `md`) |
| icon | lucide `circle-check` / `info` / `triangle-alert` / `octagon-x` / `loader-2`: `toast-icon-size` (16) in a 16 box at the padding's edge (no margins of its own), the text color; with `renderIcon`, the app's content centered in that box (its own size and color); `"loading"` draws `Spinner`'s arc instead, stretching and shrinking as it turns (it keeps turning with reduced motion, and stops while the app is out of sight or pauses the library's loops, as `Spinner`) |
| content | A column, gap `spacing` (4) between the title and the description, `flex: 1`, shrinkable (`min-w-0`) |
| title | `toast-title-font-weight` (`font-weight-medium`, 500), line height from foundation (13 → 18) |
| description | Regular, line height 18, color `toast-description-foreground` (`muted-foreground`: see Decisions 3) |
| action | The library's `Button` `size="xs"` `variant="default"` (24 high, 8 padding, 12 / medium), pushed to the end (`ml-auto` when it is the first button) |
| cancel | `Button` `size="xs"` `variant="secondary"`; the cancel and the action are a row of their own, `spacing × 2` (8) apart (Decisions 11) |
| close | A 20 square (`toast-close-size`), no border or fill, corners `radius-sm`, `x` icon 14 in `toast-description-foreground`; last in the row, `toast-gap` after the buttons, at the top-end corner: centered on the first line of the text, its end pulled `spacing` (4) into the padding so the glyph lines up with the padding's edge (Decisions 13); under the pointer the fill turns `accent` and the icon `toast-foreground` |
| timer | A bar `toast-timer-height` (2) high along the toast's edge on the placement's side (the bottom edge of a bottom stack, the top edge of a top one), just inside the border, filled `toast-timer`; the full width when the time starts, shrinking toward the inline start (the left, the right in a right-to-left layout) at a constant pace to nothing as the time runs out. It is clipped by the toast's inner corners (`toast-radius` less `border-width`), so its ends follow the curve. No track: the toast's fill is what is left |

The action and cancel are the library's buttons (corners `button-radius`, 8; colors `primary` / `secondary`), so a
brand theme colors a toast's action as its other main buttons; the shadow is the library's tier 3 (`md`).

### Placement and geometry

| | Pointer (desktop) | Touch, or a window narrower than 600 |
|---|---|---|
| Stack width | `toast-width` (356); `toast-max-width` while `toast-fit` is 1 | The window less the left and right offsets (the phone layout) |
| Toast width | The stack's; while `toast-fit` is 1, its content's, between `toast-min-width` and `toast-max-width`, at the placement's side of the stack | The stack's; while `toast-fit` is 1, its content's (as above, and no wider than the window less the offsets), centered |
| From the edges | Per side: `offset`'s value, else `toast-offset` (24 with a pointer, also on a narrow window); plus the safe area | Per side: `offset`'s value, else `toast-offset` (16); plus the safe area |
| Horizontal place | The placement's (left, center, right) | Centered (full width) |
| Collapsed / expanded | `nsh/base`'s stack: 3 layers `toast-stack-peek` (12) apart, each 5% narrower; expanded under the pointer, a list `toast-stack-gap` (12) apart | Expanded while a finger is down on it |

`ToastMotion` is `nsh/base`'s default toast motion (400 ms springs, 200 ms exit, scale step 0.05, 3 shown) with the
peek and the gap from `toast-stack-peek` and `toast-stack-gap` (12 each, one content group's gap, on the spacing
scale).

### Motion

| | |
|---|---|
| Entrance | `toast-motion` 0 (the default): `startingClass="opacity-0 translate-y-full"` (`-translate-y-full` at the top), `transition-all` over 400 ms (the stack's `ToastMotion` duration). `toast-motion` 1: `startingClass="opacity-0 -translate-y-full scale-[0.8]"` at every placement, on a spring (a 400 ms response, damping ratio 0.75: it overshoots a little) |
| Exit | `toast-motion` 0: `endingClass="opacity-0 translate-y-full"` (`-translate-y-full` at the top), over the stack's exit (200 ms). `toast-motion` 1: `endingClass="opacity-0 -translate-y-full scale-[0.8] duration-200 ease-out"`, without the spring |
| Swipe | Follows the finger, out past the threshold: `nsh/base`'s swipe; `swipingClass="transition-none"` |
| Reduced motion | No starting / ending classes: toasts show and go at once; the stack's layers are set at once (`nsh/base`'s, see NSH gaps 4) |
| Remaining-time bar | One linear transition of its horizontal scale, from what is left to nothing over the time left, started when the toast is fully in (its time starts then) and again as the stack collapses; while paused it stands at what is left; a toast changed in place by `id` fills it again over `duration` (150) and it starts again once the toast is in. With reduced motion there is no bar (Decisions 8) |

`toast-animate: 0` turns the entrance and exit off.

Swipe direction: right for `*Right`, left for `*Left`, down for
`bottomCenter`, up for `topCenter`; on touch screens, down at the bottom and up at the top.

## States

| State | Look |
|---|---|
| Entering / exiting / swiped | "Motion" |
| Expanded stack | `nsh/base`'s layout; timeouts paused |
| "×" hover | Fill `accent`, icon `toast-foreground` (pointer only) |
| "×" focus-visible | Icon `toast-foreground` and the focus ring (`ring` at `ring-width` and `ring-opacity`, outside it), as the dialog's "×" |
| Behind the newest, collapsed | Content hidden (NSH gaps 6); its buttons and "×" out of the Tab order and, with its text, hidden from screen readers |
| Buttons | `Button`'s states |
| Loading | The spinning icon; no timeout until changed to another kind, so no remaining-time bar |
| Time running | The remaining-time bar shrinks (toasts with a button, or `timer`) |
| Paused (stack expanded, keyboard focus in it, app out of sight, window not focused) | The bar stands still at what is left; every toast's time stands still |
| Changed in place (`id`) | The bar fills again; the time starts over once the toast is in |

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Where | A corner (default bottom right), 356 wide | Full width less 16, at the placement's top or bottom |
| Pause | Pointer over the stack (expands it), the keyboard focus in it, or its window not focused; the remaining-time bar stops | A finger down on it (expands it); the bar stops |
| Dismiss | "×", a button, a swipe with the mouse, its time | A swipe, "×", a button, its time |
| Hit areas | Buttons 24 high | The buttons take their touch heights (`control-height-touch-xs`, 32) and hit slop; the "×" gets a hit slop to 44 |

Android's Snackbar and iOS's banners sit at the bottom and the top of a phone, full width; the phone layout
matches them.

## Accessibility

- Each toast is an `alert` and is read once as it shows: title, then description (`nsh/base`'s announcement), on
  every platform. `accessibilityLabel` replaces what is read (and the alert's name), as WAI-ARIA lets a live
  region's accessible name differ from its visible text: words that are not shown, such as a shortcut ("Press Z to
  undo") or a description kept off screen, go in the sentence the app gives.
- A toast changed in place by `id` (a loading toast becoming its result) stays mounted, so `nsh/base`'s `Toast`
  does not read it again; the library reads its new words once, as a live region reads its changed text. Shown
  again with the same words, it is not read again (nothing changed on screen); moved into or out of a dialog, it is
  not read again either.
- Its buttons are reachable by Tab where the stack's overlay is in the Tab order (after the page's content, or the
  dialog's). A hotkey to jump to the toasts is not offered (NSH gaps 3). While the stack is collapsed only the
  newest toast's buttons are: those of the layers behind it, whose content is hidden, are out of the Tab order and
  hidden from screen readers with their text, so Tab never stops on a button nobody sees and Return never presses
  one. They come back as the stack spreads out under the pointer or the toasts in front go (NSH gaps 8).
- The "×" is a `button` named "Close" (`labels`, shared with `Dialog`).
- A toast with an action stays long enough to reach: an action toast's default `duration` is still 4000;
  apps give important actions `Infinity` or a longer time. Once reached, it stays: every toast's time stands still
  while the keyboard focus is in the stack, so a toast never goes from under the focus, and runs again once the focus
  leaves. The time also stands still while the app is out of sight and while the `Toaster`'s window does not have the
  focus, when nobody is reading it.
- The remaining-time bar is decorative: hidden from accessibility (`accessible(false)`,
  `accessibilityElementsHidden`), no role, no live value. A screen reader hears the toast once as it shows, and
  reaching its buttons expands the stack only for a pointer or a finger; a bar that announced its value would
  interrupt what the user is doing for something the time itself already decides. Apps whose action matters give it
  a longer `duration`, as above.
- The bar does not change the timing: a toast goes when its time runs out whether the bar is shown or not.
- Escape does not dismiss toasts (Escape belongs to the dialog or popup in front): the stack's
  `closeOnEscape` is false.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:toast -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `toast` | color | `popover` |  |
| `toast-foreground` | color | `popover-foreground` |  |
| `toast-border` | color | `border` |  |
| `toast-description-foreground` | color | `muted-foreground` |  |
| `toast-radius` | length | `radius-lg` | 10 |
| `toast-shadow` | number | `3` | 3 |
| `toast-width` | length | `356` | 356 |
| `toast-padding` | length | `spacing × 4` | 16 |
| `toast-gap` | length | `spacing × 3` | 12 |
| `toast-font-size` | length | `13` | 13 |
| `toast-icon-size` | length | `16` | 16 |
| `toast-close-size` | length | `20` | 20 |
| `toast-stack-gap` | length | `spacing × 3` | 12 |
| `toast-stack-peek` | length | `spacing × 3` | 12 |
| `toast-offset` | length | `pointer_touch(spacing × 6, spacing × 4)` | 24 (touch 16) |
| `toast-duration` | number | `4000` | 4000 |
| `toast-animate` | number | `1` | 1 |
| `toast-placement` | number | `5` | 5 |
| `toast-close-button-visible` | number | `0` | 0 |
| `toast-timer` | color | `primary` |  |
| `toast-timer-height` | length | `2` | 2 |
| `toast-padding-x` | length | `toast-padding` | 16 |
| `toast-padding-y` | length | `toast-padding` | 16 |
| `toast-title-font-weight` | number | `font-weight-medium` | 500 |
| `toast-fit` | number | `0` | 0 |
| `toast-min-width` | length | `toast-width` | 356 |
| `toast-max-width` | length | `toast-width` | 356 |
| `toast-motion` | number | `0` | 0 |
| `toast-align` | number | `0` | 0 |
<!-- /tokens -->
- `toast` and `toast-foreground` follow the popup surface (`popover`) but are the
  toast's own, so a theme can make toasts inverted or colored without touching popovers.
- `toast-radius` is `radius-lg`, one step rounder than a popover.
- `toast-width` and `toast-font-size` are fixed values (356, 13), not derived.
- A window narrower than 600 spans the stack across it (a fixed breakpoint); with a pointer it keeps the
  pointer's `toast-offset` (24), so a theme's offset holds there too (a fixed 16 would ignore the token).
- `toast-timer` is `primary`, the action button's fill, so the bar reads as the action's time and a brand theme
  colors both; `toast-timer-height` is a fixed 2, thin enough not to read as a progress bar of the toast's own
  task. A calmer bar is `toast-timer: var(--muted-foreground)`.
- `toast-placement` and `toast-close-button-visible` are a host's conventions (Decisions 21): `toast-placement` codes
  `ToastPlacement` in its order, 0 `topLeft`, 1 `topCenter`, 2 `topRight`, 3 `bottomLeft`, 4 `bottomCenter`, 5
  `bottomRight` (the default; another value is 5); `toast-close-button-visible` is 0 none (the default), 1 shown, 2 shown
  while the pointer is on the toast or the keyboard focus on the "×" (on a touch screen, shown).
- `toast-padding-x` and `toast-padding-y` default to `toast-padding`, so a theme that sets `toast-padding` alone
  changes both, as before; a phone app's wider, flatter toast sets the two apart.
- `toast-title-font-weight` is `font-weight-medium` (500), as before; it is read as a toast is made.
- `toast-fit` (0, the default; 1, as is any other value) makes a toast as wide as its content: never narrower than `toast-min-width` nor
  wider than `toast-max-width` (both `toast-width`, 356, so a theme that sets `toast-fit` alone draws toasts as wide
  as before). With a pointer on a wide window the stack is then `toast-max-width` wide and each toast sits at the
  placement's side of it (start, center, end); on a phone it is centered in the window, and both widths are capped at
  the window less the offsets, so there too a theme that sets `toast-fit` alone draws toasts as wide as before. Only
  the toast takes the pointer, not the stack's space beside it. A phone app's pill-shaped toast sets `toast-fit: 1`
  with a small `toast-min-width`.
- `toast-motion` is a host's convention (`ToastEntrance` in Rust): 0 `slide` (the default), in from the stack's edge
  with a fade; 1 `drop`, down from above and growing from 80 % on a spring, as a phone's alerts come in. Another value
  is 0. `toast-animate: 0` and reduced motion turn either off.
- `toast-align` (0, the default; 1, as is any other value) puts a toast's icon, text and buttons at its top rather than centered across it,
  for a toast whose description runs to several lines.

## Examples

TSX:

```tsx
import { Button, Toaster, dismissToast, toast } from "nsh-longbridge";

// Once, at the root of the app.
<Toaster />

<Button
  variant="outline"
  onPress={async () => {
    const { action } = await toast("Event has been created", {
      description: "Sunday, December 03, 2023 at 9:00 AM",
      action: { id: "undo", label: "Undo" },
    });
    if (action === "undo") undoCreate();
  }}
>
  Show Toast
</Button>

// A loading toast replaced by its result.
toast("Uploading report.pdf…", { id: "upload", kind: "loading" });
try {
  await upload();
  toast("Uploaded", { id: "upload", kind: "success" });
} catch {
  toast("Upload failed", { id: "upload", kind: "error", description: "Check your connection.", duration: Infinity, action: { id: "retry", label: "Retry" } });
}

dismissToast("upload");

// A retry: the bar shows how long "Retry" stays (it has an action).
const { action } = await toast("Message not sent", {
  kind: "error",
  description: "The connection dropped.",
  action: { id: "retry", label: "Retry" },
  duration: 8000,
});
if (action === "retry") resend();

// No bar on this one; a bar on a toast without buttons.
toast("Archived", { action: { id: "undo", label: "Undo" }, timer: false });
toast("Copied", { timer: true });
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{ToastKind, toast, toaster};

// At the root.
view().flex_1().child(app_content()).child(toaster())

// Anywhere in the app's runtime.
let answer = toast("Event has been created")
    .description("Sunday, December 03, 2023 at 9:00 AM")
    .kind(ToastKind::Success)
    .action("undo", "Undo")
    .show();
spawn(async move {
    if answer.await.action.as_deref() == Some("undo") {
        undo_create();
    }
});
```

## NSH gaps

1. **No layer above every modal (accepted as a known limitation).** NSH shows an overlay in its root view, and each modal is a native layer above;
   nothing floats above all of them. Workaround: the library's dialogs draw the stack while topmost ("Above
   dialogs"), and a modal of the app's own does the same with a `ToasterOutlet`; under a modal with neither (a phone
   sheet `nsh/base` opens for a `Select`) toasts stay hidden. A "top layer" overlay (above every modal of the surface,
   taking no focus) would remove the workaround and the outlet.
2. **No callable namespace.** An nshm exports components, functions and modules; `toast` cannot also have
   `toast.success`. Workaround: the `kind` option. If NSH's JS face allowed a module function with sub-functions,
   the `toast.success` spelling could be added without breaking.
3. **No app-wide hotkey to reach the toasts** (such as `alt+T` focusing the toaster region) and no landmark role for
   the region. Not offered; could be added with `keymap.bind` and a `focus()` on the newest toast's first button.
4. **Reduced motion and the stack's springs**: verified on NSH 0.7.0, `nsh/base`'s stack sets its layers' places at
   once with reduced motion (its springs run only without it), and its `Toast` counts as entered from the start, so
   no starting look shows; the library passes no starting or ending classes then. A test checks that a toast's
   first frame is its look with reduced motion (and its starting look without). No fallback is needed; it is
   undocumented in NSH, so a note there would keep it.
5. **Expanded by default**: `nsh/base`'s stack expands only for the pointer or a finger, so
   an always-expanded stack is not offered.
6. **Collapsed layers keep their own height.** The toasts behind the newest should take the newest's height and hide
   their content, so they read as cards behind it; `nsh/base`'s stack lays each layer out at its measured height. The
   library hides the content of the layers behind the newest while the stack is collapsed (fading in as it spreads out;
   a test guards it); a taller layer behind still peeks further. A collapsed height option on the stack would close the
   gap.
7. **The manager's timeouts run for toasts that are not drawn, and it does not tell a toast's remaining time.**
   `nsh/base`'s `ToastManager` counts down the timeout of every toast that is fully in, the ones waiting behind
   `visible(limit)` too (such a toast ran out unseen and went as soon as it showed), and keeps it private.
   Workaround: the library gives the manager no timeout and counts each toast's time itself, while the toast is drawn
   and fully in and the stack is collapsed, started over when it is shown again by `id`; it starts the toast's exit
   (`dismiss`) when the time runs out. Tests check that the bar runs out as the toast goes and that a toast that
   waited shows for its whole time. Timeouts in the manager that run only for the toasts `visible(limit)` draws, and a
   `remaining(id)` (and the total), would remove the library's count.
8. **The stack does not expand for the keyboard.** `nsh/base`'s stack expands under the pointer or a finger only,
   and takes no `expanded` from the app, so the keyboard focus in it cannot spread it out. Workaround: the layers
   behind the newest take no focus while it is collapsed (States), so a keyboard reaches the newest toast's buttons
   only. An `expanded` prop on the stack (or its expanding while the focus is in it) would let the keyboard reach
   every toast.

## Decisions

Settled in review.

1. **`toast()` resolves with an `id`** instead of taking callbacks (see "Departures").
2. **`kind` instead of `toast.success(…)`** (NSH gap 2).
3. **Description color `muted-foreground`**: the semantic role for secondary text, so the description follows the
   theme rather than a fixed grey.

4. **The action and cancel are the library's `Button`s** (radius 8, `primary` / `secondary`).
5. **Escape does not dismiss toasts.**
6. **Toasts move into the topmost library dialog** while one is open, and into a modal of the app's own that places a
   `ToasterOutlet`; under other modals they stay hidden (NSH gaps 1, accepted).
7. **The remaining-time bar shows by default on toasts with a button** (`action` or `cancel`) that time out. On
   such a toast the time is the window to act ("Undo", "Retry"), and without the bar the user cannot tell how long
   it stays; on a plain message ("Copied") the time only clears the screen, and a moving line would draw the eye to
   something that needs nothing. `timer` forces it on or off, per toast or for the `Toaster`. This adds a visual
   to existing action toasts in 0.1.x (no behavior or timing changes); `timer={false}` on the `Toaster` restores
   the old look.
8. **No bar with reduced motion.** NSH runs no transitions then, so a shrinking bar would have to be redrawn on
   every tick, which is the motion the user asked to avoid; a bar standing still would say the time is not
   running. The timeout is unchanged. (A spinner keeps turning because a still one looks stuck; a missing bar does
   not look broken.)
9. **The bar is on the placement's edge** (the bottom of a bottom stack): the opposite edge is where the layers
   behind peek out of a collapsed stack, and a line there would read as a seam between the cards. It shrinks toward
   the inline start, as reading order runs, with no track, inside the border, clipped by the inner corners.
10. **A transition, not a tick.** The bar is one linear transform transition per run (no layout, the renderer's own
    interpolation), restyled only when the toast is fully in, as the stack expands or collapses and when it is
    changed in place: nothing runs on the lifecycle's 50 ms timer for it, and a paused bar costs nothing.
11. **Three groups on the spacing scale**: the icon, the message and the buttons are distinct groups, `toast-gap` (12)
    apart, as gpui-kit's notifications (16 padding, a 12 column gap); the title and description are parts of one
    message (`spacing`, 4) and the two buttons closely related controls (8). The icon used to be pulled 3 out and
    pushed 4 in with margins of its own, around a 6 gap, so a toast with an icon started 3 points left of one without
    and its text 10 from the icon, both off the scale.
12. **The stack's distances are tokens on the spacing scale.** `nsh/base`'s default motion keeps collapsed layers and
    expanded toasts 14 apart; the library passes `toast-stack-peek` and `toast-stack-gap` (12 each) instead, so the
    expanded list is spaced as one content group and a theme can change both.
13. **The "×" sits inside the toast, at the top-end corner.** It used to be a bordered circle on the top-start
    corner, moved out over the border by 35% of its size: it covered the border and the corner radius, stood away
    from the title it closes and, on the start side, read before the message. Last in the row, it takes its own room,
    so it never covers the text or the buttons, and it mirrors with the layout direction.
14. **`ToasterOutlet` for the app's own modals.** Without it, a toast shown from a modal the app draws itself (a
    settings panel on `nsh/base`'s `Dialog`) is hidden under that modal, the very case "Above dialogs" exists for. The
    library's dialogs keep placing their outlet themselves. Named as a part of `Toaster` (X1); "outlet" is the
    common name of a place that draws content owned elsewhere. Not Radix's `Toast.Viewport`: that is the only place
    toasts show and carries the region's hotkey and label, while this one borrows the `Toaster`'s stack only while
    its modal is the newest. No props of its own: where the stack sits, its look and its scope stay the `Toaster`'s,
    so a toast does not change place or look as a modal opens.
15. **Test ids per part** (`testID`, `actionTestID`, `cancelTestID`, `closeTestID`): the toast and its buttons are
    made by the `Toaster`, so a UI test cannot give them ids as it gives its own views; R4's `<part>TestID`, as
    `nsh/base`'s `inputTestID`, one per part a test presses or reads. In the options, since each toast has its own.
16. **`accessibilityLabel` replaces the announcement.** One option covers both needs: replacing what is read and
    adding words that are not shown, as the app writes the whole sentence. `nsh/base`'s `Toast` reads its label alone
    as it shows, so an `accessibilityHint` would not be heard then. The name is the host prop's (R1, R3).
17. **`renderIcon`, not an `icons` map of elements.** An app with an icon set of its own (another stroke, a filled
    circle for errors) draws the kinds' icons itself, as the common toast API's `icons` lets it. A slot is one element
    placed once, and every toast of a kind shows the icon, several at once: so a render function, given what the icon
    is for (`{ kind }`, L2), called for each toast and again when a toast changes kind in place. The library keeps the
    box (`toast-icon-size`, at the padding's edge), so the text lines up with or without it. The loading spinner is
    not offered: its turning, its pause while the app is out of sight and its upright handover to the next kind are
    the library's (see the test that a loading toast changed in place stops turning). `ToastIcon` is
    `#[non_exhaustive]`, so it can gain a field (X5, V2).
18. **`onDismiss` / `onAutoClose` on the `Toaster`.** Sources:

    | Library | Exit-start callbacks | Where |
    |---|---|---|
    | Sonner | `onDismiss(toast)` (close button, swipe, `toast.dismiss`), `onAutoClose(toast)` (timeout); `action.onClick` / `cancel.onClick` at the press | per toast, in `toast()`'s options |
    | Base UI | `onClose()` at close start, `onRemove()` after the exit animation | per toast, `toastManager.add()` |
    | Radix | `onOpenChange(false)` before the exit animation | `Toast.Root` |

    Taken: Sonner's names and its split (timeout vs. the rest), both at exit start. Changed: on the `Toaster`
    with an `id` in the payload, not per toast, as buttons answer with an `id` (Decisions 1: no JS callbacks in
    `toast()`'s options); a button press is `onDismiss` with `action` set, in place of `action.onClick`. Not
    `onClose`: E2 reserves it for after a layer is gone. Payloads are `#[non_exhaustive]` (V2).
19. **Paused while the window is not focused.** Desktop only, no API. Same rule as Radix (`ToastViewport` pauses on
    `window` `blur`, resumes on `focus`) and Base UI (`ToastViewport` calls `pauseTimers()` on `window` `blur`).
    Sonner pauses on `document.hidden` only, which `lifecycle() == Background` already covers. Behavior change: a
    toast in a visible window that is not in front no longer times out until the window is focused again.
20. **`offset`, Sonner's per-side form.** Sonner's `<Toaster offset>` takes `number | string | { top?, right?,
    bottom?, left? }`; in the object form a side left out keeps the default (`assignOffset` in its source). Taken:
    the name and the object form, a side left out keeping `toast-offset`. Not taken: the number and string forms
    (D5, one type per value: give each side), and `mobileOffset` (the token already has a touch value).
    `ToastOffset`'s fields are `Option<f64>` (left out = `None`) rather than NSH's `EdgeInsets`, whose sides left
    out decode to 0. The safe area is added on top, as for `toast-offset`.
21. **Where the stack is and whether a toast has a "×" are a host's, with tokens** ([tokens.md](../tokens.md), "Host
    conventions"). Notifications sit at the top right on the desktops (macOS's Notification Center, Windows' toast
    notifications and gpui-kit's), at the bottom right in Sonner, at the top center on phones (iOS's banners) and
    at the bottom on Android ([Snackbar](https://m3.material.io/components/snackbar/guidelines)). Desktop
    notifications show their "×" only under the pointer (gpui-kit's notification, macOS's banners); Sonner's toasts
    and Material 3's snackbars have none by default. So `toast-placement` and `toast-close-button-visible` say it once for a
    host (api-design.md D6). Where the stack is is the host's alone: `Toaster` has no `placement` (api-design.md
    "Exceptions"), and an app that wants another place for a screen sets the token in a `ThemeScope` around its
    `Toaster`. The "×" a `Toaster`'s or a toast's `closeButton={false}` can take away, never add: `true`, the
    default, leaves it to the token. A toast that never times out therefore gives the user a button of its own (an
    action, a cancel) rather than counting on the "×". A "×" shown on hover is
    still focusable and shows while it has the keyboard focus; a touch screen, with no pointer to hover, shows it.
22. **How toasts come in is a host's, with a token** ([tokens.md](../tokens.md), "Host conventions"). Sonner and
    Material 3's snackbars slide a toast in from the edge it sits at, with a fade; iOS's banners come down from above
    the screen on a spring, wherever the app is. A screen has no reason of its own
    to pick one (api-design.md D6), so `toast-motion` has no prop, as `toast-placement`; a screen that needs the other
    sets the token in a `ThemeScope`. The Rust type is `ToastEntrance`, not `ToastMotion` (api-design.md A4):
    `nsh/base` already exports `ToastMotion`, the stack's timing this library passes on. It names the way out too,
    which is the way in reversed, without the spring.
23. **A toast's padding, title weight, width and alignment are a theme's look, not host conventions.**
    `toast-padding-x` / `-y`, `toast-title-font-weight`, `toast-fit` with `toast-min-width` / `toast-max-width`, and
    `toast-align` are sizes and alignment, like `toast-padding`; they neither draw nor leave out a part, nor change how
    a toast behaves, so they are plain tokens (tokens.md "Component tokens"). `toast-fit` and `toast-align` are
    switches (0 or not) rather than choices, since each has one alternative to the default.
