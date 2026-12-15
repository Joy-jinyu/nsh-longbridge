# ContextMenu

Status: implemented. A menu about a part of the screen (a list row, a file, a message, a canvas): the secondary
button opens it where the pointer is, a held finger opens it on touch screens. Its items are
[DropdownMenu](dropdown-menu.md)'s parts and its look is the menu look.

## Usage

- The actions of a list row, a file, a message or a tab, beside the pointer; what can be done to a canvas or an
  editor's selection; a desktop app's rows, which are expected to answer the secondary button.
- Search terms: context menu, right-click menu, secondary click menu, long-press menu, contextual menu, popup menu.

A context menu is hidden until asked for: what it offers must also be reachable another way (a row's "…" button
with the same items in a `DropdownMenu`, a toolbar, the keys).

## When not to use

| Need | Use instead |
|---|---|
| A menu a visible button opens | [DropdownMenu](dropdown-menu.md) |
| The system's own context menu (iOS's lifted preview, Android's popup menu) | `nsh/base`'s `ContextMenu` with `items` |
| A data table's rows and cells | [DataTable](data-table.md)'s `onContextMenu`, with the app's menu |
| Content that is not a list of commands | [Popover](popover.md) |
| A text field's Cut / Copy / Paste | Nothing: the platform's own menu is kept |

## Built on

`nsh/base`'s `ContextMenu` (`crates/nsh-base/src/menu.rs`), with [DropdownMenu](dropdown-menu.md)'s items inside.
This library adds the look; all behavior is `nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Opening | The secondary button on the trigger (a right click, a two-finger click): where the pointer is, no item focused. A finger held on it (touch screens, a touch laptop too): where the finger is on an iPad in a regular width, a sheet elsewhere; the trigger's own press is not reported for that hold. Shift+F10 or the Menu key on the focused trigger (the web, Linux), a screen reader's "show menu" action (macOS, Windows), and `open` set by the app: below the trigger, the first enabled item focused |
| While open | A secondary click on the trigger opens it again where the pointer is (closing, then opening, are reported); one elsewhere closes it |
| Presentation | [DropdownMenu](dropdown-menu.md)'s: a popup on the desktops and an iPad in a regular width, on the side where it fits whole, never taller than the room there; a sheet at the bottom on phones, the other tablets and an iPad in a compact width; `menu-presentation` 1 or 2 makes it a popup or a sheet everywhere (dropdown-menu.md Decisions 19) |
| Keys, typeahead, submenus, choosing | The menu's ([DropdownMenu](dropdown-menu.md), "Built on") |
| Dismissal | A press outside, Escape, Android's back; opened from the keys or by the app, the focus goes back to the trigger as it closes (not after a press outside) |
| Control | `open` / `onOpenChange({ open, reason })`, `onOpen`, `onClose`, `onCancel`, `onPosition({ placement, bounds, available })`, passed on under their names and with their payloads |
| Nesting | A trigger inside another context menu's trigger takes the hold for itself: one menu opens, the inner one |
| Accessibility | The popup's `menu` role and the items' roles and states |

### Implementation

- **Structure**: `ContextMenu` is a `#[component]` whose root is `nsh_base::context_menu()` with `open`, `disabled`,
  `trigger` and the children passed through; `margin` is `popover-margin` from the safe area's edges, and there is
  no gap between the pointer and the popup. It provides the `MenuLook` context (its `size`) the items read, as
  `DropdownMenu` does, and makes the items under the same private component (so they are not the trigger of an
  overlay around the menu).
- **The surface** is `DropdownMenu`'s, from the same code: the popup surface with `menu-padding` and
  `menu-min-width`, or the menu's sheet, on `nsh/base`'s `popupStyle` (bound, as [DropdownMenu](dropdown-menu.md)'s
  NSH gaps 1 and 2), the app's `contentStyle` merged last.
- **Motion**: Popover's fade and zoom from 95 % over `duration`, without the slide (there is no trigger side to come
  from): the scale's origin is the popup's corner at the pointer (its top start corner, the bottom one when it was
  placed above). `popover-animate` 0 turns it off, as for every popup.
- **Open state for containers**: it reports its open state to the nearest container that shows one
  (`foundation::trigger::report_open`), so a `TableRow` stays lit while its context menu is open.
- **Terminal**: no look, as `DropdownMenu`.

## API

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `ContextMenu` | `<ContextMenu>` | `context_menu()` | The menu: what it is about (`trigger`), its popup, its items |

Its items are [DropdownMenu](dropdown-menu.md)'s parts, unchanged: `DropdownMenuItem`,
`DropdownMenuCheckboxItem`, `DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, `DropdownMenuLabel`,
`DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuGroup`, `DropdownMenuSub`,
`DropdownMenuSubTrigger` (Decisions 1). Coming from a part-based API: `<ContextMenuTrigger>{x}</ContextMenuTrigger>`
is `trigger={x}`, `<ContextMenuContent className>`'s children are `ContextMenu`'s and its class `contentClass`, and
`ContextMenuItem` and the other items are the `DropdownMenu…` parts.

### `ContextMenu`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `trigger` | `trigger` | element (slot) | — | What the menu is about: any element (a row, a card, an area). The secondary button on it or a finger held on it opens the menu; its own presses go on |
| `children` | `.child(..)` | items | — | The items (`DropdownMenu`'s parts, and the app's own views), made on each opening |
| `open` | `open` | `boolean` / `Prop<Option<bool>>` | Uncontrolled | Controlled: the app owns it and changes it in `onOpenChange`. Set true by the app with no request from the trigger, the menu opens below the trigger with its first enabled item focused |
| `disabled` | `disabled` | `boolean` | `false` | No menu: the secondary button and a held finger do nothing here (on the web the browser's own menu shows) |
| `size` | `size` | `Size` | `"md"` | The items' height, type, icon and padding ([DropdownMenu](dropdown-menu.md)'s sizes) |
| `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The popup (or sheet) surface, as `DropdownMenu`'s: `contentStyle` is merged after the library's look and wins (`{ width: 224 }`); `contentClass` adds (`w-56`) but does not override the surface's fill, edge, corners, padding and shadow, an inline look (Decisions 5) |
| `class` / `style` | `class` / `style` | | | The root (`nsh/base`'s wrapper around the trigger): layout only |

There is no `placement` or `align`: the popup goes where the pointer is.

### Events

| TSX | Rust (`ContextMenuEvents`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }` (`nsh/base`'s `OpenChangeReason`: `"contextMenu"`, `"longPress"`, `"pressOutside"`, `"backdropPress"`, `"cancel"`, `"select"`) | The user asks to open or close it, before the state changes |
| `onOpen` | `Open` | — | It is shown (a sheet once it came in) |
| `onClose` | `Close` | — | It is gone (after its exit), whoever closed it |
| `onCancel` | `Cancel` | — | The user tried to close it without choosing (Escape or back, a press outside or on the backdrop), whether or not it closed |
| `onPosition` | `Position(placement, bounds, available)` | `{ placement, bounds, available }` | As a popup, it was placed: the side of the pointer it went on (`Placement`), its frame in the root view, the room on that side. Not sent for a sheet |
| `onCloseAutoFocus` | `CloseAutoFocus` | — | The keyboard focus in it goes back as it closes (Escape or back, an item chosen, the app closing it; not a press outside): to the trigger, unless a ref's `focus()` here moves it elsewhere. The library's, as `DropdownMenu`'s (dropdown-menu.md, "Where the focus goes as it closes") |

`onCancel` and `onPosition` are `nsh/base`'s `ContextMenu`'s, under their names, with their payloads and timing
(api-design.md A1, E6), as `Popover` passes on its own. `nsh/base`'s iOS-only `onSelect({ id })` and
`onPreviewPress` belong to the system menu, which this component does not show (NSH gaps 2).

The Rust enum is `ContextMenuEvents`, as `nsh/base`'s: `ContextMenuEvent` is NSH's own `onContextMenu` payload.

### Parts

| Part | On | Customize with |
|---|---|---|
| content | The popup or sheet | `contentClass` / `contentStyle` |
| items | Each item | The item's own `class` / `style` and parts ([DropdownMenu](dropdown-menu.md)) |

## Variants and sizes

The menu look, defined in [DropdownMenu](dropdown-menu.md) ("The menu look", "Sizes"): the same surface, rows,
icons, indicator column, separators, shortcuts and submenus, in the same four sizes. A context menu has no look of
its own.

## States

The items' ([DropdownMenu](dropdown-menu.md), "States"). The trigger does not change while its menu is open: it is
the app's element. A [`TableRow`](table.md) holding the menu keeps its hover fill while the menu is open, as with
any overlay inside it.

## Pointer and touch

| | Desktops and desktop browsers (an iPad in a regular width too) | Phones, other tablets, an iPad in a compact width |
|---|---|---|
| Opens on | The secondary button; a held finger on a touch screen (as on phones) | A held finger: 400 ms, the finger kept within 10 points of where it went down (`nsh/base`'s; Decisions 6) |
| Form | The popup, its corner at the pointer | The menu's sheet at the bottom, over the `overlay` backdrop |
| Rows | `menu-item-height-<size>` (28 at `md`) | 44 (48 at `lg`) |

## Accessibility

- The popup is a `menu`; the items have `DropdownMenu`'s roles and states.
- Opened from the keys or by a screen reader's action, the first enabled item is focused and closing gives the
  focus back to the trigger. Opened by the pointer, no item is focused until a key moves to one.
- A trigger that takes no focus (a row of a list that is one Tab stop with a cursor of its own, the app opening the
  menu with `open`): the list gives the focus back to itself in `onCloseAutoFocus` (`listRef.focus()`), so the
  arrows go on moving its cursor. Escape, an item chosen and the app closing it are heard; a press outside is not.
  An item that deletes its row takes the menu with it, and no event follows: that item focuses the list in its
  `onSelect`. The rules are [DropdownMenu](dropdown-menu.md)'s "Where the focus goes as it closes".
- A trigger must be focusable for the keys and screen readers to open its menu on it (`focusable` on a plain view; a
  pressable row is).
- Nothing tells a user that a context menu exists: give the same actions a visible way too (Usage).

## Tokens

None of its own: the rows read the `menu-*` tokens ([DropdownMenu](dropdown-menu.md), "Tokens") and the surface the
`popover-*` tokens ([Popover](popover.md)). It reads `popover-margin` and `popover-animate`, not `popover-offset`
(the popup starts at the pointer).

## Examples

```tsx
import { keymap, Text, View } from "nsh";
import {
  ContextMenu, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
  DropdownMenuSubTrigger,
} from "nsh-longbridge";

<ContextMenu
  contentClass="w-52"
  trigger={
    <View class="rounded-md border border-border p-3">
      <Text>Q3 roadmap.pdf</Text>
    </View>
  }
>
  <DropdownMenuItem icon="tag" onSelect={rename}>Rename</DropdownMenuItem>
  <DropdownMenuItem icon="copy" onSelect={duplicate}>
    Duplicate
    <DropdownMenuShortcut>{keymap.label("mod+d")}</DropdownMenuShortcut>
  </DropdownMenuItem>
  <DropdownMenuSub trigger={<DropdownMenuSubTrigger>Move to</DropdownMenuSubTrigger>}>
    <DropdownMenuItem onSelect={() => moveTo("design")}>Design</DropdownMenuItem>
    <DropdownMenuItem onSelect={() => moveTo("archive")}>Archive</DropdownMenuItem>
  </DropdownMenuSub>
  <DropdownMenuSeparator />
  <DropdownMenuItem variant="destructive" icon="trash-2" onSelect={remove}>Delete</DropdownMenuItem>
</ContextMenu>
```

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{
    MenuItemVariant, context_menu, dropdown_menu_item, dropdown_menu_separator,
};

context_menu()
    .trigger(view().p(px(12.0)).child(text("Q3 roadmap.pdf")))
    .child(dropdown_menu_item().on_select(move || rename()).child("Rename"))
    .child(dropdown_menu_separator())
    .child(
        dropdown_menu_item()
            .variant(MenuItemVariant::Destructive)
            .on_select(move || remove())
            .child("Delete"),
    )
```

## NSH gaps

1. **The popup surface is `nsh/base`'s part** and **whether the menu is a sheet is private**:
   [DropdownMenu](dropdown-menu.md)'s gaps 1 and 2, with the same workarounds.
2. **The system's context menu is not offered here.** `nsh/base`'s `ContextMenu` shows iOS's and Android's own menu
   when given `items` (data, not elements), with a `title` and a lifted `preview`. This library draws its menu
   everywhere, so its items are elements and look the same on every platform; an app that wants the system's menu
   uses `nsh/base`'s component.
3. **The scale's origin follows the side only**: `onPosition` reports whether the popup went below or above the
   pointer, not whether it was moved along the edge to fit, so near the window's end edge the zoom still starts at
   the popup's start corner.
4. **Submenus**: [DropdownMenu](dropdown-menu.md)'s gaps 3, 9 and 11 apply unchanged; its 14 holds here too (a
   submenu waits for a pointer heading toward it, `nsh/base`'s since longbridge/nsh#4008 (nsh after 0.8.0)).
5. **No press-and-release choosing** (`nsh/base`'s decision). Holding the secondary button down on the trigger, moving
   onto an item and letting go chooses nothing: an item chooses on its own press, which has to start on it. A
   desktop's native context menus choose the item under that release (not Windows', which opens as the button comes
   up). [DropdownMenu](dropdown-menu.md)'s gap 15 says why nsh keeps it.
6. **Where the focus goes as it closes is `nsh/base`'s, privately**: [DropdownMenu](dropdown-menu.md)'s gap 17, with
   the same `onCloseAutoFocus`.

## Decisions

1. **The items are `DropdownMenu`'s parts**, not a second set named `ContextMenu…`: a menu's rows are the same
   whatever opened it, the conventions rule out wrappers that only rename a component, and an app that offers the
   same actions behind a "…" button and the secondary button writes its items once and gives them to both.
2. **`trigger` is a slot**, as every overlay's here ([DropdownMenu](dropdown-menu.md), "Why the trigger is a
   slot"); the children are the items.
3. **No `placement`, `align` or offset**: a context menu belongs at the pointer.
4. **No trigger look**: the trigger is the app's element. A row that should stay lit while its menu is open follows
   `onOpenChange`.
5. **`contentClass` adds to the surface but does not override it.** docs/conventions.md asks for a look the app
   overrides with a class to be a generated class, not a typed style. The menu's surface is not, for now, for two
   reasons. It is the menu family's one surface: `DropdownMenu`'s (released), the same code, and the other popups on
   `nsh/base` (`Select`, `Combobox`, `DatePicker`) draw theirs the same way, so a `ContextMenu` whose class overrode
   what a `DropdownMenu`'s class cannot would give one family two rules. And its shadow, two layers from the
   `popover-shadow` tier, is `foundation`'s `shadow()`, an inline style by the conventions. So the surface stays the
   family's inline look, and an app changes it with the `popover-*` and `menu-*` tokens, a `ThemeScope`, or
   `contentStyle`, merged after the look. Moving every `nsh/base` popup's surface to a generated class, the shadow
   apart, is one change for the whole family, outside this component.
6. **A hold of 400 ms opens it on a touch screen**, `nsh/base`'s (`HOLD`), with the finger kept within 10 points
   (`SLOP`): shorter than the platforms' own long press, so the menu comes up while the finger is still down, as the
   system's context menus do; a finger that moves past the 10 points (a scroll starting) opens nothing. A finger
   resting that long on a row of a scrolling list does open it, as it would open the system's menu there. The timing
   is `nsh/base`'s, not a prop of this library (conventions.md, "What decides what").
7. **Tab leaves the menu in one press**: [DropdownMenu](dropdown-menu.md)'s Decisions 17, `nsh/base`'s menu behavior
   since nsh#4015. Tab and Shift+Tab close every level and move the focus on to the stop after the trigger (before
   it, on Shift+Tab), whether the keys or a pointer opened the menu.
