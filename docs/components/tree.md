# Tree

Status: implemented (P3). Items that hold items, on the page: a project's files, a settings sidebar, an outline, a
category list. Each folder expands and collapses with a chevron, one item is selected, and indentation guides show the
levels. The rows are drawn by this library (heights from the control-height tokens, the menu family's colors for the
selected row); the items, the keys, typeahead, virtualization and accessibility are `nsh/base`'s `Tree`.

## Usage

- A hierarchy the user browses and picks one item from: files and folders, the sections and pages of a settings
  sidebar or a documentation site, an outline of a document, nested categories, an organization chart as a list.
- Hundreds or thousands of items: only the rows in view are made, and the children of a collapsed folder never are.
- Search terms: tree, tree view, file tree, file explorer, folder tree, outline, nested list, hierarchy, navigator,
  sidebar tree, expandable list, collapsible list, disclosure list.

## When not to use

| Need | Use instead |
|---|---|
| A flat list, or rows with columns (sizes, dates) | [DataTable](data-table.md), [Table](table.md) |
| A few sections of a page that expand and collapse | `nsh/base`'s `Accordion` / `Collapsible` |
| One value of a form from nested options | [Select](select.md) with groups, [Combobox](combobox.md) |
| Commands in submenus | [DropdownMenu](dropdown-menu.md) |
| Where the current page sits | `Breadcrumb` |
| Checking several items, reordering them by dragging | Not yet: checkboxes in rows and drag-to-reorder are out of this component's scope |

## Built on

`nsh/base`'s `Tree` (`crates/nsh-base/src/tree.rs`). It has no look of its own; this library draws each row (its
height, padding, corners, text, chevron, indentation and guides) and its states, and adds `size` and `guides`. All
behavior is `nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Items | `items` as data (`TreeItem`: `id`, `label`, `children`, `expandable`, `disabled`), flattened once per change; an item with children (or `expandable`) is a folder |
| Expanded | `expanded` (controlled) / `defaultExpanded`, `onExpandedChange({ expanded })`, then `onExpand({ id })` / `onCollapse({ id })`; an item shows while every folder above it is expanded |
| Selected | `selected` (controlled, `null` for none) / `defaultSelected`, `onSelectedChange({ selected })` only when it changes |
| Pointer | A press on a row selects it and expands or collapses a folder; a double press acts on the item (`onAction({ id })`: open a file) |
| Keys | The tree is one stop of the keyboard focus. Up / Down move the selection between the rows shown (past disabled items, around the ends); Right expands a folder, then moves to its first enabled child; Left collapses it, then moves to its parent; Home / End go to the first and last row; Return and Space expand or collapse a folder, Return acts on a leaf (`onAction`); letters and digits select by typeahead. Left and Right trade places in a right-to-left layout (WAI-ARIA's tree view) |
| Cursor | The keys act on the selected row; with the selection hidden under a collapsed folder, on that folder's row; with nothing selected, on the first enabled row. That row has the `focus:` state while the tree has the keyboard focus, `focus-visible:` while the focus shows |
| Rows | A virtualized list in a scroll view: the app sizes the tree (`class`: a height, or `flex-1` in a sized parent); rows keep their views while they are selected, expanded or collapsed |
| Reveal | `revealItem(id)` expands the folders above an item (reported) and scrolls its row into view; `focus()` |
| Empty | The `empty` slot while no row shows |
| Accessibility | The root is a `tree` (`disabled`, its `accessibilityLabel`); each row a `treeitem` with its label, level, `expanded` (folders) and `selected`; the screen reader's focus follows the cursor |
| Terminal | Rows of labels indented two Cells a level, after `▸` / `▾`; this library's look does not apply there |

### Why the items are data

`nsh/base`'s `Tree` takes its items as data, as `Select` takes its options: it virtualizes the rows, and runs the keys,
typeahead and the screen reader's levels over the flattened items, which a component cannot read from children. So
`TreeItem` is the item's data (`nsh/base`'s type), not a component, and a row's look is drawn from it, or its content
by `renderItem`.

### Implementation

- **Structure**: a `#[component] fn Tree` whose root is `nsh_base::tree()`. `items`, `expanded`, `defaultExpanded`,
  `selected`, `defaultSelected`, `disabled`, `accessibilityLabel` and `empty` are passed through, the events and the
  ref's methods forwarded as they are.
- **The rows**: each row is `nsh/base`'s view (it carries the `treeitem` role, the press and the states). Its whole
  look is an `itemClass` the library generates in a binding from the resolved tokens, so the app's `itemClass`
  overrides any of it (`docs/conventions.md`, "Drawing"): its geometry and text (`tree-item-height-<size>`,
  `tree-item-padding-x`, `tree-item-radius`, the control's `font-size-<size>` with its line height, one line, the
  arrow cursor), the text in `foreground`, the hover fill on enabled rows (`enabled:hover:` with a pointer;
  `enabled:active:` with a finger), the selected fill and text under `aria-selected:` (which ranks after `hover:`, so a
  selected row under the pointer stays selected), the focus ring inset under `focus-visible:` (with a pointer),
  `opacity-disabled` under `disabled:`, and `group/nlb-tree-item` for the chevron; the app's `itemClass` appended
  last. The app's `itemStyle` is the row's inline style as it is.
- **A row's content** is the library's `renderItem` for `nsh/base`, which holds it in a box of its own: the row is a
  column stretching that box across it, and the content is as tall as the row (at least `tree-item-height-<size>`). It is one lane per level above the item (each
  `icon-size-<size>` + `tree-item-gap` wide, holding the level's guide), then the chevron's box (`icon-size-<size>`
  square; empty on a leaf, so labels line up), then the item's label (one line, an ellipsis) or the app's
  `renderItem`, in a row `tree-item-gap` apart. A child's chevron sits under its parent's label.
- **The chevron** is `chevron-right` (`chevron-left` in a right-to-left layout) in `tree-item-chevron-foreground`, the
  selected text color on the selected row, turned a quarter toward the children while the row is expanded
  (`group-aria-expanded/nlb-tree-item:rotate-90`) over `duration`, at once with reduced motion. It is decorative: the
  row says it is expanded.
- **Guides**: a line `border-width` wide in `tree-guide` down the middle of each level's lane, the whole height of the
  row, so the lines of consecutive rows join into one from a folder to its last shown descendant. Each row draws only
  its own lanes: no row is made for them, and none of the rows out of view.
- **Icons**: an icon in the app's `renderItem` (an `Icon`) takes the row's icon size and its text color, the selected
  text color included (the tree provides both, as a button does).

## API

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `items` | `items` | `TreeItem[]` / `Vec<TreeItem>` | `[]` | The items at the top, each with the items under it: `{ id, label, children?, expandable?, disabled? }` (`nsh/base`'s type). `id` is the app's and unique in the tree |
| `expanded` | `expanded` | `string[] \| null` | Uncontrolled | The `id`s of the expanded items; the app sets them in `onExpandedChange` |
| `defaultExpanded` | `default_expanded` | `string[]` | `[]` | The expanded items at first, while uncontrolled |
| `selected` | `selected` | `string \| null` / `SelectValue` | Uncontrolled | The selected item's `id`, `null` for none; the app sets it in `onSelectedChange` |
| `defaultSelected` | `default_selected` | `string` | — | The selected item at first, while uncontrolled |
| `disabled` | `disabled` | `boolean` | `false` | No item takes presses or keys, the tree is no stop of the keyboard focus, every row is dimmed |
| `size` | `size` | `Size` | `"md"` | The rows' height, text, chevron and icons, and the indentation: see Variants and sizes |
| `guides` | `guides` | `boolean` | `true` | The indentation guides: a line down each level, from a folder to its last shown descendant |
| `renderItem` | `render_item` | `(entry: TreeEntry) => element` / `Renderer<TreeEntry>` | — | A row's content in place of its label (an icon and a label, a badge, a count); the library still draws the row, its indentation, guides and chevron. `entry` is what the item is (`id`, `label`, `depth`, `folder`, `disabled`), never its state. Return one row (`<View class="min-w-0 flex-1 flex-row items-center gap-2">`): it fills the room after the chevron. Give a text that truncates `min-w-0 flex-1` as well (NSH gaps 2). Read as each row's content is made: rows in view keep the content they were made with (NSH gaps 3) |
| `empty` | `empty` | element (slot) | — | What shows instead of the rows while none does (no items, a filter that left none) |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the tree |
| `class` / `style` | `class` / `style` | | | The root: its size (a height, `flex-1`), so its rows scroll and only those in view are made |
| `listClass` / `listStyle` | `list_class` / `list_style` | | | The scroll view of the rows inside the root (`nsh/base`'s): its padding |
| `itemClass` / `itemStyle` | `item_class` / `item_style` | | | Each row: `itemClass` after the library's classes (its height, padding, corners, text and the `hover:`, `aria-selected:`, `focus-visible:`, `disabled:` states), so it overrides any of them; `itemStyle` (text styles too) is the row's inline style and wins over every class |

Not exposed, though `nsh/base` has them: `reveal` (a spring moving the rows after an expanded or collapsed folder;
the library's rows move at once, Decisions 4) and `header` (a slot above the rows, scrolling with them; nothing
here needs it yet, and it can be added without breaking anything).

### Events

| TSX | Rust (`TreeEvent`) | Payload | When |
|---|---|---|---|
| `onExpandedChange` | `ExpandedChange(Vec<SharedString>)` | `{ expanded: string[] }` | The user expanded or collapsed an item (a press, Return or Space, Right or Left, `revealItem`): the expanded ids as they would be |
| `onSelectedChange` | `SelectedChange(SharedString)` | `{ selected: string }` | The user selected another item (a press, the arrows, Home or End, typeahead) |
| `onExpand` / `onCollapse` | `Expand(SharedString)` / `Collapse(SharedString)` | `{ id: string }` | The user expanded / collapsed the item, after `onExpandedChange` |
| `onAction` | `Action(SharedString)` | `{ id: string }` | The user acted on the item: Return on a selected leaf, or a double press on any item. Open a file here, not in `onSelectedChange`, which the arrows report row by row |

`nsh/base`'s events, forwarded with their names and payloads (A1, E6).

### Ref

TSX: `ref={files}` gives a `TreeRef`; Rust: a `ComponentRef<Tree>`, whose `api::<TreeApi>()` has the methods.

| Method | Notes |
|---|---|
| `focus()` | Takes the keyboard focus, as Tab reaching the tree does |
| `revealItem(id)` | Expands the folders above the item (reported by `onExpandedChange` and `onExpand`) and scrolls its row into view; an unknown id does nothing and is logged |

### Types

`TreeItem` and `TreeEntry` are `nsh/base`'s, re-exported (`nsh_longbridge::TreeItem`; in TSX, `import { type TreeItem }
from "nsh-longbridge"`). `TreeItem::new(id, label)` with `.child(..)`, `.children(..)`, `.expandable(..)` and
`.disabled(..)` builds one in Rust.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | `nsh/base`'s root: the `tree`, one stop of the keyboard focus | `class` / `style` |
| list | The scroll view of the rows | `listClass` / `listStyle` |
| item | Each row: its fill, text, corners and focus ring; its content (lanes, chevron, label) | `itemClass` / `itemStyle`, `renderItem` |

The chevron and the guides take no class or style of their own: their colors are tokens (`tree-item-chevron-foreground`,
`tree-guide`, a `ThemeScope` for one tree), and `guides={false}` removes the guides.

## Variants and sizes

No variants. `size` sets the rows:

| Size | Row | Text | Chevron, icons | Level |
|---|---|---|---|---|
| `xs` | `tree-item-height-xs` (24; touch 44) | `text-control-xs` (12) | `icon-size-xs` (12) | 16 |
| `sm` | `tree-item-height-sm` (28; touch 44) | `text-control-sm` (14) | `icon-size-sm` (14) | 18 |
| `md` | `tree-item-height-md` (32; touch 44) | `text-control-md` (14) | `icon-size-md` (16) | 20 |
| `lg` | `tree-item-height-lg` (36; touch 48) | `text-control-lg` (16) | `icon-size-lg` (16) | 20 |

A level is the chevron's width and `tree-item-gap` (4): a child's chevron sits under its parent's label. A file
explorer or a dense sidebar takes `sm` or `xs`.

## States

| State | Look |
|---|---|
| Rest | No fill; text `foreground`; chevron `tree-item-chevron-foreground` |
| Hover (pointer) | `tree-item-hover` fill, text unchanged |
| Pressed (touch) | `tree-item-hover` fill |
| Selected | `tree-item-selected` fill, `tree-item-selected-foreground` text, chevron and icons; also under the pointer |
| Expanded | The chevron turned a quarter (down) |
| Keyboard focus | The keys' row (the selected one) shows a ring of `ring-width` in `tree-item-ring`, inside its edge (the tree scrolls and clips), while the focus shows (the keys moved it, not a press); none on touch screens |
| Disabled item | The row at `opacity-disabled`, no hover or press fill; the keys pass over it, presses do nothing |
| Disabled tree | Every row at `opacity-disabled`; no focus, presses or keys |

## Pointer and touch

- Rows are `tree-item-height-<size>`: the control heights with a pointer; on touch screens `touch-target` (44) at `xs`,
  `sm` and `md`, and `control-height-touch-lg` (48) at `lg`, as the menu family's rows. Rows touch each other, so a
  row smaller than `touch-target` could not get a hit slop as a lone control does: the row itself is the target,
  chevron included.
- A press selects a row and expands or collapses a folder (`nsh/base`); a double press is `onAction`.
- Hover is drawn with a pointer only; a finger's press shows the hover fill while it is down.

## Accessibility

- `nsh/base`'s: a `tree` of `treeitem`s, each with its label (or what `renderItem` shows: give each row's item a
  `label` screen readers can say, which typeahead also matches), its level, `expanded` on folders, `selected`, and
  `disabled`. The screen reader's focus follows the keys' row.
- The chevron and the guides are decorative, hidden from screen readers.
- Name the tree with `accessibilityLabel` ("Files", "Settings").

## Tokens

The tree's own tokens. Generated (`<!-- tokens:tree -->`).

<!-- tokens:tree -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `tree-item-height-xs` | length | `pointer_touch(control-height-xs, touch-target)` | 24 (touch 44) |
| `tree-item-height-sm` | length | `pointer_touch(control-height-sm, touch-target)` | 28 (touch 44) |
| `tree-item-height-md` | length | `pointer_touch(control-height-md, touch-target)` | 32 (touch 44) |
| `tree-item-height-lg` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `tree-item-padding-x` | length | `spacing × 2` | 8 |
| `tree-item-gap` | length | `spacing` | 4 |
| `tree-item-radius` | length | `radius-md` | 8 |
| `tree-item-hover` | color | `tree-item-selected × 50%` |  |
| `tree-item-selected` | color | `menu-item-focus` |  |
| `tree-item-selected-foreground` | color | `menu-item-focus-foreground` |  |
| `tree-item-chevron-foreground` | color | `menu-item-icon-foreground` |  |
| `tree-item-ring` | color | `ring × ring-opacity` |  |
| `tree-guide` | color | `border` |  |
<!-- /tokens -->

- The selected row takes the menu rows' highlight (`menu-item-focus`, `menu-item-focus-foreground`): the row the keys
  are on, as the highlighted row of a menu; the hover fill is half of it, as table rows' (Decisions 2).
- Other tokens it reads: `foreground`, `icon-size-*`, `font-size-*`, `ring-width`, `border-width`, `opacity-disabled`,
  `duration`.

## Examples

```tsx
import { signal, Text, View } from "nsh";
import { Icon, Tree, type TreeItem } from "nsh-longbridge";

const files: TreeItem[] = [
  {
    id: "src",
    label: "src",
    children: [
      { id: "src/main.rs", label: "main.rs" },
      { id: "src/ui", label: "ui", children: [{ id: "src/ui/tree.rs", label: "tree.rs" }] },
    ],
  },
  { id: "README.md", label: "README.md" },
];

const open = signal<string[]>(["src"]);
const file = signal<string | null>("src/main.rs");

<Tree
  class="h-[320px] w-[240px]"
  size="sm"
  items={files}
  expanded={open()}
  onExpandedChange={({ expanded }) => open.set(expanded)}
  selected={file()}
  onSelectedChange={({ selected }) => file.set(selected)}
  onAction={({ id }) => openFile(id)}
  renderItem={(entry) => (
    <View class="min-w-0 flex-1 flex-row items-center gap-2">
      <Icon name={entry.folder ? "folder" : "file"} />
      <Text class="min-w-0 flex-1 truncate">{entry.label}</Text>
    </View>
  )}
  accessibilityLabel="Files"
/>

// Uncontrolled, without guides: a settings sidebar.
<Tree class="w-[220px]" items={sections} defaultExpanded={["account"]} defaultSelected="profile" guides={false} accessibilityLabel="Settings" />
```

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{Size, TreeItem, tree};

let file = signal(Some(SharedString::from("src/main.rs")));

tree()
    .app_class(Some("h-[320px] w-[240px]".into()))
    .size(Size::Sm)
    .items(vec![
        TreeItem::new("src", "src")
            .child(TreeItem::new("src/main.rs", "main.rs"))
            .child(TreeItem::new("src/ui", "ui").child(TreeItem::new("src/ui/tree.rs", "tree.rs"))),
        TreeItem::new("README.md", "README.md"),
    ])
    .default_expanded(vec![SharedString::from("src")])
    .selected(move || file.get())
    .on_selected_change(move |id: &SharedString| file.set(Some(id.clone())))
    .accessibility_label("Files");
```

## NSH gaps

1. **No state in `renderItem`.** `nsh/base` gives a row's renderer what the item is, never whether it is expanded or
   selected, so the rows keep their views as those change. An icon that differs while a folder is open (an open
   folder) cannot be drawn from `entry`; the state is the row's (`group-aria-expanded/nlb-tree-item:` and
   `group-aria-selected/nlb-tree-item:` in an element's `class` inside `renderItem` follow it).
2. **Text measured narrower on the web.** The web build measures a text a little narrower (2 to 3 points) than the
   browser draws it, so a text that truncates in a box only as wide as its measured text loses its last glyph. The
   library's rows stretch `nsh/base`'s box of the content across the row; inside `renderItem`, a truncating text
   needs `min-w-0 flex-1` (or a parent that gives it the room left) rather than its own width.
3. **`renderItem` is read as a row is made.** `nsh/base` keeps a row's view while it stays in view, so a `renderItem`
   the app changes reaches the rows made after the change (scrolled into view, expanded), not those shown. Set it
   once; what changes inside a row (a count, a badge) is the app's state read in the content it returns.

## Decisions

1. **`nsh/base`'s names and types throughout (A1).** `items` of `TreeItem`, `expanded` / `selected` with their
   defaults and `on<Value>Change` events, `onExpand`, `onCollapse`, `onAction`, `revealItem`, `listClass` and
   `itemClass` are `nsh/base`'s, so a tree moves between the two without renaming.
2. **Selected is the menu's highlight; hover is half of it.** The selected row is the row the keys are on, as a menu's
   highlighted row, so it takes `menu-item-focus` / `menu-item-focus-foreground`. Hover means only "the pointer is
   here" (it does not move the selection), so it is lighter: half of the selected fill, as a table row's hover is half
   of its selected fill. A selected row stays selected under the pointer.
3. **Heights from the control heights.** A row is as tall as a control of its `size` (`control-height-<size>`), so a
   tree beside buttons and fields lines up with them; a menu's rows are 4 shorter because they sit inside a padded
   surface. On touch screens a row is at least `touch-target` (44; 48 at `lg`), as a menu's rows, not the control's
   touch height (32 to 40): rows touch each other, so they leave no room for a hit slop.
4. **No `reveal`.** `nsh/base`'s spring moves the rows after a folder that expands or collapses while the rows that
   come show at once; with the library's rows (fills, guides) that reads as a jump, and an expansion that shows at
   once is the desktops' habit. It can be added later as an optional prop.
5. **Guides on by default.** They tell the levels apart in a deep tree at no cost (a line in each row's own lanes);
   `guides={false}` for a shallow one, a sidebar of sections.
6. **`renderItem` is the row's content, not the row**, as `Select`'s: the indentation, guides, chevron and states
   stay the library's, so an app adding an icon does not redraw them.
7. **Icons through `renderItem`.** `TreeItem` is `nsh/base`'s data and has no icon; an icon per item is the app's
   `Icon` (or its own image) in `renderItem`, which takes the row's icon size and color. The library adds the
   `folder` and `file` icons for file trees.
