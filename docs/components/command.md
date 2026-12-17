# Command

Status: implemented (P3).

A command palette: a search field over a list of commands in groups, filtered as the user types, with keyboard
navigation, an empty state and each command's shortcut at its row's end; on the page (`Command`) or in a dialog near
the window's top (`CommandDialog`, a ⌘K palette). The rows are drawn by the **menu look** (the `menu-*` tokens, owned
by [DropdownMenu](dropdown-menu.md)), as [Select](select.md)'s and [Combobox](combobox.md)'s lists; the dialog is
[Dialog](dialog.md)'s.

## Usage

- A palette of an app's commands, opened with ⌘K (Ctrl+K elsewhere) or a "Search…" button: go to a page, run an
  action, switch a theme, with the shortcut each command also has.
- A searchable list of actions inside a page or a panel: a "Go to" panel, a list of recent files, a menu of
  integrations to add.
- Results the app finds itself as the user types (a server's search): `filterable={false}` and `loading`.
- Search terms: command palette, command menu, command bar, quick open, go to anything, spotlight, launcher, ⌘K,
  Ctrl+K, cmdk, searchable menu, action search.

## When not to use

| Need | Use instead |
|---|---|
| A value a form submits, typed to filter (a country, a framework) | [Combobox](combobox.md) |
| A value from a fixed set, shown in a trigger | [Select](select.md) (`searchable` for a long one) |
| A few commands a button opens | [DropdownMenu](dropdown-menu.md) |
| The actions of a row or an area, at the pointer | [ContextMenu](context-menu.md) |
| A search of the app's content shown in a page of results | An [Input](input.md) and the app's own list |

## Built on

`nsh/base`'s `Command` (`crates/nsh-base/src/command.rs`), whose highlight moves and typeahead are `Select`'s
(`listbox.rs`). This library adds the surface, the search bar's look with a magnifier (and a spinner while
`loading`), the rows' look (the menu's), the matched part of each label, the shortcut and the check at a row's end,
the group headings, the separators, the empty state's words, `size`, and `CommandDialog`; all behavior is
`nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Filter | A query keeps the items whose label or one of whose `keywords` holds it, ignoring case and the spaces at its ends, in their order; a query that holds the last one searches only its matches. `filterable={false}` shows every item whatever the query (the app answers it) |
| Sections | Adjacent items with the same `group` show under a heading with its name; a section with no match goes; a separator between two sections shown, never first, last or doubled (`separator`) |
| Highlight | The first enabled item at first and for each new query; new items keep the highlighted one while it shows and is enabled. The pointer highlights the row it moves over (not a row scrolled under a still pointer). Reported as `onHighlightChange({ highlighted })` |
| Keys | While the search field has the focus: Up / Down (past disabled items, around the ends), Page Up / Page Down by the rows in view, Return chooses (`onSelect({ id })`), Escape clears the query and, once it is empty, is `onCancel`. Home and End stay the field's. Without a search field (`searchable={false}`) the command is one stop of Tab: also Home / End, Space chooses, letters and digits highlight by typeahead |
| Pointer | A press chooses an enabled item (on desktops as the button goes down, so the field keeps the focus); a disabled item takes no press |
| Query | `query` (controlled) / `defaultQuery`, `onQueryChange({ query })` as the user types and when Escape clears it |
| Rows | A virtualized list: thousands of items make only the rows in view; the row reached by a key is scrolled into view |
| Slots | `header` above the search bar, `footer` below the rows, `empty` while no item shows and no search is `loading` |
| Ref | `focus()`, `highlight(id)`, `matchedCount()` |
| Accessibility | The search field (its name the placeholder) controls a `listbox` whose rows are `option`s with `disabled` and `checked`, the highlighted one its active descendant (announced where screen readers do not follow it); headings `header`s; separators hidden; the list `busy` while `loading` |
| Terminal | A field with a rule under it and rows of labels; this library's look does not apply there |

### Commands are data

A command menu composed from parts on the web builds its list from them: an input, a list, an empty state, groups
with headings, items with their own `onSelect`, separators and shortcuts. `nsh/base`'s `Command` takes its commands
as **data** (`items`), for the reasons Select gives (its Decisions 1): the list is virtualized, the filter, the
highlight and typeahead run over the labels and keywords, and a component cannot read its children's props. So:

| A composed command menu's | This library |
|---|---|
| `Command` | `Command`: the surface, the search bar and the list |
| `CommandInput` (placeholder) | `Command`'s `placeholder`; its parts `searchBarClass` / `searchBarStyle`, `searchClass` / `searchStyle`, `iconClass` / `iconStyle` |
| `CommandList` | The list part (`listClass` / `listStyle`), at most `command-list-max-height` tall |
| `CommandEmpty` | `empty` (a slot; default: "No items found.") |
| `CommandGroup heading="…"` | The items' `group`: a heading with its name (`labelClass` / `labelStyle`) |
| `CommandItem value keywords disabled onSelect` | An entry of `items`, `CommandItem` (`nsh/base`'s type): `{ id, label, keywords?, group?, shortcut?, disabled?, checked? }`; one `onSelect({ id })` on the `Command` |
| An icon in an item | `renderItem` (the icon and the label); the library still draws the shortcut and the check |
| `CommandSeparator` | `separator` (default `true`): between two groups shown |
| `CommandShortcut` | The item's `shortcut`, a keystroke as `keymap` names it (`"mod+shift+p"`), shown as the platform writes it (`⇧⌘P` on Apple's, `Ctrl+Shift+P` elsewhere) |
| `CommandDialog` | `CommandDialog`, a `Command` its child |
| `shouldFilter={false}` | `filterable={false}` |
| The highlighted item (`value` / `onValueChange`) | `onHighlightChange({ highlighted })`; the ref's `highlight(id)` |

### Implementation

- **Structure**: a `#[component] fn Command` whose root is `nsh_base::command()`, `items`, `searchable`,
  `filterable`, `autoFocus`, `loading`, `separator`, `accessibilityLabel` passed through, the app's `header` and
  `footer` placed in its slots, and its events forwarded. The placeholder (else "Search", `labels`) is also the search field's name
  (`searchAccessibilityLabel`), as Select's (its Decisions 8).
- **The query**: the library holds it (the app's `query` when set, else its own, from `defaultQuery`) and always
  passes it to `nsh/base` controlled, so the rows' emphasis reads the query they are filtered by, as Combobox's:
  trimmed, as `nsh/base` trims it to filter, and none while the field is not shown (`searchable={false}`), whose
  query filters nothing.
- **The surface**: on the page, the popup surface's look (`popover` fill and text, `popover-border` edge,
  `popover-radius` corners) with shadow tier `command-shadow`, without the popup's motion; inside a `CommandDialog`
  or a popup (a `Popover`), none: the panel around it is its surface. Its text styles are reset (Overlays' "Text
  styles"), 14 / 20.
- **The search bar**: `nsh/base`'s `searchBar`, `search`, `searchPrefix` and `searchSuffix` parts. The bar is a row
  `menu-item-height-<size>` + 2 × `command-search-padding-y` tall (36 at `md`; 48 in a `CommandDialog`, with
  `command-dialog-search-padding-y`), its content inset `menu-padding` + `menu-item-padding-x` (12) at both sides, a
  `border-width` line in `menu-separator` under it. The prefix is the `search` icon (`icon-size-<size>`,
  `command-icon-foreground`), 8 from the field; the suffix the library's `Spinner` while `loading`. The field has no
  fill, edge or ring (it is the only place the keys go), text `menu-item-font-size-<size>` in `popover-foreground`,
  placeholder `input-placeholder-foreground`. Each part's look is a style binding on `nsh/base`'s part prop, the
  app's style merged after it.
- **The list**: `nsh/base`'s scroll view of the rows, `menu-padding` around them, at most `command-list-max-height`.
- **The rows**: `nsh/base`'s views (the `option` role, the presses, the `focus:` and `checked:` states), drawn as
  Select's: the menu row of `size` (`foundation::menu`'s list item style, growing with content taller than a line),
  its highlight a class made from `menu-item-focus` / `menu-item-focus-foreground` (`focus:` and `active:`), the
  app's `itemClass` after it. The content is the library's: the label with the part the query matches in
  `menu-item-match-font-weight` (`foundation::menu`'s matched text, Combobox's), or the app's `renderItem`; then the
  shortcut (`nsh/base`'s `shortcutLabel`) with the menu's shortcut look in its end lane; then, on a checked item, the
  `check` icon. A disabled item's content is at `opacity-disabled`.
- **Headings and separators**: `nsh/base`'s, drawn with the menu's label look (a row's height and padding,
  `menu-label-*`) and the menu's separator (`border-width` in `menu-separator` across the list's padding,
  `menu-padding` above and below; none, and no space, while `menu-group-separator-visible` is 0, a host's convention:
  [DropdownMenu](dropdown-menu.md), Decisions 18).
- **Empty**: `nsh/base`'s `empty` slot holding the app's `empty` or "No items found." (`labels`' `no-items`, as
  Select's and Combobox's), centered, `spacing × 6` (24) above and below, 14 in `command-empty-foreground`, which the
  app's `empty` inherits.
- **`CommandDialog`**: a library `Dialog` (`toasts={false}`: its field and results sit where toasts stack, Dialog's
  Decisions 11) with one `DialogContent` (`placement="top"`, no "×", no padding or gap, its content clipped to its
  corners) around its children. It tells the `Command` inside it (a context) that the panel is its surface, that its
  bar is the panel's head, and to close it: its `onCancel` (Escape on an empty query) cancels the dialog as the "×"
  would (`onCancel`, then `onOpenChange({ open: false, reason: "cancel" })`; with `closeOnEscape={false}`, `onCancel`
  alone), and its `onSelect`, with `closeOnSelect`, closes it (`reason: "select"`). Opening it focuses the search field (the panel's first control,
  `Dialog`'s `autoFocus`), on desktops and the web.

## API

### `Command`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `items` | `items` | `CommandItem[]` / `Vec<CommandItem>` | `[]` | The commands, in order: `{ id, label, keywords?, group?, shortcut?, disabled?, checked? }` (`nsh/base`'s type) |
| `query` | `query` | `string \| null` / `Prop<Option<SharedString>>` | Uncontrolled | The query (controlled); the app sets it in `onQueryChange` |
| `defaultQuery` | `default_query` | `string` | — | The query at first while uncontrolled |
| `searchable` | `searchable` | `boolean` | `true` | A search bar above the rows; without it every item shows and the command is one stop of Tab, letters highlighting by typeahead |
| `filterable` | `filterable` | `boolean` | `true` | The query filters the items; `false` for results the app finds itself (`items`, `loading`), told by `onQueryChange` |
| `placeholder` | `placeholder` | `string` | "Search" (`labels`) | What the empty search field shows, and its name for screen readers ("Type a command or search…") |
| `autoFocus` | `auto_focus` | `boolean` | `false` | The search field takes the keyboard focus once shown; a `CommandDialog` focuses it without it |
| `loading` | `loading` | `boolean` | `false` | A search is under way: a spinner at the search bar's end, no empty state, the list busy for screen readers |
| `separator` | `separator` | `boolean` | `true` | A separator between two groups shown |
| `size` | `size` | `Size` | `"md"` | The rows' height, text and icons, and the search bar's: DropdownMenu's sizes |
| `empty` | `empty` | element (slot) | "No items found." (`labels`) | What shows while no item does (not while `loading`) |
| `header` | `header` | element (slot) | — | What shows above the search bar: a title, a breadcrumb |
| `footer` | `footer` | element (slot) | — | What shows below the rows: the keys' hints, a count |
| `renderItem` | `render_item` | `(entry: CommandEntry) => element` / `Renderer<CommandEntry>` | — | A row's content in place of its label (an icon and the label); the library still draws the row, the shortcut and the check. `entry` is what the item is (`id`, `label`, `keywords`, `group`, `shortcut`, `shortcutLabel`, `disabled`, `checked`), never its state |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the list of commands |
| `class` / `style` | `class` / `style` | | | The root: the surface; its width (`w-[450px]`, `max-w-[640px]`) |
| `searchBarClass` / `searchBarStyle` | `search_bar_class` / `search_bar_style` | | | The search bar: the magnifier, the field, the spinner, the line under them |
| `searchClass` / `searchStyle` | `search_class` / `search_style` | | | The search field: `searchStyle` (text styles too: `color`, `fontSize`, `placeholderColor`) is merged after the library's look |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | | | The search bar's magnifier |
| `listClass` / `listStyle` | `list_class` / `list_style` | | | The list, the scroll view of the rows (`maxHeight`) |
| `itemClass` / `itemStyle` | `item_class` / `item_style` | | | Each row: `itemStyle` is merged after the menu row's look and wins; `itemClass` follows the library's highlight classes |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | Each group heading |
| `separatorClass` / `separatorStyle` | `separator_class` / `separator_style` | | | Each separator between groups |
| `shortcutClass` / `shortcutStyle` | `shortcut_class` / `shortcut_style` | | | Each row's shortcut |

Not exposed, though `nsh/base` has them: `searchAccessibilityLabel` (the placeholder names the field, Select's
Decisions 8), `searchPrefix` / `searchSuffix` (the library's magnifier and spinner), `renderGroup` (a heading shows
its group's name), `groupClass` / `groupStyle` (named `labelClass` / `labelStyle`, as Select's and Combobox's group
headings; Decisions 9 on its type).

### `CommandItem` and `CommandEntry`

`nsh/base`'s types, re-exported by this library (as `SelectItem`); the generated TypeScript declarations declare them
too, so a TSX app imports them from `nsh-longbridge`.

| Field | Type | Meaning |
|---|---|---|
| `id` | `string` | What `onSelect` and `onHighlightChange` report: the app's, unique among the items, never its label |
| `label` | `string` | What the row shows, what screen readers say, and what the query and typeahead match |
| `keywords` | `string[]` | More words the query matches (synonyms, an English name for a translated label) |
| `group` | `string` | Its section: adjacent items of one group show under a heading with this name |
| `shortcut` | `string` | The keystroke that runs the same command, as `keymap` names it (`"mod+shift+p"`), for its row to show; the app binds it itself |
| `disabled` | `boolean` | It cannot be chosen: the keys pass over it, a press does nothing, it is dimmed |
| `checked` | `boolean` | It is the one in effect (a theme, a language): a check at its row's end, `checked` for screen readers |

`CommandEntry`, what `renderItem` gets, has the same fields and `shortcutLabel`, the shortcut as the platform writes it.

### `Command` events

| TSX | Rust (`CommandEvent`) | Payload | When |
|---|---|---|---|
| `onSelect` | `Select(SharedString)` | `{ id: string }` | The user chose an item: Return, a press (Space without a search field) |
| `onHighlightChange` | `HighlightChange(Option<SharedString>)` | `{ highlighted: string \| null }` | The highlight moved: the keys, the pointer, a new query or new items, the ref's `highlight` |
| `onQueryChange` | `QueryChange(SharedString)` | `{ query: string }` | The user typed, or Escape cleared the query |
| `onCancel` | `Cancel` | — | Escape with an empty query: close what holds the command (a `CommandDialog` closes itself) |

`nsh/base`'s events, forwarded as they are (E6).

### `Command` ref

TSX: `ref={palette}` gives a `CommandRef`; Rust: a `ComponentRef<Command>`, whose `api::<CommandApi>()` has the
methods, `nsh/base`'s.

| Method | Notes |
|---|---|
| `focus()` | Moves the keyboard focus to the search field (without one, to the command) |
| `highlight(id)` | Highlights the item of `id` and scrolls it into view; an item not shown, a disabled one or an unknown id does nothing and is logged (M3) |
| `matchedCount()` | How many items the query shows, disabled ones included (`0` before the command is made) |

### `CommandDialog`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `open` / `defaultOpen` | `open` / `default_open` | `boolean` | Uncontrolled / `false` | Its open state, as Dialog's; the app opens it from its shortcut or a button |
| `closeOnEscape` | `close_on_escape` | `boolean` | `true` | Escape with an empty query closes it (Escape with a query clears the query first); either way `onCancel` hears it |
| `closeOnBackdropPress` | `close_on_backdrop_press` | `boolean` | `true` | A press on the overlay closes it; either way `onCancel` hears it |
| `closeOnSelect` | `close_on_select` | `boolean` | `true` | Choosing a command closes it: `onOpenChange({ open: false, reason: "select" })` after the command's `onSelect` |
| `accessibilityLabel` | `accessibility_label` | `string` | "Command palette" (`labels`) | Its name for screen readers |
| `class` / `style` | `class` / `style` | | | The panel, after its own look (no padding, no gap, its content clipped: classes, so the app's `class` can pad it): its width (`max-w-[640px]`) |
| children | `children` | elements | — | A `Command`, made on each opening |

Its events are Dialog's (`DialogEvent`): `onOpenChange({ open, reason })`, `onOpen`, `onClose`, `onCancel`, with
`"select"` as a reason when a choice closed it.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The surface (none in a dialog or a popup) | `class` / `style` |
| search bar | The row of the magnifier, the field and the spinner, with its line | `searchBarClass` / `searchBarStyle` |
| search | The text field | `searchClass` / `searchStyle` |
| icon | The magnifier | `iconClass` / `iconStyle` |
| list | The scroll view of the rows | `listClass` / `listStyle` |
| item | Each row | `itemClass` / `itemStyle`, `renderItem` |
| label | Each group heading | `labelClass` / `labelStyle` |
| separator | Each separator between groups | `separatorClass` / `separatorStyle` |
| shortcut | Each row's shortcut | `shortcutClass` / `shortcutStyle` |
| empty | What shows while no item does | `empty` |
| header / footer | Above the search bar / below the rows | `header` / `footer` |
| panel (`CommandDialog`) | The dialog's panel | `CommandDialog`'s `class` / `style` |

## Variants and sizes

No variants. `size` is the rows' (DropdownMenu's sizes) and the search bar's:

| `size` | Row (pointer / touch) | Text (pointer / touch) | Icon | Search bar (pointer; in a `CommandDialog`) |
|---|---|---|---|---|
| `xs` | 20 / 44 | 12 / 14 | 12 | 28; 40 |
| `sm` | 24 / 44 | 14 / 14 | 14 | 32; 44 |
| `md` | 28 / 44 | 14 / 16 | 16 | 36; 48 |
| `lg` | 32 / 48 | 16 / 16 | 16 | 40; 52 |

On a touch screen the search bar is a row's height and 8 (52 at `md`), in a dialog too.

### The look

| Part | Layout | Classes |
|---|---|---|
| Surface (on the page) | `popover` fill, `popover-foreground` text, `border-width` × `popover-border`, `popover-radius` (8), shadow `command-shadow` (3, `md`); as wide as its parent | `flex h-full w-full flex-col overflow-hidden rounded-md bg-popover text-popover-foreground`, the demo's `rounded-lg border shadow-md` |
| Search bar | A row, see the table above; content inset 12 at both sides; the magnifier, 8, the field (`flex: 1`), the spinner; a `menu-separator` line under it | `flex h-9 items-center gap-2 border-b px-3`, `SearchIcon size-4 shrink-0 opacity-50` |
| Search field | No fill, edge or ring; `menu-item-font-size-<size>` in `popover-foreground`, placeholder `input-placeholder-foreground` | `h-10 w-full bg-transparent py-3 text-sm outline-hidden placeholder:text-muted-foreground` |
| List | `menu-padding` (4) around the rows, at most `command-list-max-height` (300), scrolling | `max-h-[300px] scroll-py-1 overflow-y-auto`, groups `p-1` |
| Row | The menu row (DropdownMenu's): `menu-item-height-<size>`, `menu-item-padding-x` (8), `menu-item-radius`, `menu-item-gap` (4) between the label and an app's icon; the label (one line, ellipsis) takes the room left | `relative flex gap-2 rounded-sm px-2 py-1.5 text-sm` |
| Matched part | `menu-item-match-font-weight` (600) | — |
| Shortcut | At the row's end, `menu-item-end-gap` (8) from the label: `menu-shortcut-font-size` (12), letters 0.1 em apart, `menu-shortcut-foreground` | `ml-auto text-xs tracking-widest text-muted-foreground` |
| Check (`checked`) | `check` at `icon-size-<size>`, after the shortcut, `menu-item-end-gap` from what is before it; before the label while `menu-item-check-side` is 1 (dropdown-menu.md Decisions 19) | — |
| Group heading | A row's height, `menu-item-padding-x`, `menu-label-font-size` (12) in `menu-label-foreground` | `px-2 py-1.5 text-xs font-medium text-muted-foreground` |
| Separator | `border-width` in `menu-separator`, across the list's padding, `menu-padding` above and below | `-mx-1 h-px bg-border` |
| Empty | Centered, 24 above and below, 14 in `command-empty-foreground` | `py-6 text-center text-sm` |
| Dialog panel | `Dialog`'s panel at the top (`dialog-top-offset`, 96), `dialog-max-width` (512) wide at most, no padding, gap or "×", its content clipped to its corners | `overflow-hidden p-0` |

## States

| State | Look | Classes |
|---|---|---|
| Row highlighted (`focus:`: the keys or the pointer) | Fill `menu-item-focus`, text `menu-item-focus-foreground` | `data-[selected=true]:bg-accent data-[selected=true]:text-accent-foreground` |
| Row pressed on touch (`active:`) | As highlighted | — |
| Row disabled | Its content at `opacity-disabled`, never highlighted, no press | `data-[disabled=true]:opacity-50 data-[disabled=true]:pointer-events-none` |
| Row checked | The check at its end | — |
| Query typed | The matched part of each label in the match weight; groups with no match gone | — |
| No item shown | The empty words in the list's place | — |
| `loading` | The spinner at the search bar's end, made only while loading (a hidden one would still turn); no empty words | — |

The highlight changes at once (a list swept by the pointer should not trail). The cursor is the arrow on the rows and
the text cursor in the field.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Rows | `menu-item-height-<size>`: 20 / 24 / 28 / 32 | 44 / 44 / 44 / 48 |
| Highlight | The pointer's row and the keys' | `active:` while pressed |
| Choosing | As the button goes down: the field keeps the focus | A tap; the first tap chooses even while the software keyboard is up |
| `CommandDialog` | Opens with the field focused | Opens at the top; the field is focused by a tap (`Dialog`'s `autoFocus` is the desktops' and the web's) |

## Accessibility

`nsh/base`'s (Built on): the search field is named by the placeholder (else "Search") and controls the `listbox`,
named by `accessibilityLabel`; its rows are `option`s with `disabled` and `checked`, the highlighted one its active
descendant, and where a screen reader does not follow active descendants the highlighted label is announced; headings
are `header`s; separators, the magnifier and the check are hidden. The shortcut is part of the row's text. While
`loading` the list is `busy`. A `CommandDialog` is a `dialog` named by `accessibilityLabel` (else "Command palette",
`labels`, translatable), trapping the focus and giving it back when it closes (Dialog's).

## Tokens

The rows, headings and separators read the menu family's tokens ([DropdownMenu](dropdown-menu.md#tokens)), the
surface the popup's (`popover-*`, [Popover](popover.md#tokens)), the field's placeholder
`input-placeholder-foreground`, the dialog its own ([Dialog](dialog.md#tokens)). Its own tokens are what a command
adds. The table is generated (`<!-- tokens:command -->`).

<!-- tokens:command -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `command-icon-foreground` | color | `muted-foreground × 50%` |  |
| `command-empty-foreground` | color | `muted-foreground` |  |
| `command-list-max-height` | length | `spacing × 75` | 300 |
| `command-search-padding-y` | length | `spacing` | 4 |
| `command-dialog-search-padding-y` | length | `pointer_touch(spacing × 2.5, spacing)` | 10 (touch 4) |
| `command-shadow` | number | `3` | 3 |
<!-- /tokens -->

- `command-icon-foreground` is `text-muted-foreground opacity-50` as one color, as `select-icon-foreground`.
- `command-empty-foreground` and `command-list-max-height` stand beside Select's and Combobox's own (a command's list
  is 300 tall, shadcn/ui's `CommandList`; a select's and a combobox's 348).
- `command-shadow` is the surface's on the page; inside a `CommandDialog` or a popup the command has no surface.

## Examples

```tsx
import { keymap, signal } from "nsh";
import { Command, CommandDialog, type CommandItem } from "nsh-longbridge";

const items: CommandItem[] = [
  { id: "calendar", label: "Calendar", group: "Suggestions" },
  { id: "emoji", label: "Search Emoji", group: "Suggestions" },
  { id: "calculator", label: "Calculator", group: "Suggestions", disabled: true },
  { id: "profile", label: "Profile", group: "Settings", keywords: ["account"], shortcut: "mod+p" },
  { id: "billing", label: "Billing", group: "Settings", shortcut: "mod+b" },
  { id: "settings", label: "Settings", group: "Settings", shortcut: "mod+s" },
];

// On the page.
<Command
  class="max-w-[450px]"
  items={items}
  placeholder="Type a command or search…"
  accessibilityLabel="Commands"
  onSelect={({ id }) => run(id)}
/>

// A ⌘K palette: the app opens it from its shortcut and closes it as asked.
const open = signal(false);
keymap.bind("mod+k", () => open.set(true));

<CommandDialog open={open()} onOpenChange={({ open: next }) => open.set(next)}>
  <Command items={items} placeholder="Type a command or search…" onSelect={({ id }) => run(id)} />
</CommandDialog>
```

Rows with an icon, results from a server, a theme that is checked:

```tsx
<Command
  items={items}
  renderItem={(entry) => (
    <View class="flex-row items-center gap-2">
      <Icon name={iconOf(entry.id)} />
      <Text class="truncate">{entry.label}</Text>
    </View>
  )}
/>

<Command
  items={results()}
  filterable={false}
  loading={searching()}
  query={query()}
  onQueryChange={({ query }) => search(query)}
  empty={<Text>No pages match.</Text>}
/>

<Command
  items={themes.map((t) => ({ id: t.id, label: t.name, checked: t.id === theme() }))}
  onSelect={({ id }) => theme.set(id)}
/>
```

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{CommandItem, DialogEvent, command, command_dialog};

let open = signal(false);
let items = vec![
    CommandItem::new("calendar", "Calendar").group("Suggestions"),
    CommandItem::new("profile", "Profile")
        .group("Settings")
        .keywords(["account"])
        .shortcut("mod+p"),
];

command_dialog()
    .open(move || Some(open.get()))
    .on_open_change(move |e: &DialogEvent| {
        if let DialogEvent::OpenChange(next, _) = e {
            open.set(*next);
        }
    })
    .child(
        command()
            .items(items)
            .placeholder("Type a command or search…")
            .on_select(move |id: &SharedString| run(id)),
    )
```

`nsh/base` exports a `Command`, a `CommandItem` and a `CommandEntry` too (the last two the same types); an app using
both components renames one.

## NSH gaps

1. **The search bar, the field, the list, the rows, the headings and the separators are `nsh/base`'s parts**, whose
   Rust setters take styles built once: their look is set as bindings on the part style props, the app's style merged
   after it, and the rows' highlight (a state only `nsh/base` knows) as a class made from the tokens, as Select's
   (its NSH gaps 1).
2. **No test id on the search field**: `nsh/base`'s `Command` takes no `searchTestID` (its `Select` does). A UI test
   finds the field by its name, the placeholder (`label:Search commands`), and the rows by role and label
   (`role:option[Billing]`).
3. **Separators only between groups**: `nsh/base` puts one between two sections shown; a separator inside a group, or
   between two runs of items without a group, is not offered.
4. **A row found by a keyword shows no emphasis**: the library emphasizes the part of the label the query matches;
   `nsh/base` gives no match of a keyword back, and the label holds none.
5. **A `Command` knows only the nearest `CommandDialog` and the nearest dialog**: `CommandDialog` provides a context
   its command reads (to close on a choice, to take the dialog's search bar), and the dialog's own close comes from
   `Dialog`'s context. NSH has no way to end a context at a boundary, so a `Command` inside another `Dialog` or a
   `Popover` that a `CommandDialog`'s content opens reads both: a choice there closes the inner dialog (or, in a
   popover, the `CommandDialog`), and its bar takes the dialog's height. A palette rarely opens another; an app that
   does places a `Command` there with `closeOnSelect` handled itself, or waits for a fix here (comparing the two
   contexts' dialogs).

## Decisions

1. **Commands are data (`items`), not `CommandGroup` / `CommandItem` children**: `nsh/base`'s `Command` takes them so
   (virtualized rows; the filter, highlight and typeahead over the labels and keywords), as Select's options (its
   Decisions 1). `CommandItem` is the data type (`nsh/base`'s), and the parts of a composed command menu map to props
   (Built on). This is closest to `nsh/base` (A1) and keeps one model for every searchable list of this library.
2. **The menu look, shared**: the rows, headings, separators, shortcut and highlight are `foundation::menu`'s, the
   `menu-*` tokens (DropdownMenu's Decisions 5); the matched part is Combobox's (`menu-item-match-font-weight`,
   through the same code). A command adds tokens only for what it alone has.
3. **`CommandDialog` has no `trigger`**: a palette is opened by a shortcut (⌘K) or by a button the app places
   anywhere (a "Search… ⌘K" field-like button in a header), so it is controlled by `open` and `onOpenChange`, as
   shadcn/ui's. A slot is its component's own: a `trigger` would need `CommandDialog` to draw the dialog's root
   itself rather than wrap a `Dialog`. Adding one later is additive.
4. **`CommandDialog` closes on a choice (`closeOnSelect`, default `true`)**, reported as `"select"`, as a menu
   closes: a palette runs one command. `false` keeps it open (a palette that picks several things, a theme preview).
   Escape is the command's: the first clears the query, the next (`onCancel`) closes the dialog, as `nsh/base`
   intends; `closeOnEscape={false}` keeps it open then.
5. **The placeholder names the search field** (Select's Decisions 8), and `accessibilityLabel` the list; no
   `searchAccessibilityLabel`.
6. **Icons by `renderItem`**, not an `icon` field: `CommandItem` is `nsh/base`'s type (it has none), and an app's icon
   set is its own (DropdownMenu's Decisions 8). The library still draws the row, the shortcut and the check around
   the app's content.
7. **The surface on the page, none in a dialog or a popup**: a command on a page is a panel of its own (shadcn/ui's
   examples give it `rounded-lg border shadow-md`); inside a `CommandDialog` or a `Popover` the surface around it is
   its surface, and a second edge would show inside the first.
8. **Rows keep the desktop's density in the dialog too** (28 at `md`), where shadcn/ui makes a dialog's rows `py-3`:
   the rows are DropdownMenu's, and a larger palette is `size="lg"`. Only the search bar grows (48), as the panel's
   head.
9. **`labelStyle` is a `TextPartStyle`** (P4: `nsh/base`'s `groupStyle` takes text styles), where Select's and
   Combobox's `labelStyle` is a `Style`. The look is the same (`foundation::menu`'s heading, one function); the type
   follows what each part takes, as P4 asks, so one part name has two types across the three.
10. **A `Command` in a plain `Dialog` draws its own surface**: only `CommandDialog` and popups remove it (Decisions 7).
    A dialog that holds a command beside other content (a "Move to…" dialog with a title and buttons) shows it as a
    panel inside the dialog, as shadcn/ui's `Command` does there. An app that wants it flat sets `class` (`border-0
    shadow-none bg-transparent`, which win over the surface's look); a prop for it can come if apps ask.

11. **Rows take the list rows' tokens**, as `Select`'s: the check is `foundation::menu::check_icon`
    (`menu-item-check-size-<size>`, `menu-item-check-foreground` and `-focus-foreground`), and while
    `menu-item-separator` shows a line runs under every row but the last item's, from its label's start (past a check
    at the start) to its end, on its bottom edge. The rows' weight and press (`menu-item-font-weight`,
    `menu-item-active-opacity`) come with `foundation::menu`'s row look. Every default keeps the look. No API changes.

## Open questions

1. **Composed parts as well as data**: `CommandGroup`, `CommandItem` with its own `onSelect`, `CommandSeparator`
   anywhere and `CommandShortcut` as children (cmdk's model) would need `nsh/base`'s `Command` to read rows from its
   children (and give up virtualization for them), or the library to keep its own registry of child rows beside
   `nsh/base`'s. Data was chosen (Decisions 1); a composed form could come later if apps need rows of mixed content.
2. **A `trigger` on `CommandDialog`** (Decisions 3), and the room `nsh/base` leaves: `searchPrefix` / `searchSuffix`
   for the app's own (a "Esc" key hint), `renderGroup`, `searchAccessibilityLabel`. Each is additive.
3. **The inline shadow**: `command-shadow` is 3 (`md`, the look of shadcn/ui's examples); a command flat on its page
   (0, an edge alone, as a `Card`'s 1) would be the other reading.
