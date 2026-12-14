# HoverCard

Status: implemented (P3). A preview of what its trigger points at (a profile, a link, a repository),
shown in a card next to the trigger while the pointer rests on it.

The card is a popup of the library: its surface, motion and layer rules are [Popover](popover.md)'s "The popup
surface" and [dialog.md](dialog.md)'s "Overlays: what every layer shares".

## Usage

- A profile behind a mention or a name (`@ada`: a picture, a name, a line about them, when they joined), a link's
  preview (its title, a summary, the site), a repository or an issue behind its number: more about something the
  user can already open or read, without leaving the page.
- Search terms: hover card, preview card, profile card, link preview, peek, user card.

## When not to use

| Need | Use instead |
|---|---|
| A line naming a control or repeating a label | `Tooltip` |
| Something the user acts on, or must reach from the keyboard or on a touch screen | `Popover`: a press opens it, the focus can go in |
| A list of actions | `DropdownMenu`, `ContextMenu` |
| The only copy of what it shows | Put it where the focus and a press reach it; the card repeats it ("Accessibility") |

## Built on

`nsh/base`'s `HoverCard` (`crates/nsh-base/src/hover_card.rs`). This library adds the look (the popup surface, a
width) and the motion; all behavior is `nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Opening | The pointer resting on the `trigger` slot's element for `openDelay` (600) opens it (`"hover"`); leaving it first opens nothing. The keyboard focus opens nothing (in a terminal, driven from the keyboard, the focus on the trigger shows it at once) |
| Staying open | While the pointer is on the trigger or on the card; it may move from one to the other within `closeDelay` |
| Closing | `closeDelay` (300) after the pointer left both (`"hover"`); Escape (`"cancel"`) and a press outside (`"pressOutside"`) at once. Back on the trigger while the card goes, it takes it back |
| Delays | `Infinity`: never by itself (only the app, or on touch screens a press, opens it; only Escape, a press outside or the app close it); 0, a negative number or `NaN`: at once |
| Touch screens | No pointer to rest: a press on the trigger opens and closes it (`"triggerPress"`), the trigger's own press running too; a press outside closes it. The trigger is announced as having a popup, expanded while open |
| Position | On the trigger's `placement` side, the other when only that one has room; `align` along it; `offset` from the trigger, at least `margin` from the safe area's edges; follows the trigger as it scrolls |
| Presence | `popupStartingClass` / `popupEndingClass`: its entrance and exit, unmounted after |
| Content | The card takes the pointer and presses (links and buttons in it work) and keeps no focus of its own; its content follows the trigger in the Tab order while it is open; it is no part of a toolbar its trigger is in |
| Control | `open` / `defaultOpen` / `onOpenChange({ open, reason })`, `onOpen`, `onClose`, `onPosition({ placement, bounds, available })` |

### Comparison with `nsh/base`'s `HoverCard`

| `nsh/base` | Here | Why |
|---|---|---|
| `trigger`, `children`, `open`, `defaultOpen`, `openDelay`, `closeDelay`, `placement`, `align` | Taken as they are, with the same defaults | A1 |
| `onOpenChange`, `onOpen`, `onClose`, `onPosition` | Passed on as they are | A1, E6 |
| `offset`, `margin` | Not exposed: the `popover-offset` (4) and `popover-margin` (4) tokens | The same across an app's popups, as `Popover`'s |
| `popupClass` / `popupStyle` | Not exposed: `class` / `style` style the card (the library's panel inside the popup) | The panel can take the app's style; `popupStyle` from Rust takes one built once (Popover's NSH gaps 5) |
| `popupStartingClass` / `popupStartingStyle` / `popupEndingClass` / `popupEndingStyle` | Not exposed | The motion is the library's look; `popover-animate: 0` turns it off |

### Why no parts

Some libraries spell a hover card as parts: `HoverCard > HoverCardTrigger + HoverCardContent`. Here, as
`nsh/base`'s `HoverCard` and this library's `Popover`, the trigger is a `trigger` slot (an NSH child component cannot
fill its parent's slot, and `nsh/base` needs the trigger's element to follow the pointer on it and to place the card
against it) and `HoverCard`'s children are the content, `class` / `style` styling the card.

| Part-based | This library |
|---|---|
| `<HoverCard openDelay={500}><HoverCardTrigger asChild><a>@ada</a></HoverCardTrigger><HoverCardContent>…</HoverCardContent></HoverCard>` | `<HoverCard openDelay={500} trigger={<Text>@ada</Text>}>…</HoverCard>` |
| `<HoverCardContent side="top" align="start" sideOffset={8} className="w-80">` | `<HoverCard placement="top" align="start" class="w-80">`; the offset is the `popover-offset` token |
| `onOpenChange={(open) => …}` | `onOpenChange={({ open, reason }) => …}` |

The card's layout (a picture beside a name and a few lines) is the app's views: a card is a different thing each time
(a profile, a link, an issue), and a header part would only name a column.

### Implementation

- `#[component] fn HoverCard` whose body is `nsh_base::hover_card()` with the props passed through and the trigger
  slot forwarded, as `Popover` wraps `nsh/base`'s `Popover`. The library keeps the open state (the app's or its own)
  and passes it to `nsh/base`'s card controlled, each request reported once, before the state changes.
- The popup (the box the core places) carries the motion: its starting and ending looks from the side it went on and
  `popover-animate`, its transitions and its scale origin (`foundation::popup`). Inside it the library draws a
  **panel**: the popup surface (`foundation::popup::surface`), `hover-card-width` wide, `popover-padding` around, then
  the app's `class` and `style`, merged last. The panel is made on each opening; it ends the trigger's and any field's
  context for what is inside (`trigger::clear`, `field::clear`) and tells it that it is in a popup
  (`foundation::popup::inside`), so a library `Tooltip` inside it shows. On touch screens only, where a press opens it
  as a popover's, it also counts among the open popups (`foundation::popup::hold_open`), which keeps a library
  `Tooltip` outside every open popup hidden; on the desktops it does not (Decisions 6).
- On touch screens, where a press opens it, the library gives the slot's content the toggle and the open state
  (`foundation::trigger`), so a library `Button` as the trigger, which takes the press itself, opens and closes it
  too and is lit while it is open (Popover's NSH gaps 7). On the desktops it does not: a press there is the
  trigger's own, and the card follows the pointer, which reaches the slot's element through a `Button` in it.

## API

### Components

| Component | TSX | Rust | Description |
|---|---|---|---|
| `HoverCard` | `<HoverCard>` | `hover_card()` | The trigger, the card and its state; children are the content |

`nsh/base` exports a `HoverCard` too (`nsh_base::hover_card()`); an app using both renames one.

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `trigger` | `trigger` | element (slot) | — | What it previews: resting the pointer on it opens the card (on touch screens, pressing it); the card is placed against it. It keeps its own role, presses and look |
| `open` | `open` | `boolean?` | uncontrolled | Controlled open state |
| `defaultOpen` | `default_open` | `boolean` | `false` | Open at first, while `open` is not set |
| `openDelay` | `open_delay` | `number` | `600` | Milliseconds the pointer rests on the trigger before it opens; `Infinity`: never by itself |
| `closeDelay` | `close_delay` | `number` | `300` | Milliseconds the pointer is away from the trigger and the card before it closes; `Infinity`: only Escape, a press outside or the app close it |
| `placement` | `placement` | `"top"` \| `"bottom"` \| `"left"` \| `"right"` (`Placement`) | `"bottom"` | The side of the trigger; flipped when only the other side has room |
| `align` | `align` | `"start"` \| `"center"` \| `"end"` (`Align`) | `"center"` | Alignment along that side; start / end follow the layout direction |
| `class` / `style` | `class` / `style` | | | The card (the panel inside the popup), merged after its own look (`w-80`, `p-0`, `{ width: 320 }`) |
| `children` | `.child(..)` | elements | — | The content, made on each opening |

### Events

All are `nsh/base`'s, passed on: `onOpenChange({ open, reason })` (`"hover"`, `"triggerPress"` on touch screens,
`"pressOutside"`, `"cancel"`; `"focus"` in a terminal), `onOpen`, `onClose` (after its exit, also when the app closed
it), `onPosition({ placement, bounds, available })`. Rust: `HoverCardEvent` with `OpenChange(bool,
OpenChangeReason)`, `Open`, `Close`, `Position(Placement, Bounds<Points>, Size<Points>)`. Each request is reported
once, before the state changes; a controlled card waits for the app's `open`.

### Parts

None: the card is styled by `HoverCard`'s `class` / `style`; its content is the app's views.

## Variants and sizes

No `variant`, no `size`.

### Look

| Part | Classes | Layout |
|---|---|---|
| card | `z-50 w-64 rounded-md border bg-popover p-4 text-popover-foreground shadow-md outline-hidden` | The popup surface (Popover's "The popup surface"), width `hover-card-width` (256), padding `popover-padding` (16); text `popover-foreground` at 14 / 20; content in a column |

The width is fixed (`w-64`), so a card does not jump with its content; a content-sized card sets `class="w-auto"`, a
wider one `class="w-80"` or `hover-card-width` in a scope. The core lays an anchored popup out inside the safe area
less the margin, so on a narrow screen it is never wider than the screen.

### Motion

Popover's: from `opacity-0 scale-95` and 8 toward the trigger from the side it went on, to its look over `duration`,
the scale origin where it lines up with the trigger; out to `opacity-0 scale-95`; nothing moves with reduced motion or
`popover-animate: 0`.

## States

| State | Look |
|---|---|
| Entering / exiting | "Motion" |
| Trigger | Its own look. On touch screens the trigger is `expanded` while open (`nsh/base`), and a library `Button` there keeps its hover fill (button.md, "States") |

No hover, focus or disabled look on the card itself.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Opens | The pointer rests on the trigger for `openDelay` | A press on the trigger, at once (no delay); the trigger's own press runs too |
| Stays open | While the pointer is on the trigger or the card | Until a press closes it |
| Closes | `closeDelay` after the pointer left both; Escape; a press outside (which goes on to what is under the pointer) | A press on the trigger again, a press outside, back |
| Form | Anchored to the trigger | Anchored to the trigger (`nsh/base`: what it shows belongs next to it), 256 wide, never wider than the safe area less `popover-margin` on each side |
| The trigger | Keeps its role and press: a link still opens | Announced as having a popup, expanded while open |

On a touch screen the press that opens the card also runs the trigger's own action. Give a card on a touch screen a
trigger whose press does nothing else (a name, a mention, an avatar), and put the action in the card ("View
profile"), or leave the trigger's action to the desktops.

## Accessibility

- **The keyboard focus opens nothing** (`nsh/base`, as other hover cards): a press that focuses the trigger would
  otherwise hold the card open after the pointer left. So the card's content must be reachable another way: the
  trigger is a link or a button to the full thing (the profile, the page), and the card repeats it.
- Opened by the pointer, its content follows the trigger in the Tab order (`nsh/base`): Tab from the trigger reaches a
  link in the card. The focus there does not hold it open, as the pointer leaving still closes it.
- Escape closes it at once, wherever the focus is.
- The trigger keeps its own role and name on the desktops; on touch screens it is announced as having a popup,
  expanded while open. The card has no role of its own (Popover's NSH gaps 2).

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
The card's fill, edge, corners, shadow, offset, margin and motion are the popup surface's `popover-*` tokens
([Popover](popover.md#tokens)); these are what a hover card alone has.

<!-- tokens:hover-card -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `hover-card-width` | length | `spacing × 64` | 256 |
<!-- /tokens -->
- Other tokens it reads: `popover`, `popover-foreground`, `popover-border`, `popover-radius`, `popover-shadow`,
  `popover-padding`, `popover-offset`, `popover-margin`, `popover-animate`, `border-width`, `text-sm`, `duration`, `shadow`.

## Examples

TSX:

```tsx
import { Text, View } from "nsh";
import { Avatar, HoverCard } from "nsh-longbridge";

<HoverCard trigger={<Text class="text-sm font-medium underline">@ada</Text>}>
  <View class="flex-row gap-4">
    <Avatar name="Ada Lovelace" />
    <View class="flex-1 gap-1">
      <Text class="text-sm font-semibold">Ada Lovelace</Text>
      <Text class="text-sm">Wrote the first program for an engine that did not exist yet.</Text>
      <Text class="text-xs text-muted-foreground">Joined December 2021</Text>
    </View>
  </View>
</HoverCard>

// Above the trigger, aligned to its start, at once, wider.
<HoverCard placement="top" align="start" openDelay={0} class="w-80" trigger={<Text>example.com</Text>}>
  …
</HoverCard>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{avatar, hover_card};

hover_card()
    .trigger(text("@ada"))
    .child(
        view()
            .flex_row()
            .gap(px(16.0))
            .child(avatar().name("Ada Lovelace"))
            .child(text("Ada Lovelace")),
    )
```

## NSH gaps

1. **A pressable in the trigger slot takes the press** (Popover's NSH gaps 7; from TSX). It matters on touch screens only,
   where a press opens the card: the library gives a library `Button` there the toggle (see "Implementation"). An
   app's own pressable as the trigger is not covered. On the desktops the card follows the pointer, which the slot's
   element hears through a `Button` in it.
2. **No role on the card's content** (Popover's NSH gaps 2): a plain overlay for screen readers.
3. **A popup outlives its trigger scrolling away** (Popover's NSH gaps 8). An open card whose trigger scrolls out of
   the window stays at the window's edge while the pointer is on it; it closes as the pointer leaves.

## Decisions

1. **One component, no parts**: the trigger is a `trigger` slot, the content the children, `class` / `style` the
   card, as `nsh/base`'s `HoverCard` and this library's `Popover`.
2. **`openDelay` and `closeDelay` are props with `nsh/base`'s defaults** (600, 300), not tokens: they differ between
   uses on one screen (a mention, a link), unlike a tooltip's one delay (`tooltip-delay`). Tokens could be added later
   (V2: a token whose default keeps the behavior).
3. **The popup surface's tokens**, not `hover-card-*` colors: a hover card is a popup of the library and changes with
   `popover-radius`, `popover-border` and the rest. It adds only its width, which differs from a popover's
   (`w-64` against `w-72`); its padding is `popover-padding` (`p-4` for both), as tokens.md's families rule asks: a
   member adds tokens only for what it alone has.
4. **Anchored on touch screens too, opened by a press** (`nsh/base`'s choice), no sheet.
5. **Not counted as an open overlay by a container** (a `TableRow` lit while a menu in it is open): a hover card
   opens under the pointer, which already lights the row; on touch screens, where a press opens it, it is counted as
   a trigger's overlay (`foundation::trigger`).
6. **Not among the open popups on the desktops.** An open popup of the library hides every library `Tooltip` outside
   open popups (Popover's NSH gaps 1), and `nsh/base`'s tooltip drops a hint asked for while it is hidden and does not
   ask again. A hover card opened by the pointer stays for `closeDelay` and its exit after the pointer left: counted,
   it would keep hidden the tooltip of a button next to its trigger that the pointer moved on to, which then never
   showed. So it counts only on touch screens, where a press opens it as a popover's; a `Tooltip` inside the card shows
   everywhere (`popup::inside`). A test guards both.
