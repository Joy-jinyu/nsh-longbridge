# Tooltip

Status: implemented (P1). A hint bubble: a line of explanation beside an element while the pointer rests on it or the keyboard focus is on it.
The library's first popup.

## Usage

- The name of an icon button ("Refresh"), the full text of a truncated label, a control's shortcut (with `Kbd`).
- Search terms: tooltip, hint, hover hint.

## When not to use

- **Information the user must see**: tooltips hardly ever show on touch screens (see "Pointer and touch"), and screen
  readers may not read them. Write it in the interface, or use `Popover` for "tap to see more".
- Content with something pressable (a link, a button): a tooltip takes no pointer events, so it cannot be pressed. Use
  `Popover` or [`HoverCard`](hover-card.md).
- Several paragraphs, images, preview cards: [`HoverCard`](hover-card.md).
- Form validation errors: under the field (P3's Field), not in a tooltip.
- As the accessible name: an icon button's name goes in its own `accessibilityLabel`; the tooltip is for sighted users.

## Built on

`nsh/base`'s `Tooltip` (`crates/nsh-base/src/tooltip.rs`). This library adds the look and the motion; all behavior is
`nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Showing | After the pointer rests on the element for `delay` ms; leaving or pressing it hides the tooltip |
| Reading along | When the pointer leaves an element **whose tooltip showed** and enters another within 300 ms, that one shows at once (the core's fixed grace period), so the tools of a toolbar can be swept in turn; a press ends the grace period |
| Keyboard | Except on macOS and iOS, whose tooltips follow only the pointer (AppKit's `toolTip`), shows **at once** when the keyboard moves the focus to the element (Tab, an arrow, a shortcut, the app's `focus()` after a key) and hides when the focus leaves; focus from a click does not count (as `focus-visible:`), so the tooltip does not linger after a click, and neither does a focus before any input (an `autoFocus` at launch). Escape does not hide it: a shown tooltip binds no key (Decisions 6) |
| Position | On the element's `placement` side, flipped to the opposite side when only that one has room; aligned along the side by `align`; `offset` from the element and at least `margin` from the safe area's edges; above everything |
| Out of the way | Takes no pointer events (`pointer-events: none`); the element stays pressable and hoverable |
| Control | `open` / `defaultOpen` / `onOpenChange`, `disabled` |
| Entrance and exit | `startingClass` / `endingClass`: shown, it transitions from the starting look to its look; hidden, to the ending look, then unmounts; transitions are skipped when the user asks for reduced motion |
| Touch screens | No hover: it shows only when a hardware keyboard moves the focus to the element (not on iOS), otherwise only when the app sets `open` |
| Terminal | A line on the status line in the terminal's colors; this library's look does not apply |

### Why the trigger is a prop

Some libraries spell a tooltip as four pieces: `TooltipProvider > Tooltip > TooltipTrigger + TooltipContent`. In NSH a
tooltip is an **element's `tooltip` prop** (as GPUI's `.tooltip(..)`): the trigger is the element with the prop, the
tooltip is its value. This library follows NSH's model:

- No `TooltipTrigger`: any element (the library's `Button`, the app's `View`) with `tooltip={<Tooltip>…</Tooltip>}` is
  the trigger.
- No `TooltipContent`: `Tooltip` itself is the bubble.
- No `TooltipProvider`: the delay for all comes from the `tooltip-delay` token, and NSH
  fixes the grace period.

The reason: NSH only recognizes a tooltip given as an element's `tooltip` prop (the core makes it a hint layer on the
element); a tooltip placed among children would not follow hover and focus.

### Implementation

- **Structure**: `#[component] fn Tooltip` whose root is `nsh_base::tooltip()`, with the props passed through and the
  look set on the root (the bubble) from `theme()` tokens; `startingClass` / `endingClass` are set by this library
  according to `tooltip-animate`; it provides the "inside a tooltip" context `Kbd` reads.
- **Whether the core recognizes the TSX wrapper as a hint layer**: the core takes "an element in a `tooltip` prop whose
  root is an overlay with a `hint`" (`Core::adopt_hint_tooltips`). This library's `Tooltip` is a component around
  `nsh/base`'s, and the host node takes its root's kind (`Core::retag`; nested components share one node), so it should
  is recognized. **Verified by the first headless tests** (`tests/tooltip.rs`, from Rust and from a TSX app): the
  library's bubble shows after its own `delay` (300 shows before the core's 500), above the element, `tooltip-offset`
  away, with its look; a `Kbd` among its children reads the "inside a tooltip" context; `tooltip` on the library's
  `Button` works from TSX. The fallback (a function returning `nsh/base`'s `Tooltip` with the look preset) is not
  needed.
- **Rust's `IntoTooltip`**: the blanket implementation for `ComponentElement<C>` treats it as a plain element and wraps
  it in a hint layer of the core's own (core defaults for position and delay; every prop of this library ignored). So
  the library implements `IntoTooltip` for its own `TooltipElement`, calling `nsh_core::element::__hint_tooltip` as
  `nsh/base` does. That function is `#[doc(hidden)]`; see "NSH gaps" 1.
- **Scope**: the hint layer lives in the trigger (the core places it among the element's children), so it reads the
  `ThemeScope` the trigger is in: a button in a dark scope gets a dark tooltip. Guarded by tests.
- **Text styles from the trigger**: for the same reason it inherits the trigger's text styles: a button's medium weight,
  a truncated label's no-wrap (the hint then stays one line, cut at the maximum width). A bubble should read the same
  over any trigger. So the root resets them: normal wrapping, regular weight, no underline, no case change, no letter
  spacing. Italics and alignment have no reset setter and still pass through (see "NSH gaps" 7). Guarded by tests.

## API

### Attaching

```tsx
<Button variant="ghost" size="sm" iconOnly icon="plus" accessibilityLabel="Add" tooltip={<Tooltip>Add</Tooltip>} />
```

```rust
view()
    .tooltip(tooltip().child("Add"))
    .child(
        button().variant(ButtonVariant::Ghost).size(Size::Sm).icon_only(true).icon(IconName::Plus)
            .accessibility_label("Add"),
    )
```

In TSX `tooltip` is a host prop every component and every `View` has (`ComponentHostProps`). In Rust it is
`Interactive::tooltip`, and the library's `TooltipElement` implements `IntoTooltip` (see "Implementation"); a Rust
component's element (`button()`) is not `Interactive` in NSH 0.7.0, so a Rust app attaches the tooltip to a `view()`
around the component (see "NSH gaps" 6).

**Attach it to the focusable layer**: the tooltip follows the focus being on the element or inside it. On a `View`
around a button that works; on the icon **inside** a button it does not show when the button gets the keyboard focus
(the focus is outside the icon).

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `children` | `.child(..)` | Text, `Kbd`, elements | | What it says; each child sits in a `label` part |
| `placement` | `placement` | `"top"` \| `"bottom"` \| `"left"` \| `"right"` (`nsh_core::overlay::Placement`) | `"top"` | The side it goes on; flipped when it does not fit |
| `align` | `align` | `"start"` \| `"center"` \| `"end"` (`Align`) | `"center"` | Alignment along that side; `start` / `end` follow the layout direction (reversed in RTL) |
| `delay` | `delay` | `number` (ms) | `tooltip-delay` (500) | How long the pointer rests before it shows; `0` at once; `Infinity`: neither the pointer nor the focus shows it, only the app's `open`. The keyboard focus always shows it at once regardless (except with `Infinity`) |
| `open` | `open` | `boolean` | Uncontrolled | Controlled: the app owns it and changes it in `onOpenChange` |
| `defaultOpen` | `default_open` | `boolean` | `false` | Shown at first while uncontrolled |
| `disabled` | `disabled` | `boolean` | `false` | No tooltip and no `onOpenChange` |
| `class` / `style` | `class` / `style` | | | The bubble (the root) |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | The text made from string children |

`offset` (distance from the element) and `margin` (distance from the screen's edges) are not props: they are the
`tooltip-offset` token and `nsh/base`'s default of 4. They should be the same across an
app; change the token.

`startingClass` / `endingClass` are not exposed: the entrance and exit are this library's look (see "Motion"). To turn
the motion off, set `tooltip-animate: 0` in a scope (see "Tokens").

### Events

| TSX | Rust (`TooltipEvent`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open: boolean, reason: "hover" \| "focus" }` (the type is `nsh/base`'s `OpenChangeReason`, which names every popup's reasons; a tooltip reports these two) | The user asks to open or close: the pointer rested long enough, left or pressed (`"hover"`); the keyboard focus came or went (`"focus"`). Escape is not reported: it does not hide a tooltip (Decisions 6). The app changing `open` itself is not reported |
| `onOpen` | `Open` | | It is shown |
| `onClose` | `Close` | | It is entirely gone (after its exit), whoever closed it |

All are `nsh/base` `Tooltip`'s events, passed through.

### Parts

| Part | Props | What it is |
|---|---|---|
| Bubble | `class` / `style` | The root: fill, edge, shadow, corners, padding |
| Label | `labelClass` / `labelStyle` | The `text` each child is wrapped in (as `Button`'s, its NSH gap G1): a string child's text takes these; an element child sits in it unchanged |

No arrow part (decided in review; see "Decisions" 1).

## Variants and sizes

- No `variant`: one look (the inverted bubble).
- No `size` (none of `xs` / `sm` / `md` / `lg`): a tooltip's size does not follow its trigger.

### Look

In classes: `w-fit rounded-md bg-foreground px-3 py-1.5 text-xs text-balance text-background`, no arrow.

| | Value |
|---|---|
| Fill / text | `tooltip` / `tooltip-foreground`: inverted by default (dark on a light theme, light on a dark one), so it stands apart from the page |
| Edge / shadow | None by default: `tooltip-border-width` (0) in `tooltip-border` (`border`), shadow tier `tooltip-shadow` (0, as `popover-shadow`'s tiers) |
| Corners | `tooltip-radius` (`radius-sm`, 6; Decisions 5) |
| Padding | `tooltip-padding-x` (12) horizontally, `tooltip-padding-y` (6) vertically |
| Text | `tooltip-font-size` (12), line height from the foundation's font size → line height (12 → 16), regular weight |
| Layout | A row, centered vertically, `spacing` × 2 (8) apart: the gap before a trailing `Kbd` |
| Width | As wide as its content, at most `tooltip-max-width` (320), wrapping beyond |
| Distance from the element | `tooltip-offset` (4) |
| Shadow | None |
| One-line height | 16 + 6 × 2 = 28 |

Decisions on the look:

- **No arrow**, so `offset` is 4, not 0. See "Decisions" 1.
- **A maximum width**, beside `text-balance` for even lines. Without one a long hint spreads to the window's edge (seen
  in a real app: a long description running out of the window). 320 at 12 points is about 24 CJK or 50 Latin characters
  per line. NSH reads `text-balance` as ordinary wrapping (no balanced lines), so the text wraps normally.
- Regular weight: a hint is explanatory text, not a label.

### Motion

| | |
|---|---|
| Entrance | From `opacity-0 scale-95` to its look over `duration` (150 ms), no slide |
| Exit | To `opacity-0 scale-95`, then unmounted |
| Scale origin | The bubble's center |
| Reduced motion | No transition: shown and hidden at once (built into `nsh/base`) |

No slide and a centered origin, because both need the side the bubble **finally** went on (it may flip), and
`nsh/base`'s `Tooltip` does not report its position (`Popover` and `HoverCard` have `onPosition`; `Tooltip` has not).
Sliding by the requested `placement` would slide the wrong way after a flip. See "NSH gaps". It is the one popup that
neither slides from its trigger's side nor zooms out of it, an exception the conventions' "Overlays" rule names.

Reading along (moving from one tooltip to the next within the grace period) runs the entrance again for the new one;
gpui-kit's bubble that glides from the previous position to the next is not done, as `nsh/base` cannot.

## States

| State | Look |
|---|---|
| Entering / exiting | See "Motion" |
| Trigger hovered / focus-visible | The tooltip does not change the trigger's look; those are the trigger's own states |
| Trigger disabled | As `nsh/base`: the tooltip follows the pointer and the focus, regardless of the element being disabled. A disabled button rarely gets the focus, so only hover shows it. A tooltip may explain why it cannot be pressed; to have none, set `disabled`. A headless test confirms that hovering a disabled `Button` shows its tooltip |

No invalid / loading.

## Pointer and touch

| | Desktops (and desktop browsers) | Phones and tablets |
|---|---|---|
| Shows | After the pointer rests for `delay`; at once on keyboard focus, except on macOS | At once when a hardware keyboard moves the focus to it, except on iOS; otherwise only on the app's `open` |
| Hides | Pointer leaves or presses; focus leaves | Focus leaves; the app sets `open=false` |
| Long press | — | **Does not show it.** NSH does not do it, and neither do the iOS and Android system controls (Android's long-press hint on toolbar icons is system behavior the app does not draw); a long press means other things on touch screens (context menus, dragging) |
| Form | A bubble | The same bubble, same size (it only shows with a keyboard attached, when the user sits about as far from the screen as at a desktop) |
| Hit area | The trigger itself | Same |

So on phones tooltips are **almost never seen**: whatever a tooltip explains needs another way in on touch screens (the
accessible name, text in the interface, a Popover). Do not imitate "tap to see more" by opening a tooltip with a
controlled `open` on press: the press also triggers the element's own action, and the next press asks to close it
again. Use `Popover` for that.

## Accessibility

- The tooltip is no Tab stop and never takes the focus; Tab moves between triggers as usual, each showing its tooltip
  (except on macOS and iOS).
- **On macOS and iOS the keyboard never shows a tooltip**: their tooltips follow the pointer only (AppKit's
  `toolTip`; `nsh/base`'s platform rule, "Built on"), so a keyboard user there never sees one, and on touch screens it
  hardly ever shows ("Pointer and touch"). What a tooltip says must be reachable another way: the trigger's
  accessible name (an icon button's `accessibilityLabel`), its `accessibilityHint`, text in the interface, or a
  `Popover` for more. A tooltip repeats or shortens what is there; it never holds the only copy (a shortcut, why a
  control is off, a truncated title's full text also shown where it is opened).
- Escape does not hide a tooltip: a shown tooltip binds no key, so Escape does what it does without one (clears a
  field, closes the popup it is in, the app's own binding) on the first press (Decisions 6).
- Screen readers: see "NSH gaps" 2. Until that is confirmed, this library requires **the trigger to carry its full
  accessible name** (an icon button's `accessibilityLabel`) and any extra explanation in `accessibilityHint`
  (`nsh/base`'s `Button` has it), without relying on the tooltip being read.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:tooltip -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `tooltip` | color | `foreground` |  |
| `tooltip-foreground` | color | `background` |  |
| `tooltip-border` | color | `border` |  |
| `tooltip-border-width` | length | `0` | 0 |
| `tooltip-shadow` | number | `0` | 0 |
| `tooltip-radius` | length | `radius-sm` | 6 |
| `tooltip-padding-x` | length | `spacing × 3` | 12 |
| `tooltip-padding-y` | length | `spacing × 1.5` | 6 |
| `tooltip-font-size` | length | `12` | 12 |
| `tooltip-max-width` | length | `320` | 320 |
| `tooltip-offset` | length | `spacing` | 4 |
| `tooltip-delay` | number | `500` | 500 |
| `tooltip-animate` | number | `1` | 1 |
<!-- /tokens -->
- `tooltip-font-size` is Tailwind's fixed 12, not `text-control-xs`: a tooltip is explanatory text, not a control,
  and tokens.md gives such text Tailwind's values.
- The bubble has no edge and no shadow by default (`tooltip-border-width` and `tooltip-shadow` 0): inverted, it stands
  apart from the page without them. For a light tooltip in the style of gpui-kit and the system (`popover` fill,
  `border` edge), set `"tooltip": "var(--popover)"`, `"tooltip-foreground": "var(--popover-foreground)"`,
  `"tooltip-border-width": "calc(var(--border-width))"` and, for a lift, `"tooltip-shadow": "3"` in the theme. Tokens,
  not a class on each tooltip, so the bubbles the library shows itself take the look too. No separate variant.
- `tooltip-animate` is a switch, not a duration: the duration follows the `duration` seed. At 0 the library passes no
  `startingClass` / `endingClass` to `nsh/base`, and showing and hiding happen in one frame.

## Examples

```tsx
import { keymap } from "nsh";
import { Button, Icon, Kbd, Tooltip } from "nsh-longbridge";

// An icon button
<Button variant="ghost" size="sm" accessibilityLabel="Add to favorites" tooltip={<Tooltip>Add to favorites</Tooltip>}>
  <Icon name="plus" />
</Button>

// With a shortcut, below the trigger
<Button
  variant="outline"
  tooltip={
    <Tooltip placement="bottom">
      Save <Kbd>{keymap.label("mod+s")}</Kbd>
    </Tooltip>
  }
>
  Save
</Button>

// The full text of a truncated label, at once
<Text class="truncate" tooltip={<Tooltip delay={0}>{fullName}</Tooltip>}>{fullName}</Text>

// Controlled
const [open, setOpen] = useState(false);
<View tooltip={<Tooltip open={open} onOpenChange={(e) => setOpen(e.open)}>Synced 2 min ago</Tooltip>}>…</View>
```

```rust
use nsh_core::{element::key_label, overlay::Placement};
use nsh_longbridge::{button, kbd, tooltip, ButtonVariant, TooltipEvent};

// A Rust component takes no `tooltip`: a view around it does (gap 6).
view()
    .tooltip(
        tooltip().placement(Placement::Bottom)
            .child("Save")
            .child(kbd().child(key_label("mod+s"))),
    )
    .child(button().variant(ButtonVariant::Outline).child("Save"))

let open = signal(false);
view().tooltip(
    tooltip().open(move || Some(open.get()))
        .on_open_change(move |e: &TooltipEvent| {
            if let TooltipEvent::OpenChange(next, _reason) = e {
                open.set(*next);
            }
        })
        .child("Synced 2 min ago"),
)
```

## NSH gaps

1. **A third-party Rust component can only be a tooltip through hidden functions**: `IntoTooltip::apply_tooltip` and
   `__hint_tooltip` are `#[doc(hidden)]`, and the blanket implementation for `ComponentElement` adds a layer. Workaround:
   call `__hint_tooltip` as `nsh/base` does, pin the NSH version, guard upgrades with tests. A public way would help
   (for example, a component whose root is a hint layer being recognized as a tooltip).
2. **Unconfirmed whether screen readers read the tooltip**: on the web, `aria-describedby` makes the tooltip read as
   the trigger's description. NSH's docs do not say whether a tooltip becomes the trigger's accessibility description.
   Workaround: triggers carry their own name / `accessibilityHint` (see "Accessibility"). In NSH 0.7.0's accessibility
   model a shown tooltip is neither the trigger's description nor its `describedBy` (a headless test pins this, so a
   change in NSH is noticed); VoiceOver on macOS was not tried yet.
3. **`Tooltip` has no `onPosition`**: the side it ends up on after a flip is unknown, so there is no arrow pointing at the
   element, no slide by side and no scale origin toward the element. Workaround: no arrow, no slide, a centered origin.
   `Tooltip` reporting `onPosition` (as `Popover` and `HoverCard` do) would lift this.
4. **A tooltip above a popup opened later** (reproduced in P2 on NSH 0.7.0): a button focused from the keyboard opens
   a `Popover`, the focus stays on the button, and the button's tooltip stays shown over the popup. Workaround in
   place: while a popup of the library is open, a library `Tooltip` outside every open popup is disabled
   (`foundation::popup`'s count of open popups); one inside the popup still shows. An app's own tooltip is not
   covered. Closed from the keyboard (Escape), the popup gives the focus back to its trigger as it starts to go; the
   trigger's tooltip stays hidden for the popup's exit (it would show over the popup going away) and after it: since
   NSH 0.9.1, `nsh/base`'s tooltip takes no hint while it is disabled, so the focus coming back while it still is
   shows none, as a native control's hint does not come back with the focus. The next focus or hover shows it (a
   test guards both). NSH not showing a hint while a popup anchored to its element is open would lift this.
5. **No hover tooltips on an iPad with a pointer**: `nsh/base` treats every tablet as a touch screen, while iPadOS shows
   pointer hints with a trackpad. Low priority; noted.
6. **A Rust component takes no `tooltip`**: `ComponentElement` is deliberately not `Interactive`, so `button().tooltip(..)`
   does not compile (nor does it for `nsh/base`'s own components); TSX's `tooltip` host prop works on any component.
   Workaround: a `view()` around the component carries the tooltip (it shows for hover and for focus inside it). A
   `tooltip` on component elements in Rust, as TSX has, would lift this.
7. **The hint layer inherits its trigger's text styles**: it sits among the trigger's children, so wrapping, weight,
   decoration, case, letter spacing, italics and alignment flow into it (a button's tooltip was medium, a truncated
   label's did not wrap). The library resets what `Styled` can set; italics (`fontStyle: normal`) and start alignment
   have no setter and still pass through. The hint layer starting from the root's text styles, as a portal does,
   would lift this.
8. **A tooltip held open outlives its trigger scrolling away** (Popover's NSH gap 8): with `open`, the hint stays
   clamped at the window's edge once its trigger leaves the window. A hover tooltip closes as the pointer leaves, so
   only a held one shows it.
9. **The bubble cannot be hovered** (`nsh/base`'s design). `nsh/base`'s tooltip is the core's hint, made after the
   desktops' own tooltips (AppKit's, WinUI's), which the pointer cannot hover either: the bubble takes no pointer
   events (Built on, "Out of the way"), so the pointer moving from the trigger onto it leaves the trigger and hides
   it. Content to read at leisure or to select, which WCAG 1.4.13 asks of web content, is a hover card's, which stays
   while the pointer moves between the trigger and the card ([`HoverCard`](hover-card.md)).

## Decisions

1. **No arrow; `offset` 4.** `Tooltip` does not report its actual side (gap 3), so after a flip an arrow would point the
   wrong way; gpui-kit's and the NSH gallery's tooltips have no arrow either. Revisit once NSH reports `onPosition`; the
   arrow would then be an `arrowClass` / `arrowStyle` part.
2. **Default delay 500 ms** (`tooltip-delay`), not 0, a web habit: on a desktop a pointer crossing a toolbar should not
   flash tooltips all the way, and the grace period already makes reading along immediate. Where the user is there to
   read it (the full text of a truncation), set `delay={0}` there.
3. **Inverted colors** (`foreground` fill). The light style (`popover` fill, a border and a shadow) is a theme
   change of the tooltip's tokens, described under "Tokens".
4. **The API follows NSH's `tooltip` prop**, not four pieces. The core recognizes the TSX wrapper as a hint
   layer (verified by headless tests).
5. **`radius-sm` (6), not `rounded-md`'s 8**: the bubble is 28 high (12-point text, 6 above and below), so 8 rounded
   it more than a 32-point button's 8 and close to half its height; gpui-kit's Design Guides give compact overlays the
   tighter tier and keep a tooltip from reading as a capsule. A bubble with a `Kbd` (32 high) keeps the same corners.
6. **Escape is never the tooltip's**, `nsh/base`'s tooltip behavior since nsh#4163 (nsh after 0.8.0): a shown tooltip
   binds no key, as the desktops' own tooltips (AppKit's `toolTip`, Win32's tooltip controls) take no part in key
   routing. A tooltip the user may not have noticed (one the resting pointer showed) no longer takes the first
   Escape from a focused field, a popup's `onCancel`, a view capturing Escape or a `SelectionBar`; `onOpenChange`
   no longer reports `"cancel"`, and Escape no longer ends the grace period. The tooltip still hides when the pointer
   leaves or presses its element, or when the keyboard focus that showed it leaves. WCAG 1.4.13 asks web content
   shown on hover or focus to be dismissible without moving the pointer or the focus; the library follows
   `nsh/base` here (conventions, "What decides what").
