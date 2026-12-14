# ButtonGroup

Status: implemented. Buttons, a split button, a field and a select joined into one row or column: `ButtonGroup`
joins the library's `Button`, `Input`, `Select` and a `DropdownMenu` whose trigger is a `Button`, with shared outer
corners and one line between items; `ButtonGroupSeparator` draws a line between filled buttons, and `ButtonGroupText`
puts words in a box of their own among them.

## Usage

- Related actions side by side as one control: Undo / Redo, Previous / Next, zoom out / 100% / zoom in, Archive /
  Report / Snooze.
- A split button: the main action and a chevron that opens a [DropdownMenu](dropdown-menu.md) of the other ones (Save
  ▾: Save as, Save a copy).
- A field and its action: a search field and its Search button, a URL and Copy, an amount and its currency `Select`.
- A `Select` beside the buttons it goes with (a sort order and its direction), or a label before it ("Sort by").
- A column of actions (`orientation="vertical"`), each as wide as the widest.
- Search terms: button group, split button, segmented buttons (actions), joined buttons, attached buttons, input with
  button, input addon button, combo button, menu button with default action, toolbar group.

## When not to use

| Need | Use instead |
|---|---|
| One option of a few, or several on or off (alignment, view mode, bold / italic) | [ToggleGroup](toggle-group.md): the items hold a value and the arrow keys move between them |
| Icons, words or small buttons inside one field's edge (a search icon, a clear "×", `https://`) | [InputGroup](input-group.md) |
| A row of separate buttons, each with its own corners (a dialog's footer) | A row (`flex-row gap-2`) of `Button`s |
| A toolbar: one Tab stop whose arrow keys move between its buttons | `nsh/base`'s `Toolbar` |
| The bulk actions of a selection | [SelectionBar](selection-bar.md) |

## Built on

`nsh/base` has no button group. Its `Toolbar` is a different thing: a single Tab stop that moves the focus between its
items with the arrow keys (WAI-ARIA's toolbar pattern), and it draws nothing. A button group changes only how its items
look: each item keeps its own Tab stop, keys and role, and the group is a `group` for screen readers. So
`ButtonGroup` is the library's own view, not a wrapper of an `nsh/base` component (conventions, "What decides what":
nothing to wrap).

| `nsh/base` | Here |
|---|---|
| `Toolbar` (one Tab stop, arrows between items, the `toolbar` role) | Not taken: a button group keeps its items' own Tab stops and keys; an app that wants a toolbar's keys puts its buttons in `nsh/base`'s `Toolbar` |
| `ToolbarSeparator` (a separator for screen readers, skipped by the arrows) | `ButtonGroupSeparator` is decorative: the group has no arrow keys to skip it, and screen readers do not need the line |
| `ToggleGroup` | The library's [ToggleGroup](toggle-group.md), for options that hold a value |

### How items join

The library's controls read the group's context (conventions, "Context instead of ancestor selectors"); NSH has no
child selectors, so the group cannot style its children itself:

- **The group's own children** (`Button`, `Input`, `ButtonGroupText`) take their place in it from NSH's `first:` and
  `last:` variants: no corners but the first item's start corners and the last item's end corners (top and bottom in
  a column). An item with an edge keeps it on all four sides and, but the first, steps back over the item before it
  by its edge's width (a negative start margin, top in a column), so two edges at a boundary are one line, and an
  edged item after a filled one closes its own start side. The corners and the step are classes made from the
  tokens (`button-radius` / `input-radius`, `border-width` / `input-border-width`), as
  [ToggleGroup](toggle-group.md)'s joined items do.
- **Items drawn inside `nsh/base`'s views** (a `Select`'s trigger, a `DropdownMenu`'s `Button` trigger) cannot read
  their place that way: those views do not hand their place in the row on to what is inside them (NSH gaps 1). The
  component's root, the group's child, measures where it is in the group (its frame against the group's, after each
  layout that changes either), and the trigger draws the same corners and step from that.
- **Only the items join.** The group reaches its direct children; the library's other components that may sit in a
  group (`Popover`, `Tooltip`, `Dialog`, `AlertDialog`, `Sheet`, `ContextMenu`, `Combobox`, `DatePicker`) end it for
  what they hold, so a `Button` trigger of a popover in a group keeps its corners, edge and hit slop.
- On a touch screen an item's hit slop does not reach along the row (it would take its neighbors' presses), as a
  joined toggle's.
- Inside an item nothing joins (a button's content, an `InputGroup`'s field and buttons), nor in an overlay's content
  (a menu's or a popover's buttons).

## API

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `ButtonGroup` | `<ButtonGroup>` | `button_group()` | The row (or column) and its `group` role |
| `ButtonGroupSeparator` | `<ButtonGroupSeparator>` | `button_group_separator()` | A line between two items |
| `ButtonGroupText` | `<ButtonGroupText>` | `button_group_text()` | Words in a box joined to the items beside it |

### `ButtonGroup`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `orientation` | `orientation` | `"horizontal"` \| `"vertical"` (`nsh_core::geometry::Axis`) | `"horizontal"` | Which way the items run: a row, or a column as wide as its widest item (each item stretched to it) |
| `children` | `.child(..)` | elements | — | The items, direct children: `Button`, `DropdownMenu` with a `Button` trigger, `Input`, `Select`, `ButtonGroupText`, `ButtonGroupSeparator` |
| `accessibilityLabel` | `accessibility_label` | `string` | — | A host prop (api-design.md R1): what screen readers call the group ("Text formatting", "Pagination") |
| `class` / `style` | `class` / `style` | | | The root, merged last: a width (`w-80`, `w-full`) for a field in it to grow |

No events, no `size` and no `variant`: each item keeps its own, so a group can mix an `outline` field and a `default`
button; give the items of a group one `size` so they are one height. No `disabled`: disable the items.

### `ButtonGroupSeparator`

No props of its own; `class` / `style` reach the line. It runs across the group: a vertical line in a row, a
horizontal one in a column, as long as the group is thick (`self-stretch`).

### `ButtonGroupText`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `size` | `size` | `Size` | `"md"` | Its height, text, icon and padding, as a `Button` of the same size |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | The text part each string child sits in |
| `children` | `.child(..)` | string, elements | — | A few words, an `Icon` before or after them |
| `class` / `style` | `class` / `style` | | | The box, merged last |

No events: it is not pressed or focused.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | `ButtonGroup`'s row or column | `ButtonGroup`'s `class` / `style` |
| separator | `ButtonGroupSeparator`'s line | its `class` / `style` |
| text | `ButtonGroupText`'s box | its `class` / `style` |
| `label` | A text wrapping each string child of `ButtonGroupText` | `labelClass` / `labelStyle` |

The items are the app's components, styled by their own props.

## Variants and sizes

### Look

| | |
|---|---|
| Group | A row (`orientation="vertical"`: a column), items stretched across it, no gap, as wide as its items (`w-fit`); a field in a wider group fills the room the buttons leave |
| Corners | The first item's start corners and the last item's end corners (a column: top, bottom), each item's own radius (`button-radius`, `input-radius`: 8); none between items. Logical: in a right-to-left layout the first item is on the right |
| Edges | One line per boundary: an item with an edge (an `outline` button, a field, a select, a text) keeps all four sides and, but the first, steps back over the item before it by its edge's width, its start side drawn over the item before's end side. Mixed variants keep every side: an edged item after a filled one (`default`, `secondary`) draws its start side over the fill's last point; before one, its end side |
| Shadows | Each item keeps its own (`outline` buttons and fields: `xs`, which falls below them only) |
| Separator | `border-width` thick, `button-group-separator` (`input`), across the group; between `default`, `secondary` or `destructive` buttons, whose fills would run together. Before an edged item it is covered by that item's step back: leave it out there |
| Text | A `Button`'s height, padding and type at its `size` (24 / 28 / 32 / 36, touch 32 / 36 / 40 / 48), `button-group-text` (`muted`) fill, `button-group-text-foreground` words, the outline button's edge and shadow (`button-outline-border`, `button-outline-shadow`), medium weight, never wrapped |

Sizes come from the items: a `Button`, an `Input`, a `Select` and a `ButtonGroupText` of one `size` are one height.

## States

The group has none: each item keeps its states (hover, pressed, focus-visible, disabled, invalid, a select's or
menu's open look). In a group, an item's focus ring is drawn inside its edge (`ring-inset`, conventions.md
"Drawing"), the width and colors it has alone, so no neighbor covers any of it (NSH gaps 4). Its edge turns to its
focus color; at its end side, an edged item after it draws its own start side over it.

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| Item heights | The items' (`button-height-<size>`, `input-height-<size>`) | Their touch heights |
| Hit area | Each item | Below `touch-target` (44): a hit slop across the row only (above and below in a row, at the sides in a column) |
| Hover, focus | The items' | The items' |

## Accessibility

- The root is a `group`, named by `accessibilityLabel`: screen readers say the name as they enter it ("Pagination,
  group"). It adds no keys: Tab goes through its items one by one, each a `button`, a text field or a select's
  `combobox` as alone. A menu's trigger in it says that it opens a menu, and whether it is open.
- An icon-only button needs an `accessibilityLabel` ("More save options"), as alone.
- `ButtonGroupText` is read as text in its place; `ButtonGroupSeparator` is hidden from screen readers.
- A field with no visible label in a group (a search field and its button) takes an `accessibilityLabel`, or a
  [Field](field.md) around the group, whose label then names the field.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.

<!-- tokens:button-group -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `button-group-text` | color | `muted` |  |
| `button-group-text-foreground` | color | `foreground` |  |
| `button-group-separator` | color | `input` |  |
<!-- /tokens -->

- The items read their own tokens ([button.md](button.md#tokens), [input.md](input.md#tokens),
  [select.md](select.md#tokens)); a text's height, padding, corners, edge and shadow are a button's (`button-height-*`,
  `button-padding-x-*`, `button-radius`, `button-outline-border`, `button-outline-shadow`).
- Other tokens it reads: `border-width` (the separator's thickness, the text's edge), `font-size-*`,
  `font-weight-medium`, `icon-size-*`, `spacing` (the text's gap), `shadow`.

## Examples

TSX:

```tsx
import { Icon } from "nsh-icon";
import { ChevronDown, ChevronLeft, ChevronRight, Search } from "nsh-icon-lucide";
import {
  Button,
  ButtonGroup,
  ButtonGroupSeparator,
  ButtonGroupText,
  DropdownMenu,
  DropdownMenuItem,
  Input,
  Select,
} from "nsh-longbridge";

// Related actions.
<ButtonGroup accessibilityLabel="Pagination">
  <Button variant="outline" iconOnly accessibilityLabel="Previous"><Icon icon={ChevronLeft} /></Button>
  <ButtonGroupText>3 of 12</ButtonGroupText>
  <Button variant="outline" iconOnly accessibilityLabel="Next"><Icon icon={ChevronRight} /></Button>
</ButtonGroup>

// A split button: a separator between the two fills.
<ButtonGroup accessibilityLabel="Save">
  <Button onPress={save}>Save</Button>
  <ButtonGroupSeparator />
  <DropdownMenu align="end" trigger={<Button iconOnly accessibilityLabel="More save options"><Icon icon={ChevronDown} /></Button>}>
    <DropdownMenuItem onSelect={saveAs}>Save as…</DropdownMenuItem>
    <DropdownMenuItem onSelect={saveCopy}>Save a copy</DropdownMenuItem>
  </DropdownMenu>
</ButtonGroup>

// A field and its action, as wide as the page allows.
<ButtonGroup class="w-full max-w-80" accessibilityLabel="Search">
  <Input placeholder="Search…" accessibilityLabel="Search" />
  <Button variant="outline" iconOnly accessibilityLabel="Search"><Icon icon={Search} /></Button>
</ButtonGroup>

// A label, a select and a button.
<ButtonGroup accessibilityLabel="Sort">
  <ButtonGroupText>Sort by</ButtonGroupText>
  <Select items={orders} value={order()} onChange={({ value }) => order.set(value)} accessibilityLabel="Sort by" />
  <Button variant="outline" onPress={apply}>Apply</Button>
</ButtonGroup>

// A column.
<ButtonGroup orientation="vertical" accessibilityLabel="Zoom">
  <Button variant="outline" iconOnly icon="plus" accessibilityLabel="Zoom in" />
  <Button variant="outline" iconOnly icon="minus" accessibilityLabel="Zoom out" />
</ButtonGroup>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{
    ButtonVariant, IconName, button, button_group, button_group_separator, dropdown_menu,
    dropdown_menu_item,
};

button_group()
    .accessibility_label("Save")
    .child(button().on_press(move |_: &_| save()).child("Save"))
    .child(button_group_separator())
    .child(
        dropdown_menu()
            .trigger(
                button()
                    .icon_only(true)
                    .icon(IconName::ChevronDown)
                    .accessibility_label("More save options"),
            )
            .child(dropdown_menu_item().on_select(move || save_as()).child("Save as…")),
    )
```

## NSH gaps

1. **`nsh/base`'s views around a trigger do not hand their place on.** A `Select`'s trigger and a `DropdownMenu`'s
   trigger slot sit inside views `nsh/base` makes; NSH's `first:` / `last:` on the trigger read its place among those
   views' children (the only one), not the component's place in the group. The component measures its place instead
   (How items join). The engine lays a frame out and runs `onLayout` before it sends that frame, so the first frame
   the host draws already shows the trigger joined (a test checks the first style the host gets). Should a frame ever
   be drawn unmeasured, the trigger draws as alone (whole corners, no step back), never cut. If those views handed
   their place on to their content (as NSH's `Each` rows do), the triggers would take the classes the other items
   take.
2. **The items' places are read from `first:` and `last:`** ([ToggleGroup](toggle-group.md)'s NSH gaps 1): an item
   the app wraps in a view of its own is the first and last child of that view. Keep the items direct children (or in
   `Each`).
3. **Only the library's items join.** `nsh/base`'s controls and the app's own views in a group keep their corners;
   other library components (`Combobox`, `DatePicker`, `InputGroup`, `Toggle`, a `Popover`'s or `Tooltip`'s trigger)
   are placed as they are, for now: they end the group for what they hold (How items join). NSH has no way to tell
   a group's child from a deeper descendant, so an app's own component in a group passes the group on to the library
   items it makes: right for one that makes a single item, wrong for one that makes a structure of its own (keep
   such a component out of a group, or its items direct children).
4. **A raised item leaves the Tab order.** A focused item is not raised over its neighbors (as a joined
   [ToggleGroup](toggle-group.md) item is): NSH moves a view whose `zIndex` changes to the end of its parent's native
   children, which is also the order Tab follows, so a raised button would send Tab from the first item past its
   neighbors. A toggle group is one Tab stop and does not meet it. The ring is drawn inside the item's edge instead
   (States). If a `zIndex` changed only the stacking, a focused item could be raised and its ring drawn outside, as
   alone.

## Decisions

1. **No `size` or `variant` on the group.** The items keep their own, as a row of buttons does: a group can hold an
   `outline` field and a `default` button, and a `Button`'s `size` has no "not given" to inherit into (api-design.md
   D4). The examples give every item the same `size`.
2. **A `group`, not a `toolbar`.** Each item keeps its Tab stop and keys; a toolbar's single Tab stop and arrow keys
   are `nsh/base`'s `Toolbar`. The role tells screen readers the items belong together and carries the group's name.
3. **`ButtonGroupSeparator` takes its direction from the group** (across it), so it has no `orientation` of its own,
   and is decorative (api-design.md R5).
4. **`ButtonGroupText` earns its place** for a label or a unit that sits among the items with their height and edge
   ("Sort by" before a select, "3 of 12" between two buttons), which a `Label` or an `InputGroupAddon` (inside a field)
   does not draw. It reads a button's size tokens, so it lines up with buttons of the same `size`.
5. **No `Button` part of the group** (`ButtonGroupItem`): the items are the library's own components, which join by
   context, so the app keeps writing `Button`, `Input` and `Select` with their full APIs (conventions, "Out of
   scope": no wrapper that only renames a component).
