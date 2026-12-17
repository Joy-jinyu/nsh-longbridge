# Combobox

Status: implemented (P3).

A text field that filters a list as the user types and chooses one value, or several shown as chips. The field is
drawn by foundation's **field look** (the `input-*` tokens, as [Input](input.md)); the list by the **menu look** (the
`menu-*` tokens, owned by [DropdownMenu](dropdown-menu.md)) on the popup surface (owned by [Popover](popover.md)),
exactly as [Select](select.md)'s list.

## Usage

- A choice from a long list the user would rather type into than scroll: a country, a framework, a time zone, an
  assignee, a stock symbol of the app's own list; with `multiple`, several of them (labels, recipients, tags from a
  known set); with `creatable`, a tag input that also makes the typed text a new tag; a recent group while nothing is
  typed (the app's items, Examples).
- Search terms: combobox, autocomplete, typeahead, searchable select, filter select, multi-select, tag input, chips
  input, creatable, create option, match highlight, recent searches.

## When not to use

| Need | Use instead |
|---|---|
| A choice from a short fixed list, no typing | [Select](select.md) |
| A button that opens a list with a search field inside it (a "popup" combobox) | Not in P3: a later `searchable` on [Select](select.md) (its "Later") |
| Free text with suggestions the user need not take | An [Input](input.md); a suggestion list is not offered yet (Decisions 5) |
| Commands, searched | [Command](command.md) |
| Two to five options, all worth seeing | [RadioGroup](radio-group.md), [ToggleGroup](toggle-group.md) |
| A date | `DatePicker` |

## Built on

`nsh/base`'s `Combobox` (`crates/nsh-base/src/combobox.rs`) and its list (`listbox.rs`, shared with `Select`). This
library adds the field it draws around the input, the chevron and clear buttons, the chips, the look of the list (the
matched part of each title emphasized), the create row (`creatable`) and `size` / `invalid`; all other behavior is
`nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Value | `value: string[]` (controlled) / `defaultValue`; without `multiple` a choice replaces it and closes the list, with `multiple` it toggles the item and the list stays open; `onChange({ value })` on each change, `onConfirm({ value })` once as the list closes; Cmd+Return (Ctrl+Return off Apple's) confirms and closes |
| Query | Typing filters the items by title (a case-insensitive substring, in order; a section without matches goes); each opening starts from `defaultQuery`, else empty; `query` / `onQueryChange({ query })` when the app filters itself |
| The input | One value: shows the chosen title until the user types, selected when the input takes the focus (typing replaces it). Several: the query only |
| Opening | Typing, Down or Up (Down on the first enabled item when none is chosen, Up on the last), a press on the input (not in a browser: NSH gaps 12) or on the chevron button opens it, and a press on the input closes it again unless a typed query is showing (then it only places the caret); desktops: Tab into the input does not; touch screens: the tap that focuses the input opens it once |
| List keys | Up / Down (around the ends), Home / End, Page Up / Down, Return chooses, Escape, back and a press outside close (`"cancel"`, `"pressOutside"`), Tab or Shift+Tab close (`"focus"`) and move on; a new query highlights its first enabled match. With the list closed, Escape in the input inside a `Dialog`, `Sheet` or `AlertDialog` closes the dialog (this library's: [Dialog](dialog.md)'s Decisions 14) |
| Focus | The input keeps the keyboard focus while the list is open (the highlighted row is its active descendant); the clear and chevron buttons are no Tab stops |
| Presentation | Desktops: a popup below the field (`placement`, `align`), at least as wide as it and as its longest title (the check's room counted on the chosen rows only, every row with `multiple`: Select's Decisions 15), never taller than the room on its side. Touch screens: a sheet at the bottom over a backdrop |
| Rows | Virtualized: thousands of items make only the rows in view; sections from the items' `group`; `focus:` (highlighted), `selected:`, `disabled:` on each row |
| Clear button | With `cleanable`, while a value is set: a press clears it (`onChange({ value: [] })`) and gives the focus back to the input |
| Control | `open` / `defaultOpen` / `onOpenChange({ open, reason })`, `onOpen`, `onClose`, `onCancel` |
| Accessibility | The input a `combobox` (`expanded`, `hasPopup`, its value the chosen titles); the list a `listbox`, rows `option` with `selected` and `disabled`, headers `header`; the buttons hidden from screen readers |
| Terminal | A one-row field with ` ×` and ` ▾`, rows of titles with `✓`; this library's look does not apply there |

### Options are data

A combobox composed from parts on the web builds its list from them: an input with its trigger and clear buttons, a
content with an empty state, groups with labels, items, separators, and chips with their input for several values.
`nsh/base`'s `Combobox` takes its options as **data** (`items`), for the reasons Select gives (virtualized rows; the
filter, highlight and typeahead run over the titles; a component cannot read its children's props). So, as Select:

| A composed combobox's | This library |
|---|---|
| Items and a function drawing each | `items: SelectItem[]` (`{ value, title, disabled?, group? }`); a row's content by `renderItem` |
| Groups with a label | The items' `group`: a header with the group's title |
| The input with its trigger and clear buttons | `Combobox`'s `placeholder`, `showTrigger` (default `true`), `cleanable` (`nsh/base`'s name) |
| The content's side and alignment | `placement`, `align`, `contentClass` / `contentStyle` |
| The empty state | `empty` (a slot; default: "No items found.") |
| An item that makes the typed text a new value | `creatable` and `onCreate({ query })`: the library's row (Decisions 9) |
| Chips and their input | `multiple`: the library draws a chip per value before the input |
| Separators | None (Select's NSH gaps 3) |
| Value, query and open events | `onChange({ value })` / `onQueryChange({ query })` / `onOpenChange({ open, reason })` |
| A value that is an item, or a list | Always a list of values (`nsh/base`'s): one value is `[value]` |

### Implementation

- **Structure**: a `#[component] fn Combobox` whose root is `nsh_base::combobox()`, `items`, `multiple`, `value`,
  `defaultValue`, `query`, `defaultQuery`, `cleanable`, `open`, `defaultOpen`, `placeholder`, `disabled`,
  `accessibilityLabel`, `placement`, `align` and `renderItem` passed through; `offset` is `popover-offset`, `margin`
  `popover-margin`, as Select's.
- **The value**: the library always passes `nsh/base` a controlled `value`, its own signal when the app gives none (as
  Select), so the rows' checks and the chips read it, and a chip's remove button can change it (reporting `onChange`
  itself, its own signal following first).
- **The field**: `nsh/base`'s root view (a row: the prefix, the input, the clear button, the chevron button) is drawn
  with the field look on its root element: edge, fill, shadow and invalid edge from `foundation::field`'s
  `field_rest`, and the focus edge and ring (`field_focus`, the edge only on touch screens; kept while the list is
  open, Decisions 14) under `focus-within:`, while the input inside has the focus. `field_look` is these two with `focus-visible:`; the split is an addition to
  foundation. `nsh/base`'s root has no disabled state, so the disabled opacity is a binding. Height (`min-h`)
  `input-height-<size>`.
- **The input**: `nsh/base`'s part. Its look is a style binding set on the part's `inputStyle` prop (the builder's
  setter takes a style built once), the app's `inputStyle` merged after it, the app's `inputClass` passed through: no
  edge, no fill, no ring, `flex: 1`, `min-width: 0`, padding `input-padding-x-<size>` at the start (none beside
  chips, none at the end when a button follows or beside chips), beside chips placed over the chip row's slot (below),
  text `input-font-size-<size>` in `input-foreground`,
  placeholder `input-placeholder-foreground`. The list's parts are set the same way (`foundation::menu`).
- **The buttons**: the chevron goes in `nsh/base`'s `triggerButton` slot and the cross in its `clearButton` slot,
  each a view of this library's (not a library `Button`, which would take the press from `nsh/base`'s wrapper:
  Popover's NSH gaps 7) holding the icon, with the ghost button's hover fill. One button shows at a time: the chevron
  hides while the clear button shows (a slot is filled once, so the chevron is placed and hidden, not left out). The
  clear button's frame is a style binding on `nsh/base`'s wrapper and its hover a class made from the tokens (only
  `nsh/base` knows the wrapper's states). `clearButtonAccessibilityLabel` is the library's "Clear" (`labels`,
  translatable).
- **The chips** (`multiple`): a row of this library's in `nsh/base`'s `prefix` slot, one chip per value (its title from
  `items`), each with a remove button, then a slot at least 64 wide that takes the rest of the last row. The row fills
  the field and wraps; the input sits over the slot, so it follows the last chip on its row, or takes a row of its own
  below the chips when less than 64 is left (NSH gaps 2). On a desktop a remove button's press gives the keyboard focus
  to the input, as the clear button's does, so the field shows its focus and typing goes on: the row sits in a view that
  stays shown after the last chip goes, and the focus moves to the Tab stop after that view, the input (`nsh/base`'s
  `focus()` is out of the library's reach, NSH gaps 8). On a touch screen it leaves the focus where it is, as the clear
  button does: focusing the input would raise the software keyboard and open the list.
- **The chips' keys** (`multiple`): the library's, as `nsh/base`'s combobox has none (NSH gaps 4). While the input
  has the focus, nothing is typed and there are chips, it binds Backspace, Delete, Left and Right over the input's own
  keys (which do nothing in an empty input): Backspace removes the last chip, Left makes a chip active (the last,
  then each one before it), Right the one after it (past the last, the input again), and Backspace or Delete remove
  the active chip (Backspace then activates the chip before it, Delete the one after it). Right to left, Left and
  Right swap. The keyboard focus stays in the input; the active chip is drawn as focused. Typing, the focus leaving
  the field and the chip going end it. The field's focus is watched on the combobox's node (`ElementRef`'s focus in
  and out), as `nsh/base` gives no handle on its input.
- **The list**: Select's list drawing in `foundation::menu` (`list_look!`), which Select and Combobox call: the popup
  surface, list padding, the rows' look and highlight, the library's `renderItem` with the check (here shown for
  each value in the current value) and the group headings (`menu-label-*`), on `nsh/base`'s `popup*`, `list*`,
  `item*` and `group*` parts. The list's height, its padding inside, is capped at `combobox-list-max-height`; the
  popup shrinks with it.
- **The query**: the library holds it (the app's `query` when it sets one, else its own, starting empty, set to
  `defaultQuery` at each opening and once the list is gone) and always passes it to `nsh/base` as a controlled
  `query`, so the rows' emphasis and the create row read the very query the rows are filtered by, in the same turn
  (`nsh/base` tells a typed query only after filtering with it: NSH gaps 10). Its own query going back to
  `defaultQuery` is reported with `onQueryChange`, so an app watching it (a recent group, Examples) stays right.
- **The matched part**: without `renderItem`, a row's title is drawn by `foundation::menu`'s list row as runs of
  text, the first place the query matches it (`foundation::text_match`, the filter's own matching: ignoring case as
  `nsh/base` folds it) in `menu-item-match-font-weight`, the rest as before. The runs share the row's color, so the
  highlight, the disabled dimming and a theme's colors apply to them as to the title. An app's `renderItem` draws
  its rows as it likes (it can call the same splitting in Rust).
- **The create row** (`creatable`): while the query has text other than spaces and no item's title is the same text
  (ignoring case and spaces at the ends), the library adds one item after the app's: a value of its own no app value
  can be (it starts with a NUL character, and changes after each use) and the title "Create “<query>”" (`labels`'
  `create`, translatable), which holds the query, so `nsh/base`'s filter keeps it and screen readers read it. It is a
  row as any other for the keys, the pointer and the highlight (alone, it is highlighted as a query's first match
  is); the library draws it (a plus, then the words with the query in the match weight), even beside an app's
  `renderItem`. Choosing it reports `onCreate({ query })` (the query without the spaces at its ends) and no
  `onChange`; the value never holds the row's own value (`onChange` and `onConfirm` leave it out). Without
  `multiple` the list closes as after a choice; with `multiple` it stays open and the query is emptied (reported by
  `onQueryChange({ query: "" })`, which an app that sets `query` follows), ready for the next one. The app adds the
  item (and, to choose it, its value) in `onCreate`.
- **Empty**: `nsh/base`'s `empty` slot, holding the app's `empty` or the library's words, drawn by
  `foundation::menu`'s empty state, as Select's (only the color token differs), which the app's `empty` inherits.
- **Text styles and scope**: the popup resets inherited text styles and reads the `ThemeScope` around the
  `Combobox`, as Select's.
- **Field**: inside a [Field](field.md) the combobox joins it (`invalid`, `disabled`, and a `FieldSet`'s `disabled`),
  and the field's `FieldError` while it shows, else its `FieldDescription`, describes the input through `nsh/base`'s
  `accessibilityDescribedBy` (NSH gaps 6). A label's press reaches nothing: `nsh/base` gives no handle on its input
  (NSH gaps 8).

## API

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `items` | `items` | `SelectItem[]` / `Vec<SelectItem>` | `[]` | The options, in order (`nsh/base`'s type, Select's) |
| `multiple` | `multiple` | `boolean` | `false` | Several values, shown as chips; a choice toggles and the list stays open |
| `value` | `value` | `string[]` / `Prop<Option<Vec<SharedString>>>` | Uncontrolled | The chosen values; the app sets them in `onChange` |
| `defaultValue` | `default_value` | `string[]` | `[]` | The first value while uncontrolled |
| `query` | `query` | `string` / `Prop<Option<SharedString>>` | Uncontrolled | What is typed (controlled), for an app that filters `items` itself |
| `defaultQuery` | `default_query` | `string` | — | The query each opening starts with |
| `placeholder` | `placeholder` | `string` | — | Shown while the input is empty; with `multiple`, only while no value is chosen (Decisions 15) |
| `size` | `size` | `Size` | `"md"` | The field's height, type, padding and icons, and the rows'; Input's and Select's sizes |
| `disabled` | `disabled` | `boolean` | `false` | It does not open, takes no focus, is dimmed |
| `invalid` | `invalid` | `boolean` | `false` | The app rejects the value: the field look's red edge and ring; screen readers say invalid |
| `cleanable` | `cleanable` | `boolean` | `false` | A clear button while a value is set |
| `creatable` | `creatable` | `boolean` | `false` | A last row, "Create “<query>”", while no item's title is the query: choosing it reports `onCreate` |
| `showTrigger` | `show_trigger` | `boolean` | `true` | The chevron button at the end, hidden while the clear button shows. Read when made |
| `open` / `defaultOpen` | `open` / `default_open` | `boolean` | Uncontrolled / `false` | The list's open state |
| `placement` | `placement` | `Placement` | `"bottom"` | Desktops: the side of the field |
| `align` | `align` | `Align` | `"start"` | Desktops: the alignment along it |
| `renderItem` | `render_item` | `(entry: SelectEntry) => element` / `Renderer<SelectEntry>` | — | A row's content in place of its title (then no emphasis of the matched part); the library still draws the row and its check, and the create row |
| `empty` | `empty` | element (slot) | "No items found." | What the list shows while no item does |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call it; set it even beside a label (Input's G1) |
| `inputTestID` | `input_test_id` | `string` | — | The id UI tests find the text input by, `nsh/base`'s (`testID`, a host prop, stays on the root). Read when made |
| `class` / `style` | `class` / `style` | | | The field (the root): width and layout (`w-[240px]`) |
| `inputClass` / `inputStyle` | `input_class` / `input_style` | | | The text input; `inputStyle` merged after the library's |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | | | The chevron and clear buttons' icons |
| `chipClass` / `chipStyle` | `chip_class` / `chip_style` | | | Each chip (`multiple`) |
| `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The popup or sheet, as Select's |
| `itemClass` / `itemStyle` | `item_class` / `item_style` | | | Each row, as Select's |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | Each group header, as Select's |

Not exposed, though `nsh/base` has them: `footer` (no look for one yet; added with a look when asked for),
`prefix` / `suffix` (the field's own icons; [InputGroup](input-group.md) gives an `Input` its icons and buttons, not a
combobox, which draws its own field), `renderGroup` (the header is the group's title).

### Events

| TSX | Rust (`ComboboxEvent`) | Payload | When |
|---|---|---|---|
| `onChange` | `Change(Vec<SharedString>)` | `{ value }` | A choice, a toggle, the clear button, a chip's remove button |
| `onConfirm` | `Confirm(Vec<SharedString>)` | `{ value }` | The list closed: the value then, once per opening |
| `onQueryChange` | `QueryChange(SharedString)` | `{ query }` | The user typed; the combobox's own query went back to `defaultQuery` (the list gone, or opening); a choice or a created value emptied it (`multiple`) |
| `onCreate` | `Create(SharedString)` | `{ query }` | The create row was chosen (`creatable`): the query, without spaces at its ends |
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }` | The user asks to open or close the list |
| `onOpen` / `onClose` / `onCancel` | `Open` / `Close` / `Cancel` | — | Shown / gone / dismissed without a choice |

`nsh/base`'s events, forwarded; `onCreate` is the library's, and so are the query's resets (`nsh/base` makes them
silently).

### Ref

None yet: the library cannot reach `nsh/base`'s `focus()` (NSH gaps 8), so no `ComboboxRef` with `focus()` is
offered, a `Label`'s `htmlFor` cannot name a combobox, and a `FieldLabel`'s press reaches nothing.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The field: `nsh/base`'s row | `class` / `style` |
| input | The text input | `inputClass` / `inputStyle` |
| icon | The chevron, the cross | `iconClass` / `iconStyle` |
| chip | Each chosen value (`multiple`) | `chipClass` / `chipStyle` |
| content | The popup or sheet | `contentClass` / `contentStyle` |
| item | Each row | `itemClass` / `itemStyle` |
| label | Each group header | `labelClass` / `labelStyle` |

## Variants and sizes

No variants.

### The field

| `size` | Field height (pointer / touch) | Text | Start padding | Button (square) | Icon |
|---|---|---|---|---|---|
| `xs` | 24 / 32 | 12 / 14 | 8 | 16 / 24 | 12 |
| `sm` | 28 / 36 | 14 / 14 | 10 | 20 / 28 | 14 |
| `md` | 32 / 40 | 14 / 16 | 12 | 24 / 32 | 16 |
| `lg` | 36 / 48 | 16 / 16 | 12 | 28 / 40 | 16 |

- Height, text and padding are Input's tokens, so an Input, a Select and a Combobox of one `size` line up.
- **The buttons** are squares of the field's height − 8, inset 4 from the field's end and centered (`md`: 24). Their
  corners are concentric with the field's: `input-radius − 4` (4 at `md`), clamped at 0. Hover fill
  `button-ghost-hover` (the ghost button's), the icon `combobox-icon-foreground` (`muted-foreground`); pressed: that
  fill kept, sinking to `scale-active-sm` (0.9, a small control's sink; none with reduced motion), so a touch screen
  shows the press too. The input's end padding is 0 when a button follows (the button's inset is the gap).
- **Width**: as wide as its parent (`w-full min-w-0`, Input's), the app sets one with `class`: NSH's input has no
  intrinsic width to size it by.

### Chips (`multiple`)

| | |
|---|---|
| Field | At least `input-height-<size>` tall, growing as chips wrap; while there are chips, padding 4 within the field (with its edge) at the start, top and bottom, the buttons' inset, so the chips sit centered beside the buttons and a one-row field keeps its size; chips and input `spacing × 1.5` (6) apart |
| Chip | As tall as a button in the field (`input-height-<size>` − 8: 24 at `md`, 20 at `sm`; at least 16, its line of text), corners `input-radius − 4` (4), concentric with the field's like the buttons', fill `combobox-chip` (`muted`), text 12 (`text-xs`) `font-weight-medium` `combobox-chip-foreground` (`foreground`), padding `spacing × 1.5` (6) at the start, the title cut with an ellipsis |
| Remove | A square the chip's height, the `x` icon at 12, at 50% opacity, 100% under the pointer and pressed (sinking to `scale-active-sm`, 0.9, while pressed, none with reduced motion), no fill |
| Input | After the last chip, `spacing × 1.5` (6) from it, at least 64 wide, a chip's height, taking the rest of the row; on a row of its own when less is left |

### The list

The popup's titles and headings align with the field's text before any chips. The list and row split the
field's inset after accounting for the two border widths (Select's Decisions 20). The sheet keeps
`menu-sheet-padding` around the rows and `menu-item-padding-x` inside them.

Select's list, the same parts and values (Select's "The list"): the popup surface (`popover`, `popover-border`,
`popover-radius`, shadow tier 3), rows `menu-item-height-<size>` with the title and the check at the end
(each chosen value checked; at the start while `menu-item-check-side` is 1, dropdown-menu.md Decisions 19), group
headings in `menu-label-font-size` / `menu-label-foreground`, as wide
as the field and at least as `menu-min-width` and as its widest title (measured in `menu-item-match-font-weight`, the
weight a matched part takes; Select's Decisions 14), `popover-offset` (4) below it. Its height is at most
`combobox-list-max-height` (348, its padding inside: about eight and a half rows at `md`, so a cut row shows there is
more) and the room on its side; the popup shrinks with it.

The empty state: Select's (`foundation::menu`'s, one drawing for both lists): the words centered, 14,
`combobox-empty-foreground` (`muted-foreground`), `spacing × 3` (12) from the surface's top and bottom edges (the
empty list's own padding counted), `menu-item-padding-x` at the sides; the app's `empty` inherits the color and size
(Decisions 11).

**The matched part.** While the query has text, the first place it matches each title (as the filter matches:
ignoring case) is drawn in `menu-item-match-font-weight` (`font-weight-semibold`, 600), the rest of the title in the
row's regular weight; same color, size and line, the ellipsis still at the title's end. Only the first match: the
reason the row is there, without speckling a title with a one-letter query ("a" in "Alabama"). With an empty query,
and for an app's `renderItem`, titles are drawn as before.

**The create row** (`creatable`), the last row: a row of the list's size, a `plus` icon at the row's icon size where
the title starts, then "Create “<query>”" with the query in the match weight, cut with an ellipsis; no check. The
icon takes the row's color (the highlight's on the highlighted row).

Its edge, offset (4) and motion (`duration`) are the popup surface's, as every list's: one popup look (Popover's "The
popup surface"). Rows are one density step down, as Select's.

### Motion

Select's: fade and zoom from 95% over `duration`, none with reduced motion, `popover-animate` 0 to turn it off; no
slide (`nsh/base`'s `Combobox` has no `onPosition`, as `Select`). The sheet has `nsh/base`'s motion.

## States

The field takes the field look's states (Input's table), its focus on the input inside (`focus-within`):

| State | Look |
|---|---|
| Rest | Edge `input-border`, fill `input-background`, shadow 1 |
| Input focused (pointer) | Edge `input-border-focus`, ring `input-ring` |
| Input focused (touch) | The edge only |
| Invalid | Edge `input-border-invalid`; focused, ring `input-ring-invalid` |
| Disabled | `opacity-disabled` over the field, no presses, the arrow cursor |
| Open | The input keeps the focus, and the field its focus edge and ring (Decisions 14) |
| Placeholder | Input's placeholder color; with `multiple`, none beside chips (Decisions 15) |
| Button hover (pointer) | `button-ghost-hover` fill |
| Button pressed (chevron, clear) | `button-ghost-hover` fill, sinking to `scale-active-sm` (0.9; none with reduced motion) |
| Row highlighted, chosen, disabled, pressed on touch | Select's rows |
| A title the query matches | The first match in `menu-item-match-font-weight`; the row's colors in every state |
| Create row | A row as the others (highlight, press); the plus and the query's weight |
| Chip remove hover | Icon at 100% |
| Chip remove pressed | Icon at 100%, sinking to `scale-active-sm` (0.9; none with reduced motion) |
| Chip active (the keys: Left, Right) | The field's focus ring around the chip (`ring-width` in `input-ring`); touch screens: an edge of `border-width` in `ring` (the chip has no edge of its own to color) |

The field's colors, edge and ring transition over `duration` (the field look's); the rows' highlight changes at once.
The cursor is the I-beam over the input (native), the arrow on the buttons, chips and rows.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Field height | `input-height-<size>`: 24 / 28 / 32 / 36 | 32 / 36 / 40 / 48 (no hit slop: NSH gaps 9) |
| Buttons | 16 / 20 / 24 / 28 | 24 / 28 / 32 / 40; the chevron a vertical hit slop to 44 (none sideways: the input is beside it), the clear button none (NSH gaps 9) |
| Focus | The edge and the ring | The edge only |
| Opening | Typing, the arrow keys, a press on the input (not in a browser: NSH gaps 12) or the chevron | The tap that focuses the input, typing |
| List | A popup below the field, at least as wide as it | A sheet at the bottom (`nsh/base`'s), the menu's sheet look, rows 44 / 44 / 44 / 48 |
| Chip remove | The chip's height square: 16 / 20 / 24 / 28 | 24 / 28 / 32 / 40 square, a hit slop to 44 vertically |

On a phone the sheet and the software keyboard share the bottom of the screen with the input typed into: whether
the input stays visible above both is `nsh/base`'s placement, checked when phones are reviewed (the README's
platforms); the library adds nothing there.

## Accessibility

`nsh/base`'s (see Built on): the input is a `combobox` (`expanded`, `hasPopup`), its value the chosen titles; the list
a `listbox`, rows `option`s with `selected` / `disabled`, headers `header`s; the highlighted row is the input's active
descendant. `invalid` shows as the red edge only: `nsh/base`'s input takes no `invalid` state (NSH gaps 3). The
library hides its icons, names the clear button ("Clear"; `nsh/base` hides the button from screen readers, the input
saying whether a value is set) and each chip's remove button ("Remove" and the title: a button screen readers reach,
not a Tab stop). The chips' keys are the keyboard's way to the same buttons: the keyboard focus stays in the input,
and the active chip is not announced (NSH gaps 4); a removed chip is heard as the input's value changing.
`accessibilityLabel` names the combobox (Input's G1). The matched part's emphasis is the look only:
a row is read as its title. The create row is an `option` read as its words, "Create “web”" (its item's title), and
announced as the active descendant like any row.

## Tokens

The field reads the `input-*` tokens ([Input](input.md#tokens)), the rows and surface the `menu-*` and `popover-*`
tokens ([DropdownMenu](dropdown-menu.md#tokens), [Popover](popover.md#tokens)), the headers Select's
`menu-label-*`, the buttons' hover `button-ghost-hover`. Its own tokens are below. Generated from the code's
declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.

<!-- tokens:combobox -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `combobox-icon-foreground` | color | `muted-foreground` |  |
| `combobox-list-max-height` | length | `spacing × 87` | 348 |
| `combobox-empty-foreground` | color | `muted-foreground` |  |
| `combobox-chip` | color | `muted` |  |
| `combobox-chip-foreground` | color | `foreground` |  |
<!-- /tokens -->

- `combobox-icon-foreground` is `muted-foreground`, stronger than Select's chevron (`select-icon-foreground`, muted at
  50%): the combobox's chevron and cross are buttons of their own, the select's chevron a mark on a trigger.
- The group headings read the menu family's `menu-label-foreground` (`muted-foreground`) and `menu-label-font-size`
  (12), declared in `foundation::menu` (DropdownMenu's spec owns them): one owner for list looks, so a theme changing
  `menu-label-foreground` changes Select's and Combobox's headings.
- The matched part's weight is the menu family's `menu-item-match-font-weight` (`font-weight-semibold`), declared in
  `foundation::menu` beside the rows' other tokens, for the same reason: a searchable list of Select's would read it
  too. A theme sets it to 400 (the rows' regular weight) to draw no emphasis.
- Other tokens it reads: `text-xs`, `text-sm`, `font-weight-medium`, `opacity-disabled`, `icon-size-*`,
  `touch-target`, `overlay`, `shadow`, `duration`.

## Examples

```tsx
import { signal, Text } from "nsh";
import { Combobox, type SelectItem } from "nsh-longbridge";

const frameworks: SelectItem[] = [
  { value: "next", title: "Next.js" },
  { value: "sveltekit", title: "SvelteKit" },
  { value: "nuxt", title: "Nuxt.js" },
  { value: "remix", title: "Remix" },
  { value: "astro", title: "Astro" },
];

const framework = signal<string[]>([]);

<Combobox
  class="w-[240px]"
  items={frameworks}
  value={framework()}
  onChange={({ value }) => framework.set(value)}
  placeholder="Select a framework"
  cleanable
  accessibilityLabel="Framework"
/>

// Several values as chips.
const picked = signal<string[]>(["next"]);
<Combobox
  class="w-[320px]"
  multiple
  items={frameworks}
  value={picked()}
  onChange={({ value }) => picked.set(value)}
  accessibilityLabel="Frameworks"
/>

// Grouped, small, invalid until chosen, with an empty state of the app's.
<Combobox
  size="sm"
  items={timeZones}
  value={zone()}
  invalid={zone().length === 0}
  onChange={({ value }) => zone.set(value)}
  empty={<Text>No time zone matches.</Text>}
  accessibilityLabel="Time zone"
/>

// The app filters a server's results itself: it keeps the query and gives the items that match.
<Combobox
  items={results()}
  query={query()}
  onQueryChange={({ query: q }) => { query.set(q); search(q); }}
  value={user()}
  onChange={({ value }) => user.set(value)}
  placeholder="Search people"
  accessibilityLabel="Assignee"
/>

// Tags: the typed text becomes a new tag when none is called that.
const tags = signal<SelectItem[]>(knownTags);
const chosen = signal<string[]>([]);
<Combobox
  multiple
  creatable
  items={tags()}
  value={chosen()}
  onChange={({ value }) => chosen.set(value)}
  onCreate={({ query: title }) => {
    const value = `tag-${title.toLowerCase()}`;
    tags.set([...tags(), { value, title }]);
    chosen.set([...chosen(), value]);
  }}
  placeholder="Add tags"
  accessibilityLabel="Tags"
/>

// Recent choices while nothing is typed: the items are data, so the app gives a "Recent" group then, and the whole
// list once a query filters it. The query is the combobox's own; the app only watches it.
const typed = signal("");
const recent = signal<string[]>(["sin", "hnd"]);
<Combobox
  items={typed().trim() === "" ? withRecent(airports, recent()) : airports}
  onQueryChange={({ query: q }) => typed.set(q)}
  value={airport()}
  onChange={({ value }) => {
    airport.set(value);
    recent.set([...value, ...recent().filter((v) => !value.includes(v))].slice(0, 3));
  }}
  placeholder="Search airports"
  accessibilityLabel="Airport"
/>
// withRecent: the recent items under group "Recent", then the others under "All airports" (one value, one row).
```

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{SelectItem, Size, combobox};

let framework = signal(Vec::<SharedString>::new());

combobox()
    .app_class(Some("w-[240px]".into()))
    .items(vec![
        SelectItem::new("next", "Next.js"),
        SelectItem::new("sveltekit", "SvelteKit"),
        SelectItem::new("astro", "Astro"),
    ])
    .value(move || Some(framework.get()))
    .on_change(move |value: &Vec<SharedString>| framework.set(value.clone()))
    .placeholder("Select a framework")
    .size(Size::Sm)
    .cleanable(true)
    .accessibility_label("Framework")

// Tags that can be made: the app adds the item and chooses it.
let tags = signal(known_tags());
let chosen = signal(Vec::<SharedString>::new());
combobox()
    .multiple(true)
    .creatable(true)
    .items(move || tags.get())
    .value(move || Some(chosen.get()))
    .on_change(move |value: &Vec<SharedString>| chosen.set(value.clone()))
    .on_create(move |query: &SharedString| {
        let value = SharedString::from(format!("tag-{}", query.to_lowercase()));
        tags.update(|t| t.push(SelectItem::new(value.clone(), query.clone())));
        chosen.update(|c| c.push(value));
    })
    .accessibility_label("Tags")
```

`nsh/base` exports a `Combobox` too; an app using both renames one.

## NSH gaps

1. **The input, the clear button's wrapper, the rows and the popup are `nsh/base`'s parts**, whose Rust setters take
   styles built once: their look is set as bindings on the part style props, and what depends on states only
   `nsh/base` knows (the clear button's hover, the rows' highlight) as classes made from the tokens.
2. **The input is placed over the chips' slot, not flowed after them.** `nsh/base` places the app's `prefix` as one
   element before the input, so the input cannot wrap with the chips. The library ends the chip row with a slot and
   places the input over it (absolutely, from the slot's laid out frame in the row and where the row starts in the
   field, which the library measures (`ref.measure()`, the field and the row in one commit) as the row or the field lays
   out again: not the row's frame, which is in its parent, the field's view or one `nsh/base` holds the prefix in (NSH
   0.10), nor the field's padding, which the app may change, as it may the field's height), which looks as a web
   combobox's input flowing after the last chip; it follows a layout change once that layout is measured. A combobox
   root that laid its prefix's children and the input out in one wrapping row would flow the input after the chips.
3. **`invalid` on the input.** `nsh/base`'s `Combobox` takes no `invalid` and its input's accessibility state is
   `nsh/base`'s own (expanded, has a popup, disabled), so the library cannot add `invalid` to it: screen readers do
   not hear the combobox as invalid (the red edge shows). An `invalid` prop on `nsh/base`'s `Combobox` (as on its
   `Select`, which the library's trigger carries) would close it; the field's `FieldError` is still announced when it
   appears ([Field](field.md)).
4. **The chips' keys are the library's.** `nsh/base`'s combobox has no Backspace to remove the last chip and no arrow
   keys between chips, so the library binds them over its input while nothing is typed (Implementation). Its input's
   active descendant is `nsh/base`'s (the highlighted row), so screen readers are not told which chip the arrows
   reached; they hear the value change when one is removed. Chips as the input's own (an active descendant the app
   can set, or chips `nsh/base` draws) would close it.
5. **No separators in the list** (Select's NSH gaps 3).
6. **The described-by goes through `nsh/base`'s prop**: the input is `nsh/base`'s, so a field's description and error
   reach it through its `Combobox`'s `accessibilityDescribedBy` (Field's NSH gaps 5).
7. **The list's maximum height** goes on `nsh/base`'s list part (the scroll view of the rows). The headless test
   passes: the popup shrinks to the capped list (350 with its edges) rather than keeping the room's height, and to its
   rows for a short list.
8. **`nsh/base`'s `focus()` is out of reach.** Since NSH 0.10 `nsh/base`'s `Combobox` has a `focus()` method
   (`ComboboxApi`), reached through a `ComponentRef` on its element. The library cannot put one there: it already puts
   an `ElementRef` on that element (it measures the field to place the input beside the chips, and watches the field's
   focus), an element holds one ref (the later replaces the earlier), and a `ComponentRef` cannot measure or watch the
   focus. So the library offers no `ComboboxRef`, a `Label`'s `htmlFor` cannot name a combobox, a `FieldLabel`'s press
   reaches nothing (the combobox joins a field for its state only), and a chip's remove button (on a desktop) moves the
   focus to the Tab stop after the chips, the input, instead of calling `focus()`. It closes when an element can hold
   both refs, or a `ComponentRef` gives its element's.
9. **No hit slop on `nsh/base`'s input part and clear button's wrapper**: their Rust props take styles, and a hit slop
   is no style. On touch screens the field and the clear button take presses in their own bounds (the field is 40
   tall at `md`); the chevron, the library's own view, has its slop. A `hitSlop` on those parts would close it.
10. **The query is not readable.** `nsh/base`'s `Combobox` tells a typed query (`onQueryChange`) only after its
    list filtered with it, and goes back to `defaultQuery` (opening, the list gone) without telling. Rows drawn from
    the query (the matched part, the create row) would lag a keystroke behind and miss the resets, and the create
    row could miss the highlight a query's only match gets. So the library holds the query and passes it controlled
    (Implementation). A read-only query on `nsh/base`'s side (or `onQueryChange` before filtering, and on resets)
    would let it leave the query to `nsh/base`.
11. **No row of the list's own.** `nsh/base`'s list shows `items` only (its `footer` is below the rows, out of the
    keys' reach), so the create row is an item the library adds, with a value of its own that the library keeps out
    of the value it reports. An action row in `nsh/base`'s list (a row after the items that the keys reach and Return
    runs, reported by an event of its own) would replace it.
12. **In a browser a press on the input does not open the list.** NSH's web host keeps a press that lands in a text
    field for the field itself (the caret, the selection) and reports no press for it, so `nsh/base`'s input never
    hears the press that opens and closes the list: on a desktop browser the press only focuses the input. Typing,
    Down or Up and the chevron button open it as elsewhere, and a touch screen's browser opens it on the tap's focus.
    A press reported by the web host to a text field that listens for one (the field still placing the caret) would
    close it.
13. **The list's highlight and its ends are `Select`'s**: a highlight the pointer gave goes as it leaves the row or
    reaches a disabled one, while one the keys gave stays ([Select](select.md)'s NSH gaps 11, resolved by
    longbridge/nsh#4004); Up and Down go around the ends while Page Up and Page Down stop there, `nsh/base`'s design
    ([Select](select.md)'s NSH gaps 13, the same `nsh/base` list).
14. **A press on the input keeps a typed query (resolved by NSH).** Before longbridge/nsh#4004 (nsh after 0.8.0)
    `nsh/base`'s input opened and closed the list on each press, and a close ended what was typed (the input showed
    the chosen title again and the library reset the query), so a press to place the caret in a typed query lost it.
    Now a press on the input while the list is open with a typed query only places the caret; with nothing typed it
    still opens and closes the list. On the web the press does not reach the input at all (gap 12). The library adds
    nothing.
15. **To be confirmed: the clear button may open the list on a touch screen.** `nsh/base`'s clear button focuses the
    input after clearing, on every platform (its chevron does so on the desktops only), and on a touch screen the
    input's focus opens a closed list. If the platform reports that focus as the input's, a tap on the clear button
    clears the value and brings up the list's sheet and the keyboard. Not checked on a device: the headless engine
    does not tell. `nsh/base` focusing the input after a clear on the desktops only would rule it out.

16. **No header in the list's sheet** ([Select](select.md)'s NSH gaps 15, the same `nsh/base` list): `nsh/base`'s
    `Combobox` has a `footer` slot below the rows but none above them, so the sheet's title row of a phone app's
    pickers (`menu-sheet-header-visible`, drawn for `DatePicker`) cannot be added. Needs a `header` slot on
    `nsh/base`'s `ComboboxProps`. Its presentation is the token's, as Select's (Select's NSH gaps 14).

## Decisions

Settled in the P3 review:

1. **Options are data, the value a list** (`nsh/base`'s): as Select's Decisions 1; one value is `[value]`.
2. **One popup look**: the popup surface and offset shared with Select, not a ring and a larger offset of the
   combobox's own.
3. **The buttons are concentric with the field** (`input-radius − 4`): their corners follow the field's. Pressed, the
   chevron and the clear button keep the hover's fill and the chip's remove button its full opacity, all sinking as
   small controls do (`scale-active-sm`, 0.9), as `Tabs`' close button. They used to show nothing of a press (the
   buttons lost their fill, a web habit, and a touch screen, without hover, showed nothing at all: conventions.md,
   every state visible).
4. **A "popup" combobox** (a button-like trigger showing the value, the search field inside the popup) is not in P3:
   noted in [select.md](select.md)'s "Later" as a future `searchable` on `Select`.
5. **No free-text mode.** Some web comboboxes keep typed text that matches no item; `nsh/base`'s chooses only
   items. An autocomplete field (suggestions under an Input) waits for a real need and `nsh/base` support. Making
   the typed text a new item is another thing, and offered: `creatable` (Decisions 9), where the app adds the item.
6. **Library words**: "No items found." (`empty`'s default), "Clear" and "Remove", added to
   `labels` (`Label::NoItems`, `Label::Clear`, `Label::Remove`), translatable as the others.
7. **One list look, one owner**: Select's list drawing moved to `foundation::menu` (`list_look!`), shared by Select
   and Combobox, and the group headings' tokens moved into the menu family as `menu-label-foreground` and
   `menu-label-font-size` (renamed from `select-label-*`).

Added with the match highlight, the create row and recent items:

8. **The matched part is emphasized by weight, its first match only.** A list of options says why each row is there
   by its matched letters, in a heavier weight (`menu-item-match-font-weight`, semibold), not a color: a color of
   its own would fight the highlighted row's and the disabled dimming, while weight keeps the row's color in every
   state, light and dark. The first match only: it is the reason the row shows, and every match of a short query
   speckles the titles. The reverse (the typed part plain, the rest bold) suits a list of completions of what is
   typed (search suggestions), not a list of options, and is not offered. It matches as the filter does (the same
   case folding, including folds that change a text's length, and nothing the filter would not match), so a row
   never shows a match the filter did not make. The splitting (`foundation::text_match`) is the library's, for any
   list with a query (Select's search later). The library's rows only: `renderItem` is the app's drawing.
9. **`creatable` and `onCreate`**: a flag and an event, not a part. Options are data (Decisions 1) and the row is the
   library's own, as the empty state's words are: a part would only carry its words, which `labels` translates. The
   row shows while no item's title is the query (ignoring case and the spaces at its ends: "react" does not create
   a second "React"), last, so the matches come first and Return on a query with matches takes the first match; alone
   it is highlighted, so Return creates. The app makes the item (its value, perhaps from a server), so `onCreate`
   carries the query, not a value, and the library changes no value itself. With `multiple` the query is emptied after
   a creation (the tag input's rhythm: type, Return, type the next), and after a choice of an existing item too
   (Decisions 13).
10. **Recent items are the app's items.** Nothing in the API stopped a recent group; what was missing was knowing when
    the query is empty, since the combobox's own query went back to `defaultQuery` silently. Its resets are now
    reported with `onQueryChange`, so an app gives a "Recent" group while the query it watches is empty, without
    holding the query itself. An app that sets `query` resets it itself (in `onOpenChange`), as before. A value is
    one row: the recent ones are left out of the group after them.
11. **The app's `empty` inherits the empty state's look**: its words take `combobox-empty-foreground` and 14 as the
    library's do (and as Select's `empty` does), so `empty={<Text>No time zone matches.</Text>}` reads as the same
    quiet note, not as a row's text. A `<Text>` with its own color or size keeps them. Before, the app's words were the
    popup's foreground at the inherited size.
    Its spacing is Select's too, from one drawing (`foundation::menu`): 12 from the surface's edges above and below.
    It was 8 of its own, which the empty list's padding above made 16 over the words and 8 under them, so "No items
    found." sat lower than in Select and the two popups differed in height.

Added with the chips' keys:

12. **Backspace and the arrows reach the chips, the focus staying in the input.** The keys of the common multi-value
    comboboxes and tag inputs: Backspace in an empty input removes the last chip at once (no first press that only
    selects it: the chip's title is what was just chosen, and the list gives it back), Left and Right walk the chips,
    Backspace and Delete remove the walked one. The chips' buttons stay out of Tab's way (one Tab stop per field).
    No new API: the keys and the active chip are the library's own state.
13. **With `multiple`, a choice empties the query.** The common multi-value comboboxes clear what was typed once an
    item is chosen, so the next value is typed from the start and the list shows every item again; keeping the query
    (`nsh/base`'s own behavior, the library's before) left the typed text over a list the user had finished with. A
    choice by the pointer empties it too: the list stays open and shows every item, the chosen one checked. One value
    is unchanged: the choice closes the list, and the query goes back to `defaultQuery` as before. An app that holds
    `query` gets `onQueryChange({ query: "" })` and sets it.
14. **The focus ring stays while the list is open.** The input keeps the focus as the user types and picks, so the
    field keeps the look of a focused field: its edge and its ring, with the list 4 points below. Select drops its
    ring while its list is open (Select's Decisions 2): its trigger is a button the list answers, while a combobox's
    field is where the user goes on typing, and a ring that went at each opening and came back at each closing made
    the field look as if it lost the focus.
15. **With `multiple`, no placeholder beside chips.** The chips say what is chosen; the placeholder after them read
    as a value of its own and took room from the input. It shows while nothing is chosen, as one value's does.
