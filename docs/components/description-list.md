# DescriptionList

Status: implemented (P3). A read-only list of term and details pairs, HTML's `dl` / `dt` / `dd`: each term beside its
details or above them, in one column or several. No behavior.

## Usage

- The details of one object: an order (number, status, total, placed on), a profile (name, email, role), a file's or
  a record's metadata (size, created, modified, owner).
- A summary before a step is confirmed: what is about to be sent, booked or paid.
- A side panel or a card that shows the fields of the selected row of a list.
- Search terms: description list, definition list, key-value list, details list, data list, property list, metadata,
  label and value, `dl`, `dt`, `dd`.

## When not to use

| Need | Use instead |
|---|---|
| Rows that compare the same fields across many objects | `Table`, or `DataTable` for many rows, sorting and selection |
| Values the user edits | `Field` (a `horizontal` field has the same label-beside-value form) |
| A setting applied at once, with its name | A `Field` with a `Switch` |
| A notice about the object (read-only, overdue) | `Alert`, or a `Badge` in the details |

## Built on

`nsh/base` has no counterpart: it has no description list component (its text views render HTML's `dl` as rich text,
which is not a component of the app's). So there are no `nsh/base` props, events, parts or slots to compare (S3).
shadcn/ui has none either, so the names are HTML's (A3): `dl` is a *description list*, `dt` its *term*, `dd` the
*description details*; the pair, which HTML wraps in a `div`, is a `DescriptionItem`. This library composes `view`s
and `text`s.

```
DescriptionList          a grid of `columns` equal columns, the items filling it row by row
└─ DescriptionItem       one pair: a row (`horizontal`) or a column (`vertical`)
   ├─ DescriptionTerm    muted; `description-list-term-width` wide beside its details
   └─ DescriptionDetails the rest of the row, or under the term
```

No behavior: not focusable, no presses; the controls in the details (a `Button`, a link) work as usual.

### The common web kits

| | This library | Ant Design `Descriptions` | Chakra UI `DataList` | Radix Themes `DataList` | HTML |
|---|---|---|---|---|---|
| Parts | `DescriptionList`, `DescriptionItem`, `DescriptionTerm`, `DescriptionDetails` | `Descriptions`, `items` (`label`, `children`) | `Root`, `Item`, `ItemLabel`, `ItemValue` | `Root`, `Item`, `Label`, `Value` | `dl`, `div`, `dt`, `dd` |
| Term beside or above | `orientation`: `"horizontal"` \| `"vertical"` | `layout`: `"horizontal"` \| `"vertical"` | `orientation` | `orientation` | The app's CSS |
| Columns | `columns` (a number) | `column` (a number, or one per breakpoint) | — (the app's grid) | — | The app's CSS |
| An item across columns | The app's `class="col-span-2"` | An item's `span` | — | — | The app's CSS |
| Size | `size`: `Size` | `size`: `"default"` \| `"middle"` \| `"small"` | `size`: `"sm"` \| `"md"` \| `"lg"` | `size`: `"1"` \| `"2"` \| `"3"` | — |
| Borders | The app's classes (Decisions 4) | `bordered` (a table) | `variant`: `"subtle"` \| `"bold"` (label weight) | — | — |
| Term width | `description-list-term-width`, or a class on a term | `labelStyle` | — | `Label`'s `width` / `minWidth` / `maxWidth` | — |
| Title and extra | The app's heading above (`Card`) | `title`, `extra` | — | — | — |
| Semantics | A group, term then details read in order (Accessibility) | A `table` | `dl` / `dt` / `dd` | `dl` / `dt` / `dd` | `dl` / `dt` / `dd` |

Taken: the four parts as Chakra UI's and Radix Themes' (an item per pair, so the app writes any content in either
part), `orientation` as theirs and as `Field`'s, a column count as Ant Design's. Left out: a `title` / `extra` (a
`CardHeader`, or the app's heading), `bordered`, `colon` (punctuation is the app's words), per-breakpoint columns (the
app reads its window's width and sets `columns`), `labelStyle` / `contentStyle` (each part's `class` / `style`).

### Implementation

- **The root is a grid** of `columns` tracks of `minmax(0, 1fr)`: equal columns, a long word wrapping inside its
  column rather than widening it. Items fill it row by row; `description-list-column-gap` between columns and
  `description-list-row-gap` between rows. The gaps, the width (`w-full`) and the text size are generated classes, so
  the app's `class` goes over them (`gap-y-6`).
- **`horizontal`**: an item is a row, `description-list-horizontal-item-gap` between the term and the details, on
  their first baselines (`items-baseline`): the term's first line is level with the details' first line when either
  wraps and when the details hold something taller than a line (a `Badge`, a `Button`, a row the app centers around
  a button). The term is
  `description-list-term-width` wide and does not shrink: every term of the list as wide, so the details line up in a
  column (the alignment spine). The details take the rest of the row (`flex-1 min-w-0`).
- **`vertical`**: an item is a column, the term over the details, `description-list-vertical-item-gap` apart, both as
  wide as the item.
- **Text**: the root sets the text size and its line height for `size` (`text-control-*`, `foundation`'s line height)
  and the details' color; the term colors its own text `description-list-term-foreground`. A string child of a term or
  of the details is a text in those styles; an element child (a `Badge`, a `Button`, an `Icon`) is placed as it is, at
  the start, never in a text (`label_or_as_is`). The children of a term or of the details are a column.
- Each part's look is a generated class, so the app's `class` on a part goes over it: `class="w-24"` on a term,
  `class="col-span-2"` on an item, `class="items-end"` on details of numbers.
- **The icons** inside take the list's `size` (`provide_icon_size`) and their part's text color
  (`provide_text_color`).

## API

### Components

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `DescriptionList` | `<DescriptionList>` | `description_list()` | The props below, `children`, `class`, `style` | The root: a grid of `DescriptionItem`s |
| `DescriptionItem` | `<DescriptionItem>` | `description_item()` | `children`, `class`, `style` | One pair: a `DescriptionTerm` and its `DescriptionDetails` |
| `DescriptionTerm` | `<DescriptionTerm>` | `description_term()` | Same | The term; string children are wrapped in a text |
| `DescriptionDetails` | `<DescriptionDetails>` | `description_details()` | Same | The details; string children are wrapped in a text, elements placed as they are |

### `DescriptionList`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `orientation` | `orientation` | `"horizontal"` \| `"vertical"` (`Axis`) | `"horizontal"` | Each term beside its details (every term `description-list-term-width` wide) or above them |
| `columns` | `columns` | `number` (`u32`) | `1` | How many columns of items, of equal width, filled row by row; 0 is taken as 1 |
| `size` | `size` | `Size` | `"md"` | The text of every term and details, as a control's of that size (12 / 14 / 14 / 16), and the icons in them |
| `children` | `.child(..)` | elements | | Its `DescriptionItem`s, in order |
| `class` / `style` | `class` / `style` | | | The root, merged last |

`accessibilityLabel` is a host prop (R1): it names the list's group for screen readers ("Order details").

### The parts' props

| Component | TSX | Rust | Type | Description |
|---|---|---|---|---|
| `DescriptionItem` | `children` | `.child(..)` | elements | Its `DescriptionTerm` and `DescriptionDetails` |
| `DescriptionTerm` | `children` | `.child(..)` | string, elements | The term |
| `DescriptionDetails` | `children` | `.child(..)` | string, elements | The details: text, a `Badge`, a link, a `Button` |
| every part | `class` / `style` | `class` / `style` | | The part's root, merged last |

No events, no controlled values, no ref: the list has no behavior of its own.

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | The grid | `class` / `style` |
| `DescriptionItem`, `DescriptionTerm`, `DescriptionDetails` | Components of their own | Their `class` / `style` |

## Variants and sizes

- No `variant`: one look. Edges between rows or a bordered box are the app's classes (Decisions 4).
- `size` changes the text, as a control of that size: `text-control-xs` to `-lg` (12 / 14 / 14 / 16) on their line
  heights (16 / 20 / 20 / 24), and the icons in the parts. The gaps stay: a denser list sets `description-list-row-gap`
  in a `ThemeScope`, or a class.

### Look

| Part | Classes | Layout |
|---|---|---|
| `DescriptionList` | `grid w-full grid-cols-[repeat(n,minmax(0,1fr))] gap-x-8 gap-y-3 text-sm/5` | A grid of `columns` equal columns; `description-list-column-gap` (32) and `description-list-row-gap` (12); text `text-control-*` by `size` on its line height, in `description-list-details-foreground` |
| `DescriptionItem` (`horizontal`) | `flex min-w-0 flex-row items-baseline gap-4` | A row, `description-list-horizontal-item-gap` (16) between the parts, on their first baselines |
| `DescriptionItem` (`vertical`) | `flex min-w-0 flex-col gap-1` | A column, `description-list-vertical-item-gap` (4) between the parts |
| `DescriptionTerm` | `flex min-w-0 flex-col items-start text-muted-foreground`, `w-32 shrink-0` beside its details | Its children in a column, `description-list-term-foreground`; `description-list-term-width` (128) wide beside its details |
| `DescriptionDetails` | `flex min-w-0 flex-1 flex-col items-start text-foreground` | Its children in a column, at the start, the rest of the row; `description-list-details-foreground` |

## States

No hover / active / focus / disabled: the list is not interactive. The controls inside have their own states.

## Pointer and touch

Same look and size with a pointer and on touch screens: nothing in it is a target. A `Button` in the details grows to
`control-height-touch-*` by itself; the list does nothing extra.

## Accessibility

- Not a Tab stop; Tab moves to the controls inside as usual.
- The root has the `group` role, named by the app's `accessibilityLabel` (a host prop), so a screen reader announces
  the set ("Order details, group") and the user can skip it.
- The items, terms and details have no role (`none`): each term is read, then its details, in the order they are
  written, as a screen reader reads a `dl` whose `dt` / `dd` roles it does not announce. NSH has no `term` /
  `definition` roles (ARIA 1.2's, HTML's `dt` / `dd`; NSH gaps 1); when it adds them, the parts take them, with no
  change to the API.
- A term does not name its details as a label names a control: what the details hold is read as it is, so a `Button`
  in the details keeps its own name ("Copy", with its `accessibilityLabel` "Copy order number" where the words alone
  say too little).

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:description-list -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `description-list-term-foreground` | color | `muted-foreground` |  |
| `description-list-details-foreground` | color | `foreground` |  |
| `description-list-term-width` | length | `spacing × 32` | 128 |
| `description-list-horizontal-item-gap` | length | `spacing × 4` | 16 |
| `description-list-vertical-item-gap` | length | `spacing` | 4 |
| `description-list-row-gap` | length | `spacing × 3` | 12 |
| `description-list-column-gap` | length | `spacing × 8` | 32 |
<!-- /tokens -->

- The text size is the controls' (`text-control-*` by `size`), not a token of its own: a list of `size="sm"` beside
  `sm` buttons reads as one density.
- The term's width is a length, not a share of the row: terms are short words, and one width across a list's columns
  keeps its details lined up in each column. A list in a narrow place is `vertical`, or sets the token in a
  `ThemeScope` (or a class on its terms).

## Examples

```tsx
import { Text, View } from "nsh";
import {
  Badge, Button, DescriptionDetails, DescriptionItem, DescriptionList, DescriptionTerm,
} from "nsh-longbridge";

<DescriptionList accessibilityLabel="Order details">
  <DescriptionItem>
    <DescriptionTerm>Order</DescriptionTerm>
    <DescriptionDetails>A-1024</DescriptionDetails>
  </DescriptionItem>
  <DescriptionItem>
    <DescriptionTerm>Status</DescriptionTerm>
    <DescriptionDetails>
      <Badge variant="secondary">Shipped</Badge>
    </DescriptionDetails>
  </DescriptionItem>
  <DescriptionItem>
    <DescriptionTerm>Tracking</DescriptionTerm>
    <DescriptionDetails>
      <View class="flex-row items-center gap-2">
        <Text>1Z 999 AA1 0123 4567 84</Text>
        <Button size="xs" variant="outline" accessibilityLabel="Copy tracking number">Copy</Button>
      </View>
    </DescriptionDetails>
  </DescriptionItem>
</DescriptionList>

// Terms above their details, in two columns; the address across both.
<DescriptionList orientation="vertical" columns={2} size="sm">
  <DescriptionItem>
    <DescriptionTerm>Name</DescriptionTerm>
    <DescriptionDetails>Ada Lovelace</DescriptionDetails>
  </DescriptionItem>
  <DescriptionItem>
    <DescriptionTerm>Email</DescriptionTerm>
    <DescriptionDetails>ada@example.com</DescriptionDetails>
  </DescriptionItem>
  <DescriptionItem class="col-span-2">
    <DescriptionTerm>Address</DescriptionTerm>
    <DescriptionDetails>12 St James's Square, London</DescriptionDetails>
  </DescriptionItem>
</DescriptionList>
```

```rust
use nsh_core::geometry::Axis;
use nsh_longbridge::{
    BadgeVariant, Size, badge, description_details, description_item, description_list, description_term,
};

description_list()
    .accessibility_label("Order details")
    .child(
        description_item()
            .child(description_term().child("Order"))
            .child(description_details().child("A-1024")),
    )
    .child(
        description_item()
            .child(description_term().child("Status"))
            .child(description_details().child(badge().variant(BadgeVariant::Secondary).child("Shipped"))),
    );

description_list()
    .orientation(Axis::Vertical)
    .columns(2u32)
    .size(Size::Sm)
    .child(
        description_item()
            .child(description_term().child("Name"))
            .child(description_details().child("Ada Lovelace")),
    );
```

## NSH gaps

1. **No `term` / `definition` roles** (ARIA 1.2's, which HTML's `dt` / `dd` map to): screen readers read each term
   and its details as text, in order, inside the list's group (Accessibility). When NSH adds the roles, the parts
   take them.
2. **No subgrid**: a term cannot be as wide as the widest term of the list (CSS's `grid-template-columns: max-content
   1fr` with `subgrid` items); one width for every term (`description-list-term-width`) keeps the details lined up
   instead.

## Decisions

1. **HTML's names** (A3): `DescriptionList`, `DescriptionTerm`, `DescriptionDetails`, as `dl`, `dt` and `dd` are
   *description list*, *term* and *description details*; `DescriptionItem` for the pair HTML wraps in a `div`.
   `nsh/base` and shadcn/ui have no such component to take names from. Not `DataList` (Chakra UI's, Radix Themes'):
   NSH's `List` is a virtualized list of rows, and a second "list" of data would be confused with it.
2. **An item per pair** (L4, composition over switches): the app writes any content in a term and its details, and an
   item is the one thing a class spans across columns or draws an edge under. Not `items` as data: a description
   list holds a few pairs the app writes, not thousands (L4's data is for lists drawn by the thousand).
3. **`orientation` is NSH's `Axis`** (X4), `"horizontal"` and `"vertical"` as `Field`'s `orientation` names the same
   two forms (the label beside or above). Not `FieldOrientation`: its `responsive` value reads a `FieldGroup`'s width,
   which a list does not have. `horizontal` by default: the form of a details panel, as Ant Design's, Chakra UI's and
   Radix Themes' (D3: the neutral value is the common one; `Tabs`, `Stepper` and `ButtonGroup` default to it too). A
   mode, never a boolean (U1).
4. **No `divided` or `bordered` prop.** Edges are one screen's look (P5): `class="border-b pb-3 last:border-b-0
   last:pb-0"` on the items draws a line between rows, a `Card` around the list a box. A prop would be a second way to
   draw what a class already draws, as `Card`'s divider (card.md, Decisions 4).
5. **`columns`, a number** (`u32`), `nsh/base`'s `EmojiPicker` name and type for a grid's column count (A1), 1 by
   default. Not per breakpoint: the app reads its window's width and sets it.
6. **No `title`, `extra`, copy button, value masking, editing or empty-value placeholder.** A heading above the list
   is a `CardHeader` or the app's text; a copy button is a `Button` (with a `Tooltip`) in the details; masking, an
   editing form and what to show for a missing value ("—") are the app's, which knows its data.
7. **Same on touch screens**: nothing in the list is a target, so it does not grow; its controls grow by themselves.
