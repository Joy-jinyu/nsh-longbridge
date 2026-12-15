# Item

Status: implemented (P3). A row of a list or of a settings page: a media (an icon, an avatar or an image) at its
start, a title and a description, and actions at its end; a header and a footer on lines of their own. No behavior.

## Usage

- A settings row: an icon, what the setting is, a line about it, and a `Switch` or a `Button` at the end.
- A row of a list of people, files, devices or integrations: an avatar or an image, a name, a detail, and a button or
  a menu's trigger.
- A notice in a list ("Your profile has been verified", with "Review").
- A tile with an image across its top (`ItemHeader`) or a note below it (`ItemFooter`).
- Search terms: item, list item, list row, settings row, preference row, cell, list tile, media object, row with
  actions.

## When not to use

| Need | Use instead |
|---|---|
| A row the user presses or selects as a whole | A `Button` in `ItemActions`; rows with selection and keys: `Tree`, `DataTable`, `Select`, `Command` |
| Rows with columns, sorting or thousands of rows | `Table`, `DataTable` |
| A form control with its label, help and error | `Field` (its horizontal `FieldContent`, choice cards) |
| A surface with a title area, a body and a footer | `Card` |
| A notice that stands on its own in the page | `Alert` |
| Nothing to list yet | `Empty` |

## Built on

`nsh/base` has no counterpart: it has no list-row component (its lists, `VirtualList`, `Select`, `Tree`, draw their
rows from data). So there are no `nsh/base` props, events, parts or slots to compare (S3); the names come from the
look's vocabulary (A3): `Item`, `ItemGroup`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`,
`ItemActions`, `ItemHeader` and `ItemFooter`, `Item`'s `variant` `default` / `outline` / `muted` and `ItemMedia`'s
`variant` `default` / `icon` / `image`, as shadcn/ui's. This library composes `view`s and `text`s.

```
ItemGroup                 optional: a column of items, announced as a list
└─ Item                   a row that wraps: header and footer take a line each
   ├─ ItemHeader          optional: a line across the top
   ├─ ItemMedia           optional: an icon in a square, an image, or its content as is
   ├─ ItemContent         the words, taking the room left
   │  ├─ ItemTitle
   │  └─ ItemDescription
   ├─ ItemActions         optional: buttons, a switch, a menu's trigger
   └─ ItemFooter          optional: a line across the bottom
```

No behavior: not focusable, no presses; the controls in `ItemActions` (and anywhere in the item) work as usual.

Compared with shadcn/ui's `Item` family:

| shadcn/ui | Here | Why |
|---|---|---|
| `Item` `asChild` (an `a` that makes the row a link) | Not taken | No pressable whole row (Decisions 1) |
| `Item` `size` `default` / `sm` | `size` `xs` / `sm` / `md` / `lg` | The library's `Size` (conventions, "API"); `md` is shadcn/ui's `default`, `sm` its `sm` |
| `ItemSeparator` | Not taken: `Separator` between items | It is a `Separator` with no margin, which the library's already is: a part that only renames a component is not made (conventions, "Out of scope"; Decisions 4) |
| `ItemGroup` `role="list"` | The `list` role | NSH has no `listitem` role, so the items have none (Accessibility) |
| The rest | Taken, with their names and looks | |

### Implementation

- **The root is a row that wraps** (`flex-row flex-wrap items-center`), its parts `item-gap-*` apart both ways.
  `ItemHeader` and `ItemFooter` are `basis-full`, so each takes a line of its own; the media, the content and the
  actions share the line between them.
- **Its padding, corners, edge and fill** are generated classes, by `size` and `variant`, so the app's class goes over
  them (`class="px-0"`, `class="rounded-none"`). The edge is `border-width` wide in every variant, transparent but
  for `outline`, so the variants keep one size.
- **Its text**: the root sets the control text size of its `size` (`text-control-*`) on its line height, and its
  color: inside a library part that colors its text (a `Card`, a `Dialog`) an item keeps that color, elsewhere it
  sets `foreground` (NSH's own text color, where nothing sets one, is black in both appearances). Icons in the item
  take its `size`'s icon size when they have none of their own.
- **`ItemContent`** grows into the room the media and the actions leave (`flex-1 min-w-0`), a column with the title
  and the description `item-content-gap` apart.
- **`ItemTitle`** is a row as wide as its content (`w-fit`): a string child is its words, in a text with the title's
  styles (the item's text size, `font-weight-medium`); an element child (a `Badge`) sits beside them,
  `item-title-gap` apart.
- **`ItemDescription`** is a `text` in `item-description-foreground`, cut after two lines (`line-clamp-2`, a class:
  `class="line-clamp-none"` keeps every line).
- **`ItemMedia` beside the title's first line**: in CSS, `group-has-[[data-slot=item-description]]/item:self-start`
  moves the media to the top of an item that has a description. NSH has no `:has()`, so this library uses context:
  `Item` provides a count of its descriptions that each `ItemDescription` raises when it mounts and lowers in its
  `cleanup` (as `CardHeader` counts its actions), and the media is `self-start` while it is above 0.
- **Centered on the title's first line**: shadcn/ui moves the media down a fixed 2 (`translate-y-0.5`), which centers a
  16 icon on a 20 line but not on the other sizes' lines (12 on 16, 16 on 24). Here the media, beside a description,
  is at least as tall as the title's line (`min-height`: the line height of the item's text, 16 / 20 / 20 / 24 by
  `size`) and centers its content in it: content smaller than the line (an icon at the item's size) is centered on the
  title's first line at every size (2 / 3 / 2 / 4 down); content taller than it (the 32 icon square, an avatar, an
  image) starts with the title. No translation and no token: the offset follows the text size and the media's own
  size.
- **`ItemMedia`'s looks**: with `default` its content is placed as it is (an `Avatar`, an icon at the item's icon
  size). With `icon` it is a square `item-media-size` (32) with a `border-width` edge in `item-media-border`, a fill
  `item-media`, `radius-sm` corners, its content centered in `item-media-foreground`, and gives the icons inside
  `item-media-icon-size` (16) when they have no `size` of their own. With `image` it is a square
  `item-media-image-size` (40) with `radius-sm` corners that clips its content; the image fills it with its own
  `class="size-full"` (NSH has no child selectors for shadcn/ui's `[&_img]:size-full`). Its side, corners, edge, fill
  and text color are generated classes: the app's `class` goes over them.
- **`ItemActions`**, **`ItemHeader`** and **`ItemFooter`** are rows, centered across; the header's and the footer's
  children are spread to their ends (`justify-between`).

## API

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `ItemGroup` | `<ItemGroup>` | `item_group()` | `children`, `class`, `style` | A column of items, announced as a list |
| `Item` | `<Item>` | `item()` | The props below, `children`, `class`, `style` | The row |
| `ItemMedia` | `<ItemMedia>` | `item_media()` | The prop below, `children`, `class`, `style` | An icon in a square, an image, or its content as is; decorative |
| `ItemContent` | `<ItemContent>` | `item_content()` | `children`, `class`, `style` | The title and the description |
| `ItemTitle` | `<ItemTitle>` | `item_title()` | Same | The title; string children are its words, elements (a badge) sit beside them |
| `ItemDescription` | `<ItemDescription>` | `item_description()` | Same | The description, cut after two lines; string children are wrapped in a text |
| `ItemActions` | `<ItemActions>` | `item_actions()` | Same | The actions at the end: buttons, a switch, a menu's trigger |
| `ItemHeader` | `<ItemHeader>` | `item_header()` | Same | A line across the top |
| `ItemFooter` | `<ItemFooter>` | `item_footer()` | Same | A line across the bottom |

### `Item`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"outline"` \| `"muted"` (`ItemVariant`) | `"default"` | How it is drawn: `default` no edge and no fill; `outline` an edge; `muted` a faint fill (Variants) |
| `size` | `size` | `"xs"` \| `"sm"` \| `"md"` \| `"lg"` (`Size`) | `"md"` | Its padding, the gap between its parts, its text and its icons (Sizes) |
| `children` | `.child(..)` | element | | Its parts |
| `class` / `style` | `class` / `style` | | | The row |

### `ItemMedia`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"icon"` \| `"image"` (`ItemMediaVariant`) | `"default"` | How the media is drawn: `default` its content as it is; `icon` an icon in a bordered, tinted square; `image` an image cut to a square (Variants) |
| `children` | `.child(..)` | element | | An `Icon`, an `Avatar`, an `Image` (with `class="size-full"`) |
| `class` / `style` | `class` / `style` | | | The media's box (the square with `icon` and `image`) |

No events, no controlled values, no ref. Every part is optional; the order is the children's order.

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | The row | `class` / `style` |
| `ItemGroup`, `ItemMedia`, `ItemContent`, `ItemTitle`, `ItemDescription`, `ItemActions`, `ItemHeader`, `ItemFooter` | Components of their own | Their `class` / `style` |

## Variants and sizes

| `Item` `variant` | Look | Classes |
|---|---|---|
| `default` | No edge (a transparent one), no fill | `bg-transparent` |
| `outline` | An edge in `item-outline-border` | `border-border` |
| `muted` | A fill `item-muted` (`muted` at 50%) | `bg-muted/50` |

| `ItemMedia` `variant` | Look | Classes |
|---|---|---|
| `default` | Its content as it is | `bg-transparent` |
| `icon` | A square `item-media-size` (32), a `border-width` edge in `item-media-border`, fill `item-media`, `radius-sm` corners, icons `item-media-icon-size` (16) in `item-media-foreground` | `size-8 border rounded-sm bg-muted [&_svg:not([class*='size-'])]:size-4` |
| `image` | A square `item-media-image-size` (40), `radius-sm` corners, its content clipped | `size-10 rounded-sm overflow-hidden [&_img]:size-full [&_img]:object-cover` |

### Sizes

| `size` | Padding (sides × above and below) | Gap | Text | Icons |
|---|---|---|---|---|
| `xs` | 12 × 8 | 8 | 12 | 12 |
| `sm` | 16 × 12 (shadcn/ui's `sm`: `py-3 px-4 gap-2.5`) | 10 | 14 | 14 |
| `md` | 16 × 16 (shadcn/ui's `default`: `p-4 gap-4`) | 16 | 14 | 16 |
| `lg` | 20 × 20 | 16 | 16 | 16 |

The padding is `item-padding-x-*` and `item-padding-y-*`, the gap `item-gap-*`, the text `text-control-*` on its line
height, the icons `icon-size-*`. The media's squares keep one size across the sizes, as shadcn/ui's; a `ThemeScope`
changes them.

### Look

| Part | Classes | Layout |
|---|---|---|
| `Item` | `group/item flex flex-wrap items-center rounded-md border border-transparent text-sm`, by variant and size | A row that wraps, its parts centered across and `item-gap-*` apart; padding `item-padding-x-*` × `item-padding-y-*`; corners `item-radius`; a `border-width` edge; text `text-control-*` on its line height, `foreground` unless inside a part that colors its text |
| `ItemGroup` | `group/item-group flex flex-col` | A column, no gap: a `Separator` between items, or the app's `class="gap-4"` |
| `ItemMedia` | `flex shrink-0 items-center justify-center gap-2`, by variant; `self-start translate-y-0.5` beside a description | Its content centered, not shrunk, its children 8 apart. Beside a description: at the top, at least as tall as the title's line (16 / 20 / 20 / 24), so content smaller than the line is centered on the title's first line and taller content starts with it |
| `ItemContent` | `flex flex-1 flex-col gap-1` | A column taking the room left (`flex-1 min-w-0`), `item-content-gap` (4) apart |
| `ItemTitle` | `flex w-fit items-center gap-2 text-sm leading-snug font-medium` | A row as wide as its content, `item-title-gap` (8) apart; the item's text size, `font-weight-medium` |
| `ItemDescription` | `line-clamp-2 text-sm leading-normal font-normal text-muted-foreground text-balance` | The item's text size on its line height, `item-description-foreground`, at most two lines |
| `ItemActions` | `flex items-center gap-2` | A row, centered across, `item-actions-gap` (8) apart |
| `ItemHeader` | `flex basis-full items-center justify-between gap-2` | A line of its own; a row, its children spread to its ends, `item-header-gap` (8) apart |
| `ItemFooter` | `flex basis-full items-center justify-between gap-2` | The same, `item-footer-gap` (8) apart |

- The root's padding, corners, edge and fill, the media's side, corners, edge, fill and text color, the title's
  `w-fit`, the description's line clamp and color, and the header's and footer's `basis-full` are generated classes,
  so the app's class goes over them; the rest (layout, gaps, text sizes) is drawn as typed styles.
- shadcn/ui's `leading-snug` title and `leading-normal` description take the foundation's line height for their size
  (14 → 20): components set no line heights of their own (conventions, "Drawing").
- shadcn/ui's `text-balance` is not drawn (NSH has no `text-wrap: balance`), nor its link styles in the description
  (`[&>a]`): NSH has no `a` element and no child selectors.
- shadcn/ui's `[a]:hover:bg-accent/50` and focus ring belong to an item that is a link: not drawn (Decisions 1).

## States

No hover / active / focus / disabled: the item is not interactive. The controls inside have their own states.

## Pointer and touch

Same look: the padding, gaps and text are the same with a pointer and on a touch screen, as they are no target. On
touch screens the `Button`s, `Switch`es and other controls in `ItemActions` grow to `control-height-touch-*` by
themselves (an `sm` button 36), so a row with a control is taller there; the item does nothing extra.

## Accessibility

- Neither the item nor its parts are Tab stops; Tab moves between the controls inside as usual.
- `ItemGroup` has the `list` role, so a screen reader says it is a list and can skip it. NSH has no `listitem` role,
  so an `Item` has none (`none`); its words are read in order: the title, the description, then the controls.
- `ItemTitle` has no role: a list's rows are no headings (a `Card`'s title is). An app that wants its items reached by
  heading gives the title `role="header"`.
- `ItemMedia` is decorative: hidden from screen readers, its content included (an icon, an avatar, a thumbnail). The
  title says what the item is; an image that carries information of its own goes in `ItemContent`, with its
  `accessibilityLabel`.
- A control in `ItemActions` whose content has no words (an icon button, a `Switch`) takes an `accessibilityLabel`
  that says what it acts on ("Notifications"), since the item does not label it.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:item -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `item-outline-border` | color | `border` |  |
| `item-muted` | color | `muted × 50%` |  |
| `item-description-foreground` | color | `muted-foreground` |  |
| `item-media` | color | `muted` |  |
| `item-media-border` | color | `border` |  |
| `item-media-foreground` | color | `foreground` |  |
| `item-radius` | length | `radius-md` | 8 |
| `item-padding-x-xs` | length | `spacing × 3` | 12 |
| `item-padding-x-sm` | length | `spacing × 4` | 16 |
| `item-padding-x-md` | length | `spacing × 4` | 16 |
| `item-padding-x-lg` | length | `spacing × 5` | 20 |
| `item-padding-y-xs` | length | `spacing × 2` | 8 |
| `item-padding-y-sm` | length | `spacing × 3` | 12 |
| `item-padding-y-md` | length | `spacing × 4` | 16 |
| `item-padding-y-lg` | length | `spacing × 5` | 20 |
| `item-gap-xs` | length | `spacing × 2` | 8 |
| `item-gap-sm` | length | `spacing × 2.5` | 10 |
| `item-gap-md` | length | `spacing × 4` | 16 |
| `item-gap-lg` | length | `spacing × 4` | 16 |
| `item-content-gap` | length | `spacing` | 4 |
| `item-title-gap` | length | `spacing × 2` | 8 |
| `item-actions-gap` | length | `spacing × 2` | 8 |
| `item-header-gap` | length | `spacing × 2` | 8 |
| `item-footer-gap` | length | `spacing × 2` | 8 |
| `item-media-size` | length | `spacing × 8` | 32 |
| `item-media-icon-size` | length | `spacing × 4` | 16 |
| `item-media-image-size` | length | `spacing × 10` | 40 |
<!-- /tokens -->

- The root's text is `foreground` (or the color of the part it is in), the title's too: no token of their own, as the
  page's text.
- The media's corners are `radius-sm` (`rounded-sm`), not a token of their own, as `EmptyMedia`'s `radius-lg`.
- The text sizes are the controls' (`text-control-*`), by `size`: no `item-*` text tokens.

## Examples

```tsx
import { signal } from "nsh";
import { Button, Icon, Item, ItemActions, ItemContent, ItemDescription, ItemGroup, ItemMedia, ItemTitle, Separator, Switch } from "nsh-longbridge";

const updates = signal(true);

<Item variant="outline">
  <ItemContent>
    <ItemTitle>Basic item</ItemTitle>
    <ItemDescription>A simple item with a title and a description.</ItemDescription>
  </ItemContent>
  <ItemActions>
    <Button variant="outline" size="sm">Action</Button>
  </ItemActions>
</Item>

// A settings list: an icon, the words, a switch.
<ItemGroup class="rounded-md border">
  <Item size="sm">
    <ItemMedia variant="icon">
      <Icon name="settings" />
    </ItemMedia>
    <ItemContent>
      <ItemTitle>Automatic updates</ItemTitle>
      <ItemDescription>Download and install updates when they are out.</ItemDescription>
    </ItemContent>
    <ItemActions>
      <Switch accessibilityLabel="Automatic updates" checked={updates()} onChange={({ checked }) => updates.set(checked)} />
    </ItemActions>
  </Item>
  <Separator />
  <Item size="sm">
    <ItemMedia variant="icon">
      <Icon name="eye" />
    </ItemMedia>
    <ItemContent>
      <ItemTitle>Show previews</ItemTitle>
    </ItemContent>
    <ItemActions>
      <Button variant="ghost" size="sm" icon="chevron-right" iconOnly accessibilityLabel="Show previews" />
    </ItemActions>
  </Item>
</ItemGroup>
```

```rust
use nsh_longbridge::{
    ButtonVariant, IconName, ItemMediaVariant, ItemVariant, Size, button, icon, item, item_actions, item_content,
    item_description, item_media, item_title,
};

item()
    .variant(ItemVariant::Outline)
    .child(item_media().variant(ItemMediaVariant::Icon).child(icon().name(IconName::User)))
    .child(
        item_content()
            .child(item_title().child("Profile verified"))
            .child(item_description().child("Your profile has been verified.")),
    )
    .child(
        item_actions().child(
            button().variant(ButtonVariant::Outline).size(Size::Sm).child("Review"),
        ),
    )
```

## NSH gaps

1. **No `:has()`** (`group-has-[[data-slot=item-description]]/item:self-start`): the item counts its descriptions
   through context, and the media reads the count ("Implementation").
2. **No child or sibling selectors** (`[&_img]:size-full`, `[&_svg:not([class*='size-'])]:size-4`,
   `[&+[data-slot=item-content]]:flex-none`, `[&>a]`): the icon square sizes its icons through context
   (`provide_icon_side`, as `EmptyMedia`), which an `Icon` with its own `size` ignores; an image in `variant="image"`
   is sized by its own `class="size-full"`; a second `ItemContent` (a value at the end of a row) grows as the first
   does, unless the app gives it `class="flex-none"`.
3. **No `text-wrap: balance`** (`text-balance`): the description wraps greedily. Not worked around.

## Decisions

1. **No pressable or selectable whole item**, as `Card` (decided there in review). shadcn/ui makes a whole item a link
   with `asChild`; NSH has no `asChild`, and a pressable row would need the focus, the press, the hover, focus-ring and
   pressed looks, touch sizes and a role, which are a control's and which no use here asks for yet (a settings row
   acts through the control at its end). What a row opens is a `Button` in `ItemActions` (a ghost chevron, "Open");
   rows the user selects or moves through with the keys are `Tree`'s, `DataTable`'s, `Select`'s or `Command`'s. An
   `onPress` with E4's `PressEvent` could be added later without breaking (V2), with its own states.
2. **`variant` and `size` on `Item`**, shadcn/ui's `variant` names (A3) and the library's `Size` for its `size`
   (conventions, "API"): modes, unions (U1), so a later look is a new value (V2). `md` is shadcn/ui's `default`
   (16 padding, 16 gap), `sm` its `sm` (16 × 12, 10 gap); `xs` and `lg` continue the steps. The size changes the
   padding, the gap, the text (the controls' 12 / 14 / 14 / 16) and the icons together, as a control's does.
3. **`ItemMedia`'s three looks are its `variant`** (`default`, `icon`, `image`), shadcn/ui's names (A3), as
   `EmptyMedia`'s.
4. **No `ItemSeparator`**: shadcn/ui's is `Separator` with `my-0`, and the library's `Separator` has no margin; a part
   that only renames a component is not made (conventions, "Out of scope"). Items are divided with `Separator`.
5. **`ItemMedia` is decorative**, as `EmptyMedia` and `AlertDialogMedia`: the title says what the item is.
6. **`ItemGroup` has the `list` role** and `ItemTitle` none (Accessibility).
7. **The description is cut after two lines** by a class (`line-clamp-2`), not a prop: the app's
   `class="line-clamp-none"` or `line-clamp-3` goes over it.
