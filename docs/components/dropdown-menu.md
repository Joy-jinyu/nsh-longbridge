# DropdownMenu

Status: implemented (P2). A menu of commands and settings that a trigger (usually a `Button`) opens: items,
checkbox and radio items, labels, separators, shortcuts, submenus and destructive items.

This spec also owns the **menu look** (`foundation::menu`, the `menu-*` tokens under [Tokens](#tokens)): the popup
list's surface and its rows, which [ContextMenu](context-menu.md), [Select](select.md)'s and Combobox's lists and
[Command](command.md) share, as `foundation::field` is shared by every field. A change to the menu look is made here and
applies to all of them.

## Usage

- The actions of an object behind a "More" (`…`) button, an account menu, a "New" button with kinds to create, view
  options (checkbox items), a sort order (radio items), a short list of commands with their shortcuts.
- Search terms: dropdown menu, menu button, overflow menu, more menu, actions menu, kebab menu, popup menu, pull-down
  menu.

## When not to use

| Need | Use instead |
|---|---|
| Choosing a value a form submits, shown in the trigger | [Select](select.md) (its trigger shows the value; the menu's does not) |
| Searching many commands | [Command](command.md) |
| A menu opened by the secondary button or a held finger | [ContextMenu](context-menu.md), with these items |
| Content that is not a list of commands (a form, a preview) | `Popover` |
| The system's own menu (native look, drawn by the OS) | `nsh/base`'s `MenuButton` (iOS and Android draw the system menu; desktops the platform's context menu) |
| The app's menu bar | `nsh/desktop`'s menus |
| Switching views of one page | [Tabs](tabs.md) |

## Built on

`nsh/base`'s `Menu`, `MenuItem`, `MenuSeparator` and `Submenu` (`crates/nsh-base/src/menu.rs`). This library adds the
look, the item kinds (checkbox, radio, label, shortcut, destructive, inset) and the radio group's value; all behavior
is `nsh/base`'s:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Presentation | Desktops and an iPad in a regular width: a popup at the trigger (`placement`, `align`), on the side where it fits whole, never taller than the room on its side (its items scroll, without a scroll bar). Phones, other tablets, an iPad in a compact width: a sheet at the bottom over a backdrop, below the status bar at most |
| Opening | A press on the trigger opens it with no item focused; Return, Space or Down on the focused trigger opens it on its first enabled item, Up on its last (WAI-ARIA's menu button) |
| Keys | Up / Down (around the ends), Home / End, Page Up / Page Down a view at a time, the item reached scrolled into view; letters and digits by typeahead on the items' text (or `accessibilityLabel`); Return / Space choose; Escape closes; Tab and Shift+Tab close every level (`"focus"`) and, in the same press, move the focus on to the stop after the trigger (before it, on Shift+Tab: Decisions 17) |
| Pointer | Moving over an item gives it the keyboard focus (`focus:` is the highlight), so the keys go on from it |
| Choosing | An item's press reports `onSelect` and closes the menu (`"select"`) unless `closeOnSelect` is false |
| Submenus | Desktop popups cascade beside their trigger item, its first item level with it, on hover (once the pointer rests on the trigger; one heading toward an open submenu keeps it: NSH gaps 14), press, Right / Return / Space; Left or Escape go back with the focus on the trigger. In a sheet a submenu replaces its menu's items, with a back row first; Escape and back go up a level |
| Dismissal | A press outside (desktops: it goes on to what is under the pointer; touch screens: a transparent overlay takes it), Escape, Android's back; the focus goes back to the trigger as it closes (not after a press outside) |
| Control | `open` / `defaultOpen` / `onOpenChange({ open, reason })`, `onOpen`, `onClose` (`popup.rs`'s `OpenState`, shared by every popup) |
| Entrance and exit | The popup's starting and ending looks (`popupStartingClass` / `popupEndingClass`), skipped under reduced motion; the sheet's own motion (`SheetMotion`) |
| Toolbars and menu bars | A trigger in a `Toolbar` is one of its items; the pointer moving to another menu's trigger in the bar moves the open menu there |
| Accessibility | The trigger's `expanded` and `hasPopup`; the popup's `menu` role; items `menuitem`, `menuitemcheckbox`, `menuitemradio` with `checked` |
| Terminal | Rows of text; a checkable item's mark (`✓`, `●`) at the row's end, a submenu's ` ›`, separators as `─`. This library's look does not apply there |

### Why the trigger is a slot

Some libraries spell a menu as parts: `DropdownMenu > DropdownMenuTrigger + DropdownMenuContent > items`. In NSH the
menu's trigger is a **slot of `Menu`** (`trigger`), which the menu binds (its press, keys, `expanded`, the anchor its
popup is placed against), and its children are the items; a component cannot route a child component into its parent's
slot. So:

- No `DropdownMenuTrigger`: the trigger is the `trigger` prop, any element (`trigger={<Button>Open</Button>}`). A
  library `Button` there takes the press itself and opens the menu through the library (NSH gaps 8).
- No `DropdownMenuContent`: its props are `DropdownMenu`'s (`placement`, `align`, `contentClass`, `contentStyle`), and
  `DropdownMenu`'s children are the items.
- No `DropdownMenuPortal`: NSH's overlays are above everything already.
- `DropdownMenuSub`'s trigger is its `trigger` prop as well (`trigger={<DropdownMenuSubTrigger>…}`), and its children
  are its items (no `DropdownMenuSubContent`).

Every other part is a child component in its place: `DropdownMenuItem`, `DropdownMenuCheckboxItem`,
`DropdownMenuRadioGroup`, `DropdownMenuRadioItem`, `DropdownMenuLabel`, `DropdownMenuSeparator`,
`DropdownMenuShortcut`, `DropdownMenuGroup`, `DropdownMenuSub`, `DropdownMenuSubTrigger`.

### Implementation

- **Structure**: `DropdownMenu` is a `#[component]` whose root is `nsh_base::menu()` with `open`, `defaultOpen`,
  `placement`, `align`, `trigger` and the children passed through; `offset` is `popover-offset`, `margin`
  `popover-margin` (4) from the safe area's edges, as Popover's (submenus: [NSH gaps](#nsh-gaps) 9). It provides a `MenuLook` context (the `size`, the presentation) that every part reads (a `DropdownMenuSubTrigger` a Rust app makes: from the nsh release after 0.7.2, [NSH gaps](#nsh-gaps) 12). Each item kind is
  a component whose root is `nsh_base::menu_item()` (`menu_separator()`, `submenu()`), styled on its root element with
  bindings, the app's `class` / `style` merged last (as Checkbox's root).
- **The popup surface** is `foundation::popup::surface(t)`, the one every popup shares (fill, edge, corners, shadow
  and the text-style reset, on the `popover-*` tokens; defined in [Popover](popover.md), "The popup surface"). The
  menu adds its padding (`menu-padding`) and minimum width (`menu-min-width`). Both go on `nsh/base`'s `popupClass` /
  `popupStyle`, because the items' scroll view is inside the popup and the surface must stay put around it (a view of
  this library's inside would scroll with the items and clip the shadow). The library sets `popupStyle` as a bound
  prop (see [NSH gaps](#nsh-gaps) 1), so the surface follows the tokens while the menu is open and the app's
  `contentStyle` is merged after it.
- **Popup or sheet**: `nsh/base` takes one `popupClass` / `popupStyle` for both. The library builds them for the
  presentation, computed as `menu.rs`'s private `as_sheet()` (`!is_desktop()`, except an iPad, not Catalyst, whose
  `horizontal_size_class()` is regular), from public functions (NSH gaps 2).
- **Text styles**: the popup is placed among the menu's own children, so it inherits the text styles around the
  `DropdownMenu` (as Tooltip's gap 7). The surface resets them: regular weight, normal wrapping, no underline, no case
  change, no letter spacing; its text color is `popover-foreground` and its size the items'.
- **Scope**: the popup and the items are made under the `DropdownMenu`, so they read the `ThemeScope` around it: a
  menu whose trigger is in a dark scope is dark. Guarded by a headless test, as Tooltip's.
- **The focus as it closes**: the items sit in a plain view of the library's inside the scroll view, whose focus
  (`ElementRef::on_focus_in` / `on_focus_out`) tells whether the keyboard focus is in the menu as it closes
  (`foundation::popup::CloseFocus`, shared with `ContextMenu` and `Popover`, whose panel is that view); with the close
  request's reason, it decides `onCloseAutoFocus` (NSH gaps 17).
- **Terminal**: in a terminal (`nsh_base::terminal::is_terminal()`) the library passes no indicators, draws no look
  and sets no popup classes: `nsh/base`'s terminal rows apply.

## API

Coming from a part-based API: `<DropdownMenuTrigger asChild>{x}</DropdownMenuTrigger>` is `trigger={x}`;
`<DropdownMenuContent side align className>` is `DropdownMenu`'s `placement`, `align` and `contentClass`, its children
`DropdownMenu`'s; `<DropdownMenuSubTrigger>` goes in `DropdownMenuSub`'s `trigger`, and `<DropdownMenuSubContent>`'s
children are `DropdownMenuSub`'s; `onCheckedChange` / `onValueChange` are `onChange`. Every other part is written as a
child.

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `DropdownMenu` | `<DropdownMenu>` | `dropdown_menu()` | The menu: its trigger, its popup, its items |
| `DropdownMenuItem` | `<DropdownMenuItem>` | `dropdown_menu_item()` | A command |
| `DropdownMenuCheckboxItem` | `<DropdownMenuCheckboxItem>` | `dropdown_menu_checkbox_item()` | A setting on or off, with a check |
| `DropdownMenuRadioGroup` | `<DropdownMenuRadioGroup>` | `dropdown_menu_radio_group()` | Holds the value of the radio items inside it |
| `DropdownMenuRadioItem` | `<DropdownMenuRadioItem>` | `dropdown_menu_radio_item()` | One choice of its group, with a check |
| `DropdownMenuLabel` | `<DropdownMenuLabel>` | `dropdown_menu_label()` | A heading over a group of items; not an item |
| `DropdownMenuSeparator` | `<DropdownMenuSeparator>` | `dropdown_menu_separator()` | A line between groups |
| `DropdownMenuShortcut` | `<DropdownMenuShortcut>` | `dropdown_menu_shortcut()` | The shortcut at the end of an item: text or `Kbd`s |
| `DropdownMenuGroup` | `<DropdownMenuGroup>` | `dropdown_menu_group()` | A plain view around items, for structure |
| `DropdownMenuSub` | `<DropdownMenuSub>` | `dropdown_menu_sub()` | A submenu: its trigger and its items |
| `DropdownMenuSubTrigger` | `<DropdownMenuSubTrigger>` | `dropdown_menu_sub_trigger()` | The item that opens a submenu, with a chevron |

Every component takes `class` and `style` on its root, merged last.

### `DropdownMenu`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `trigger` | `trigger` | element (slot) | — | What opens it: usually a `Button`. The menu sets its `expanded` / `hasPopup` states, its press and keys, and places the popup against it |
| `children` | `.child(..)` | items | — | The items (any of the parts above, and the app's own views); made on each opening |
| `open` | `open` | `boolean` / `Prop<Option<bool>>` | Uncontrolled | Controlled: the app owns it and changes it in `onOpenChange` |
| `defaultOpen` | `default_open` | `boolean` | `false` | Open at first while uncontrolled |
| `placement` | `placement` | `"top"` \| `"bottom"` \| `"left"` \| `"right"` (`Placement`) | `"bottom"` | The side of the trigger; the other side when only that one has room |
| `align` | `align` | `"start"` \| `"center"` \| `"end"` (`Align`) | `"start"` | Alignment along that side (`nsh/base`'s default; the desktops' pull-down menus start at the trigger's edge) |
| `size` | `size` | `Size` | `"md"` | The items' height, type, icon and padding; see [Variants and sizes](#variants-and-sizes) |
| `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The popup (or sheet) surface. `contentStyle` is merged after the library's look and wins (a width, `{ width: 224 }`); `contentClass` is applied before the library's inline look, so it can add (`w-56`) but not override what the look sets (fill, edge, corners, padding, shadow): change those with tokens or `contentStyle` (NSH gaps 1) |
| `class` / `style` | `class` / `style` | | | The root (`nsh/base`'s wrapper around the trigger): layout only |

The distance to the trigger is the `popover-offset` token, not a prop, as Tooltip's.

### `DropdownMenu` events

| TSX | Rust (`DropdownMenuEvent`) | Payload | When |
|---|---|---|---|
| `onOpenChange` | `OpenChange(open, reason)` | `{ open, reason }` (`nsh/base`'s `OpenChangeReason`: `"triggerPress"`, `"pressOutside"`, `"backdropPress"`, `"cancel"`, `"select"`, `"hover"`) | The user asks to open or close it: once per request, before the state changes |
| `onOpen` | `Open` | — | It is shown (a sheet once it came in) |
| `onClose` | `Close` | — | It is gone (after its exit), whoever closed it |
| `onCloseAutoFocus` | `CloseAutoFocus` | — | The keyboard focus in it goes back as it closes (Escape or back, an item chosen, the app closing it; not a press outside): to the trigger, unless a ref's `focus()` here moves it elsewhere (see [Where the focus goes as it closes](#where-the-focus-goes-as-it-closes)) |

Passed through from `nsh/base`'s `Menu`, except `onCloseAutoFocus`, the library's (Radix's name, api-design.md A3;
Decisions 16). `onCancel` and `onPosition` are not exposed in P2 (no need yet); they are added under these names when
a need comes.

### `DropdownMenuItem`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `children` | `.child(..)` | text, elements | — | Its content, in order (see [A row's content](#a-rows-content)): an element before the label (an icon, a logo) at the row's start, the label (a string, in a `label` part), then what sits at its end (a `DropdownMenuShortcut`, a `Badge`) |
| `variant` | `variant` | `"default"` \| `"destructive"` (`MenuItemVariant`) | `"default"` | `destructive`: red text and highlight, for deleting or leaving |
| `icon` | `icon` | `IconName` | — | An icon before the label, in `menu-item-icon-foreground` (`destructive` in the destructive variant); after the label and its shortcut while `menu-item-icon-side` is 1 (Decisions 19); not drawn while `menu-item-icon-visible` is 0 (Decisions 18) |
| `inset` | `inset` | `boolean` | `false` | The label starts where an icon's label would, lining up with the rows that have an icon (checkable ones too), or with a check at the start (`menu-item-check-side` 1); at the row's start where neither leads the rows (`menu-item-icon-visible` 0, or the icons at the end with the checks there too) |
| `description` | `description` | `string` / `Prop<Option<SharedString>>` | — | A line under the label that says more about it (what a choice does): muted, smaller, one line cut with an ellipsis. The row grows to its two lines; screen readers read it with the label |
| `disabled` | `disabled` | `boolean` | `false` | Not chosen, skipped by the keys, dimmed |
| `closeOnSelect` | `close_on_select` | `boolean` | `true` | Choosing it closes the menu; `false` keeps it open |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers say and typeahead matches, when the text is not enough |
| `accessibilityDescription` | `accessibility_description` | `string` | — | Read after the name |
| `role` | `role` | `AccessibilityRole` | `"menuitem"` | What it is for screen readers when not a menu item (`nsh/base`'s): `"link"` for one that opens a page |
| `labelClass` / `labelStyle`, `iconClass` / `iconStyle`, `descriptionClass` / `descriptionStyle` | `label_class` …, `icon_class` …, `description_class` … | | | The `label`, `icon` and `description` parts |

Event: `onSelect` (`DropdownMenuItemEvent::Select`, `.on_select(..)`), `nsh/base`'s, when it is chosen (a press,
Return or Space).

#### A row's content

An item's children are its content, placed in their order as Radix places an item's (`<Icon /> Label
<DropdownMenuShortcut />`); every item kind and `DropdownMenuSubTrigger` takes them so:

| Child | Where it goes |
|---|---|
| The label: the first string (or `Text`) child | The `label` part: it takes the room left, one line cut with an ellipsis; the `description`, if any, goes under it, in one column. Without a string child, the first child takes the room left |
| An element before the label | The row's leading part: as large as it is, `menu-item-gap` (4) from the label, centered on the row. It sits in the leading icon's color (`menu-item-icon-foreground`, lit with the row; `destructive` in the destructive variant), which an `Icon` and an app's icon drawn in `currentColor` take, as the `icon` prop's: an icon of the app's own set (`nsh-icon`), a brand or model logo, an `Avatar` |
| What comes after the label | At the row's end, `menu-item-end-gap` (8) from it, in the row's text color: a `DropdownMenuShortcut`, a `Badge`, a `Kbd`, an `Icon`. A later string child sits there too |

An element is placed as it is, in a view of its own (its lane), never in a text, whose line would be the element's
line. `icon` stays the short way to the library's own icons; an icon the library does not draw goes in as a child.

### `DropdownMenuCheckboxItem`

As `DropdownMenuItem` without `variant` and `inset`, plus:

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `checked` | `checked` | `boolean` | `false` | Controlled: the check shows the app's value |
| `description` | `description` | `string` | — | A line under the label, as an item's |
| `icon` | `icon` | `IconName` | — | An icon before the label, after a check at the start; after the label while `menu-item-icon-side` is 1 (as an item's) |
| `indicatorClass` / `indicatorStyle` | `indicator_class` / `indicator_style` | | | The box at the row's end that holds the check (at its start while `menu-item-check-side` is 1, Decisions 19) |

Event: `onChange({ checked })` (`DropdownMenuCheckboxItemEvent::Change(bool)`, `#[args(checked)]`), the value it asks
for (the opposite of `checked`), as the library's `Checkbox`. `nsh/base` reports `onSelect`; the library turns it into
the requested value. Choosing it closes the menu unless `closeOnSelect={false}`.

### `DropdownMenuRadioGroup` and `DropdownMenuRadioItem`

| Component | TSX | Rust | Type | Description |
|---|---|---|---|---|
| Group | `value` | `value` | `string` | The value of the checked item (controlled) |
| Group | `children` | `.child(..)` | radio items, labels, separators | |
| Item | `value` | `value` | `string` | What choosing it sets the group's value to |
| Item | `disabled`, `closeOnSelect`, `accessibilityLabel`, `icon`, `iconClass` / `iconStyle`, `indicatorClass` / `indicatorStyle` | | | As the checkbox item's |
| Item | `description`, `descriptionClass` / `descriptionStyle` | `description` … | `string` | A line under the label, as an item's: what the choice does (a mode, a model, a plan) |

Event: the group's `onChange({ value })` (`DropdownMenuRadioGroupEvent::Change(SharedString)`), each time an item is
chosen, the checked one too (as Radix's `onValueChange`: choosing the current value again is an answer the app may act
on, a sort applied again). The group provides its value and change through context; each item is `nsh/base`'s
`MenuItem` with `role="menuitemradio"` and `checked = value == group.value`. A radio item outside a group is drawn
unchecked and logs a warning in development builds.

### `DropdownMenuLabel`, `DropdownMenuSeparator`, `DropdownMenuShortcut`, `DropdownMenuGroup`

| Component | Props | Description |
|---|---|---|
| `DropdownMenuLabel` | `children`, `inset` | A heading (`header` for screen readers, named by its text), not an item: not focusable, passed over by the keys and typeahead |
| `DropdownMenuSeparator` | — | `nsh/base`'s `MenuSeparator`, styled: shown with its level's items; not laid out while `menu-group-separator-visible` is 0 (Decisions 18) |
| `DropdownMenuShortcut` | `children` | A text at the end of its item; its children may be `Kbd`s instead (see Examples). Not laid out while `menu-shortcut-visible` is 0, the label then reaching the row's end (Decisions 18) |
| `DropdownMenuGroup` | `children` | A view in a column, no look, no role |

### `DropdownMenuSub` and `DropdownMenuSubTrigger`

| Component | TSX | Rust | Type | Default | Description |
|---|---|---|---|---|---|
| Sub | `trigger` | `trigger` | element (slot) | — | A `DropdownMenuSubTrigger`. It follows the app while the menu is open: a TSX trigger that changes shows the new one, and one given or taken away makes the submenu again, in its place among the rows |
| Sub | `children` | `.child(..)` | items | — | Its items, made as it opens |
| Sub | `open` | `open` | `boolean` | Uncontrolled | Controlled, as `nsh/base`'s `Submenu` |
| Sub | `disabled` | `disabled` | `boolean` | `false` | It does not open; its trigger is dimmed |
| Sub | `backLabel` | `back_label` | `string` | "Back" (`labels`) | In a sheet: the text of the row that goes back up |
| Sub | `contentClass` / `contentStyle` | `content_class` / `content_style` | | | The box around its items inside its popup: a width of its own (`w-56`, `{ width: 224 }`), which the popup takes. The surface's look stays the menu's (NSH gaps 3). Not used in a sheet |
| SubTrigger | `children`, `icon`, `inset`, `description`, `descriptionClass` / `descriptionStyle` | | | | As an item's; a `chevron-right` is drawn at its end. A row with the item look, not an item of its own: `DropdownMenuSub` puts it in `nsh/base`'s `trigger` slot as it is, and `nsh/base` makes it the submenu's item (its role, the focus, Right / Return / Space opening the submenu on its first item). A ref the app holds on it focuses it, as an item's ref does |

Event: the sub's `onOpenChange({ open, reason })` (`DropdownMenuSubEvent::OpenChange`), `nsh/base`'s.

In a sheet the library fills `nsh/base`'s `back` slot with a row of the item look: `chevron-left` and `backLabel`.
"Back" is a new word in `labels` (`Label::Back`, key `"back"`), translated as "Loading" is.

### Parts

| Part | On | Customize with |
|---|---|---|
| content | The popup or sheet (`nsh/base`'s popup part) | `contentClass` / `contentStyle` on `DropdownMenu` |
| sub content | The column of a submenu's items inside its popup | `contentClass` / `contentStyle` on `DropdownMenuSub` |
| item root | Each item kind, the label, the separator | `class` / `style` |
| `label` | The text wrapping each string child of an item | `labelClass` / `labelStyle` |
| `description` | The line under an item's label | `descriptionClass` / `descriptionStyle` |
| `icon` | An item's or a sub trigger's icon, before the label (after it while `menu-item-icon-side` is 1) | `iconClass` / `iconStyle` |
| `indicator` | The check box of a checkbox or radio item, at the row's end (at its start while `menu-item-check-side` is 1) | `indicatorClass` / `indicatorStyle` |

The indicator is a view of this library's, the row's last child (its first while `menu-item-check-side` is 1), not `nsh/base`'s indicator view (whose Rust style setter takes a fixed style; Checkbox's
gap 3) nor the content of its `indicator` slot (whose place in the row is `nsh/base`'s: NSH gaps 13).

## Variants and sizes

### The menu look

In classes:

- Content: `min-w-[8rem] overflow-y-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md`, 4
  from the trigger. Sub content: the same.
- Item: `flex items-center gap-2 rounded-sm px-2 py-1 text-sm focus:bg-accent focus:text-accent-foreground
  data-[disabled]:opacity-50 data-[inset]:pl-8`, icons `size-4 text-muted-foreground`; destructive
  `text-destructive focus:bg-destructive/10 dark:focus:bg-destructive/20`, its icons `text-destructive`.
- Checkbox and radio items: `pr-8 pl-2`, `data-inset:pl-8`, the indicator `absolute right-2 flex items-center
  justify-center`, a `CheckIcon` (`size-4`) for both (the current styles; the earlier `new-york-v4` put it at the
  start, `pl-8` with the indicator `absolute left-2`, and drew a radio item's `CircleIcon size-2 fill-current`).
- An item's own content is its children (`[&_svg:not([class*='text-'])]:text-muted-foreground` colors their icons);
  a two-line item is the app's markup there (`<div class="flex flex-col"><span /><span class="text-xs
  text-muted-foreground" /></div>`).
- Label: `px-2 py-1 text-sm font-medium`, `pl-8` inset. Separator: `-mx-1 my-1 h-px bg-border`. Shortcut: `ml-auto
  text-xs tracking-widest text-muted-foreground`. Sub trigger: an item, `data-[state=open]:bg-accent`, a
  `ChevronRightIcon ml-auto size-4`.

| Part | This library |
|---|---|
| Surface | `foundation::popup::surface(t)`: fill `popover`, text `popover-foreground`, edge `border-width` × `popover-border`, corners `popover-radius` (8), shadow tier `popover-shadow` (3, `md`; submenus too, NSH gaps 3); plus padding `menu-padding` (4), at least `menu-min-width` (128) wide, as wide as its widest item |
| Item | A row, items centered: the icon `menu-item-gap` (4) from the label, parts of one control (the Design Guides' menu icon / label); what sits at the end (a shortcut, a submenu's chevron, a checkable item's check) `menu-item-end-gap` (8) from it, another lane; at least `menu-item-height-<size>` high, with (`menu-item-height-<size>` − the label's line) / 2 above and below its content (4 at `md`), so content taller than a line (an avatar, a block) makes it taller, its content centered; padding `menu-item-padding-x` (8) at the sides; corners `menu-item-radius` (3); text `menu-item-font-size-<size>` in `menu-item-font-weight` (400), one line (`truncate`); full width of the surface's inner box; while pressed (`active:`), the highlight at `menu-item-active-opacity` (1) |
| Icon | `icon-size-<size>` (16 at `md`), `menu-item-icon-foreground`; none while `menu-item-icon-visible` is 0 |
| Indicator column | At the row's end: checkbox and radio items end their label (and what sits at its end, a shortcut) at `menu-item-padding-x` + `icon-size-<size>` + `menu-item-end-gap` from the row's end (32 at `md`, shadcn/ui's `pr-8`); the indicator is a box `icon-size-<size>` square, `menu-item-padding-x` from the row's end, kept while unchecked so the rows line up, centered on the row; the check `icon-size-<size>` (radio items too: Decisions 11), in the item's text color. Their start is a plain row's: the icon or leading element, else the label at `menu-item-padding-x` |
| Inset | `inset` rows (items, sub triggers, labels) start their label at `menu-item-padding-x` + `icon-size-<size>` + `menu-item-gap` (28 at `md`), where a row with an icon does, checkable ones too: a blank the icon's size leads them. With the icons at the end (`menu-item-icon-side` 1) the blank stays only while the checks are at the start. While `menu-item-icon-visible` is 0 no row has an icon, so there is no blank and their label starts at `menu-item-padding-x`, as every row's, unless the checks are at the start (Decisions 19) |
| Label | As an item's geometry, `font-weight-medium`, `popover-foreground`; not highlighted |
| Separator | `border-width` high, `menu-separator`, across the surface's padding (`-mx` `menu-padding`), `menu-padding` above and below; while `menu-group-separator-visible` is 0, not laid out: no line and no space, the groups running on as one list |
| Shortcut | At the row's end (the label takes the room left), `menu-shortcut-font-size` (12), letter spacing 0.1 em (`tracking-widest`), `menu-shortcut-foreground`; none while `menu-shortcut-visible` is 0, its lane taking no room |
| Description | Under the label, its start lined up with it: `menu-item-description-font-size` (12, 14 on touch screens) with its line height, `menu-item-description-foreground`, one line cut with an ellipsis; lit with the row as its leading icon is (`menu-item-description-focus-foreground` while it is highlighted, a submenu's trigger while it is lit). The row is as tall as its two lines with a one-line row's space above and below (`(menu-item-height-<size>` − the label's line`) / 2` each: 4 + 20 + 16 + 4 = 44 at `md`), at least `menu-item-height-<size>`; its leading part and its end stay centered on it |
| Leading element | An element child before the label: its own size, `menu-item-gap` from the label, in `menu-item-icon-foreground` (lit with the row) as the `icon` part; not laid out while `menu-item-icon-visible` is 0 |
| Sub trigger | An item, with `chevron-right` at its end (`icon-size-<size>`, `menu-item-icon-foreground`) |

Decisions on the look:

- **Item heights follow `size`** (as Button's): `md` is 28 (`py-1` around a 20 line), the desktop's medium density;
  gpui-kit's menu rows are 26, its Design Guides' "compact list and menu rows: 4 px vertical, 8–12 px horizontal".
  For 32 use `size="lg"`.
- **Concentric item corners**: `menu-item-radius` is `popover-radius − menu-padding − border-width` (3), not a fixed
  `rounded-sm` (6): the highlight sits inside the surface's edge and padding, 5 from its outer silhouette, and follows
  its corner (conventions, gpui-kit's concentric radii: inner = outer − gap). Leaving out the edge (4) drew the
  highlight's corner a point rounder than the surface's.
- **Indicator in the row, not absolutely placed**: shadcn/ui's `right-2` box over a `pr-8` row is, here, the row's last
  child in its end lane; the label ends at the same 32 at `md` and lines up with other sizes too (the column grows
  with `icon-size-<size>`), and what sits at the label's end (a shortcut) comes before the check, as in shadcn/ui's
  padded row.
- **The trigger shows that its menu is open**: see [States](#states) (Decisions 3).

### Sizes

| `size` | Item height (pointer / touch) | Text (pointer / touch) | Icon | Label start (inset, icon rows); label end (checkbox, radio), from the row's end |
|---|---|---|---|---|
| `xs` | 20 / 44 | 12 / 14 | 12 | 8 + 12 + 4 = 24; 8 + 12 + 8 = 28 |
| `sm` | 24 / 44 | 14 / 14 | 14 | 26; 30 |
| `md` | 28 / 44 | 14 / 16 | 16 | 28; 32 |
| `lg` | 32 / 48 | 16 / 16 | 16 | 28; 32 |

Pointer heights are `control-height-<size> − 4`; touch heights are `touch-target` (44), `lg` `control-height-touch-lg`
(48): rows of a sheet touch each other, so a hit slop cannot make them reachable, the rows themselves are. Touch text
is 16 at `md` / `lg` (iOS's and Android's menus use 16–17), 14 at `xs` / `sm`.

### Variants

`DropdownMenuItem`'s `variant`: `default` and `destructive`. The other kinds have none.

### Motion

| | |
|---|---|
| Entrance | Popover's: from opacity 0, scale 0.95 and 8 toward the trigger to its look over `duration` (150 ms), the scale origin on its edge facing the trigger where it lines up with the trigger (`align`: the start corner by default, as Radix's `--radix-dropdown-menu-content-transform-origin`; [Popover](popover.md)'s Decisions 7), through `nsh/base`'s `popupStartingClass` / `Style`; submenus the same (they take the menu's looks) |
| Exit | To opacity 0 and scale 0.95 (no slide) through `popupEndingClass` / `Style`, then unmounted |
| Side | The side `onPosition` reports, the requested `placement` until the first report. If that report comes after the first frame (★ NSH gaps 4), the slide is dropped and only fade and zoom stay |
| Reduced motion | No transition (`nsh/base` skips the state looks) |
| Sheet | `nsh/base`'s sheet motion alone (a slide; the backdrop fades with it): the sheet's look has no transition, which would drag it behind that motion |
| Switch | `popover-animate` 0: no state looks, shown and gone in one frame (every popup at once) |

The motion is [Popover](popover.md)'s, shared by every popup; the menu defines none of its own.

## States

| State | Look | Classes |
|---|---|---|
| Item highlighted (`focus:`: the keys or the pointer are on it) | Fill `menu-item-focus` (`accent`), text and icon `menu-item-focus-foreground` | `focus:bg-accent focus:text-accent-foreground` |
| Item pressed on touch (`active:`) | As highlighted: touch moves no focus | — |
| Destructive item | Text and icon `menu-item-destructive-foreground`; highlighted fill `menu-item-destructive-focus`, text unchanged | `text-destructive focus:bg-destructive/10 dark:…/20` |
| Disabled item | `opacity-disabled`, no highlight; cursor stays the arrow | `data-[disabled]:opacity-50` |
| Checked (checkbox, radio) | The check shown in the box at the row's end; the row as at rest | — |
| Sub trigger, disabled | `opacity-disabled`, never highlighted, the arrow cursor; it keeps the pointer as a disabled item does, so its `tooltip` (why it is off) shows under it, while `nsh/base`'s disabled submenu neither opens nor takes the focus for it. The pointer over it leaves a submenu of another row open (NSH gaps 16) | `data-[disabled]:opacity-50` |
| Sub trigger, focused or submenu open | As highlighted, while the focus is on it or in its submenu and while the submenu is open: the row is the item, so its own `focus:` and `expanded:` match; `DropdownMenuSub` also tracks them (its focus-within and open state) and tells the row, which shows itself hovered while lit, so its icons light with it on the row's `group-hover` (NSH gaps 11) | `data-[state=open]:bg-accent` |
| Trigger, menu open (`expanded:`) | The library's `Button` keeps its hover fill while its popup is open ([Button](button.md)'s States; Decisions 3) | none |

A row's `tooltip` (TSX's host prop, on any component) shows under the pointer while the menu is open, as a
tooltip inside any of the library's popups does; the trigger's own stays hidden over its menu (Tooltip's NSH
gaps 4).

No focus ring on items: the highlight is the focus (`outline-hidden`). The cursor is the arrow everywhere
(`cursor-default`). The highlight changes at once (no transition: a menu swept by the pointer should not trail).

## Pointer and touch

| | Desktops and desktop browsers (an iPad in a regular width too) | Phones, other tablets, an iPad in a compact width |
|---|---|---|
| Form | The popup at the trigger: the surface above | A sheet at the bottom, full width: fill `popover`, top corners `menu-sheet-radius` (10), a top edge in `popover-border`, padding `menu-sheet-padding` (8) and the bottom safe area, no shadow; the backdrop `overlay` (a drawer's look: `rounded-t-lg border-t bg-background`, `bg-black/50`) |
| Item height | `control-height-<size> − 4` (20 / 24 / 28 / 32) | 44 / 44 / 44 / 48, full width; an iPad's popup uses these too |
| Highlight | `focus:` from the pointer and the keys | `active:` while pressed |
| Submenus | Cascade beside their item | Replace the items, a back row first (`chevron-left` and `backLabel`) |
| Shortcuts | Shown | Shown if the app gives them; a host whose menus show none (a phone app) sets `menu-shortcut-visible` to 0 |

macOS draws the same popup as the web (the library's look, not `NSMenu`'s), so an app looks the same on every desktop.
An app that wants the system's menu uses `MenuButton`.

## Accessibility

All of it is `nsh/base`'s:

- The trigger is `expanded` while open and `hasPopup`; the popup is a `menu`; items are `menuitem`, checkbox items
  `menuitemcheckbox` and radio items `menuitemradio` with `checked`; disabled items are dimmed and skipped.
- A disabled submenu does not open and its trigger is skipped (`nsh/base`'s); the library dims the trigger
  (`opacity-disabled`) and makes it `disabled` for screen readers, which `nsh/base` does not.
- The keys and focus return are under [Built on](#built-on); where the app sends the focus instead, under [Where the
  focus goes as it closes](#where-the-focus-goes-as-it-closes). Typeahead matches each item's `accessibilityLabel`, else
  its text.
- The shortcut and the description are part of the item's text for screen readers: they read the label, the
  description, then the shortcut. An app that wants the description apart gives the item its `accessibilityLabel`
  and `accessibilityDescription`. Icons and indicators are hidden from them; an app's element before the label is
  read as it is (a logo with its own label).
- The library makes a label a `header` named by its text, so screen readers move from group to group by it, as by
  `Select`'s group headers. Radix's `DropdownMenu.Label` has no role (a plain element the arrow keys skip): the label
  is kept out of the keys' way as Radix's is, and the role only lets a reader find the groups. A separator is not
  focusable.

### Where the focus goes as it closes

`nsh/base` gives the keyboard focus back to the trigger when the focus is in the menu as it closes. `onCloseAutoFocus`
is that moment, the library's: a ref's `focus()` in its listener puts the focus there instead (`nsh/base`'s return
yields to a focus moved out of the menu as it closes), as Radix's `onCloseAutoFocus` does with `preventDefault()`
(React Aria's `FocusScope restoreFocus` and MUI's `disableRestoreFocus` turn the same return off). For a trigger that
takes no focus (a row of a list that is one Tab stop with a cursor of its own) or one the choice disabled. With no
listener, or one that moves nothing, the focus goes to the trigger as before.

- **Escape (or back), an item chosen, a press on the trigger, the app closing it** (`open` set false): heard, when
  the focus is in the menu.
- **Tab or Shift+Tab**: heard; with no listener, or one that moves nothing, the focus goes on to the stop after the
  trigger (before it, on Shift+Tab) rather than to the trigger (Decisions 17).
- **A press outside**: not heard; the focus stays where the press put it. A controlled menu that refuses it (stays
  open) forgets it: the app's own close later is heard.
- **A sheet** (wherever the menu shows as one: phones, other tablets, an iPad in a compact width): not heard;
  `nsh/base` gives no focus back from a sheet.
- **The target is gone**: a ref no rendered element carries, or a view that takes no focus, stays unfocused; the
  focus goes nowhere.
- **The choice removes the menu** (the trigger's row deleted): the menu's events stop with it, so nothing is heard.
  The item gives the focus in its own `onSelect`; a focus moved out of the menu there outranks the trigger's too.
- **An item that opens a dialog**: the dialog takes the focus as it opens. Leave it there in the listener, and move
  it from the dialog's `onClose`: once the dialog closes, the menu has nothing more to give back (NSH gaps 17).

## Tokens

The menu look's tokens are declared once, in `foundation::menu` (`tokens!`), and read by DropdownMenu, ContextMenu, Select and
Combobox and Command; a theme that changes `menu-item-focus` changes them all. The surface's tokens are
Popover's (`popover-border`, `popover-radius`, `popover-shadow`, `popover-offset`, `popover-animate`), read directly: a
theme that changes `popover-radius` changes popovers, menus and Select's list together. Values are those of
`nsh/base`'s default theme. Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`);
a test keeps it current.

<!-- tokens:menu -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `menu-padding` | length | `spacing` | 4 |
| `menu-min-width` | length | `128` | 128 |
| `menu-sub-offset` | length | `−(menu-padding + border-width)` | -5 |
| `menu-item-height-xs` | length | `pointer_touch(control-height-xs − 4, touch-target)` | 20 (touch 44) |
| `menu-item-height-sm` | length | `pointer_touch(control-height-sm − 4, touch-target)` | 24 (touch 44) |
| `menu-item-height-md` | length | `pointer_touch(control-height-md − 4, touch-target)` | 28 (touch 44) |
| `menu-item-height-lg` | length | `pointer_touch(control-height-lg − 4, control-height-touch-lg)` | 32 (touch 48) |
| `menu-item-font-size-xs` | length | `pointer_touch(text-control-xs, 14)` | 12 (touch 14) |
| `menu-item-font-size-sm` | length | `pointer_touch(text-control-sm, 14)` | 14 |
| `menu-item-font-size-md` | length | `pointer_touch(text-control-md, 16)` | 14 (touch 16) |
| `menu-item-font-size-lg` | length | `pointer_touch(text-control-lg, 16)` | 16 |
| `menu-item-padding-x` | length | `spacing × 2` | 8 |
| `menu-item-gap` | length | `spacing` | 4 |
| `menu-item-end-gap` | length | `spacing × 2` | 8 |
| `menu-item-radius` | length | `popover-radius − menu-padding − border-width` | 3 |
| `menu-item-focus` | color | `accent` |  |
| `menu-item-focus-foreground` | color | `accent-foreground` |  |
| `menu-item-icon-foreground` | color | `muted-foreground` |  |
| `menu-item-destructive-foreground` | color | `destructive` |  |
| `menu-item-destructive-focus` | color | `light_dark(destructive × 10%, destructive × 20%)` |  |
| `menu-item-description-foreground` | color | `muted-foreground` |  |
| `menu-item-description-focus-foreground` | color | `menu-item-focus-foreground` |  |
| `menu-item-description-font-size` | length | `pointer_touch(12, 14)` | 12 (touch 14) |
| `menu-separator` | color | `border` |  |
| `menu-shortcut-foreground` | color | `muted-foreground` |  |
| `menu-shortcut-font-size` | length | `12` | 12 |
| `menu-sheet-radius` | length | `radius-lg` | 10 |
| `menu-sheet-padding` | length | `spacing × 2` | 8 |
| `menu-label-foreground` | color | `muted-foreground` |  |
| `menu-label-font-size` | length | `12` | 12 |
| `menu-item-match-font-weight` | number | `font-weight-semibold` | 600 |
| `menu-item-icon-visible` | number | `1` | 1 |
| `menu-group-separator-visible` | number | `1` | 1 |
| `menu-shortcut-visible` | number | `1` | 1 |
| `menu-item-icon-side` | number | `0` | 0 |
| `menu-item-check-side` | number | `0` | 0 |
| `menu-presentation` | number | `0` | 0 |
| `menu-list-presentation` | number | `0` | 0 |
| `menu-item-font-weight` | number | `400` | 400 |
| `menu-item-check-foreground` | color | `popover-foreground` |  |
| `menu-item-check-focus-foreground` | color | `menu-item-focus-foreground` |  |
| `menu-item-check-size-xs` | length | `icon-size-xs` | 12 |
| `menu-item-check-size-sm` | length | `icon-size-sm` | 14 |
| `menu-item-check-size-md` | length | `icon-size-md` | 16 |
| `menu-item-check-size-lg` | length | `icon-size-lg` | 16 |
| `menu-item-separator` | color | `transparent` |  |
| `menu-item-active-opacity` | number | `1` | 1 |
<!-- /tokens -->

- The fill and text are the semantic `popover` / `popover-foreground`, which the menu uses directly and declares no
  token for (as Card's `card`).
- `menu-item-radius` is drawn between 0 and half the item's height, so `radius: 0` gives square highlights rather than
  a negative radius.
- `menu-shortcut-font-size` is Tailwind's fixed 12, as `tooltip-font-size`: explanatory text, not a control.
- `menu-item-description-font-size` is that 12 too (`text-xs`, under a `text-sm` label); 14 on touch screens, whose
  labels are 16 there. `menu-item-description-foreground` is `muted-foreground`, as the shortcut's. While the row is
  highlighted it takes `menu-item-description-focus-foreground`, the highlight's text color by default: small muted text
  on the highlight's fill falls short of 4.5 : 1 (`muted-foreground` on `accent` is about 4.4 : 1 in the default light
  theme), and a description says what a choice does, so it has to read where the choice is about to be made.
- `menu-sub-offset` is negative because a submenu should sit against its trigger item, which sits inside the
  surface's padding and edge, while `nsh/base` measures the gap from the menu's edge.
- An app that changes a touch value alone writes `<name>-touch` (tokens.md).
- `menu-label-foreground` and `menu-label-font-size` are the group headings of a list of values (`Select`'s,
  `Combobox`'s, drawn by `foundation::menu`'s list look): muted 12-point text. `DropdownMenuLabel` keeps its own look
  (medium weight, `popover-foreground`).
- `menu-item-match-font-weight` is the weight of the part of a list row's title a query matches (`Combobox`'s rows,
  drawn by the list look): semibold over the rows' regular weight, the row's color kept. 400 draws no emphasis.
- `menu-item-icon-visible`, `menu-group-separator-visible` and `menu-shortcut-visible` are switches, 1 or 0, for a host's conventions (Decisions 18;
  [tokens.md](../tokens.md), "Host conventions"). `menu-item-icon-visible` 0 leaves out what leads a row's label (the `icon`
  of every item kind, an element child before the label, the blank of an `inset` item, sub trigger or label); what
  sits at the end (a shortcut, a `Badge`, a check, a submenu's chevron) stays, and a sheet's back row keeps its
  chevron. `menu-group-separator-visible` 0 lays out no `DropdownMenuSeparator` (and no separator of `Command`), its space
  included. `menu-shortcut-visible` 0 lays out no `DropdownMenuShortcut` (and no command's shortcut); its lane takes no room,
  so the label reaches the row's end. All three are read in bindings: a theme or scope that changes them changes an
  open menu.
- `menu-list-presentation` is a host's convention (`ListPresentation` in Rust) for the lists of values (`Select`'s,
  `Combobox`'s, `DatePicker`'s), with `menu-presentation`'s numbers: 0 as the device has it (the default: a sheet on
  every touch screen, a popup on a desktop), 1 always a popup, 2 always a sheet. `foundation::menu::list_presentation`
  gives it as the `MenuPresentation` `nsh/base`'s lists take, so the list they show and the look drawn on it agree.
- `menu-item-font-weight` is the rows' weight, 400 by default (regular, as before); a `DropdownMenuLabel` keeps its
  `font-weight-medium`. A phone app's rows take 500. The lists' widths are measured at it.
- `menu-item-check-foreground` is the check of a list's chosen row at rest (`popover-foreground`, the row's text, as
  before) and `menu-item-check-focus-foreground` while its row is highlighted (`menu-item-focus-foreground`, as
  before); `menu-item-check-size-<size>` is its side (`icon-size-<size>`, as before), which the check's room and the
  list's width follow. A phone app's check is `primary` at 20 in both states.
- `menu-item-separator` is a line between a list's rows: `border-width` high, from the start of the row's title (past
  a check at the start) to the row's end, on its bottom edge, under every row but the last (the last of the items,
  not of the rows a search leaves). By default it is transparent and is not laid out, as before; a
  phone app sets it to `border`.
- `menu-item-active-opacity` is a pressed row's opacity: 1 by default, the highlight alone showing the press; a phone
  app's 0.7 dims the row under the finger.

Other tokens it reads: `popover`, `popover-foreground`, `popover-border`, `popover-radius`, `popover-shadow`,
`popover-offset`, `popover-animate`, `overlay`, `icon-size-*`, `font-weight-medium`, `font-weight-semibold`,
`border-width`, `opacity-disabled`, `touch-target`, `shadow`, `duration`.

## Examples

```tsx
import { keymap, signal } from "nsh";
import {
  Badge, Button, DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, DropdownMenuItem, DropdownMenuLabel,
  DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSeparator, DropdownMenuShortcut, DropdownMenuSub,
  DropdownMenuSubTrigger, Kbd,
} from "nsh-longbridge";

const showStatusBar = signal(true);
const position = signal("bottom");

<DropdownMenu
  trigger={<Button variant="outline">Open</Button>}
  contentClass="w-56"
>
  <DropdownMenuLabel>My Account</DropdownMenuLabel>
  <DropdownMenuGroup>
    <DropdownMenuItem onSelect={openProfile}>
      Profile
      <DropdownMenuShortcut>{keymap.label("shift+mod+p")}</DropdownMenuShortcut>
    </DropdownMenuItem>
    <DropdownMenuItem icon="settings" onSelect={openSettings}>
      Settings
      <DropdownMenuShortcut><Kbd>{keymap.label("mod+,")}</Kbd></DropdownMenuShortcut>
    </DropdownMenuItem>
  </DropdownMenuGroup>
  <DropdownMenuSeparator />
  <DropdownMenuSub trigger={<DropdownMenuSubTrigger>Invite users</DropdownMenuSubTrigger>}>
    <DropdownMenuItem onSelect={inviteByEmail}>Email</DropdownMenuItem>
    <DropdownMenuItem onSelect={inviteByMessage}>Message</DropdownMenuItem>
  </DropdownMenuSub>
  <DropdownMenuSeparator />
  <DropdownMenuCheckboxItem checked={showStatusBar()} onChange={({ checked }) => showStatusBar.set(checked)}>
    Status Bar
  </DropdownMenuCheckboxItem>
  <DropdownMenuSeparator />
  <DropdownMenuLabel>Panel Position</DropdownMenuLabel>
  <DropdownMenuRadioGroup value={position()} onChange={({ value }) => position.set(value)}>
    <DropdownMenuRadioItem value="top">Top</DropdownMenuRadioItem>
    <DropdownMenuRadioItem value="bottom">Bottom</DropdownMenuRadioItem>
  </DropdownMenuRadioGroup>
  <DropdownMenuSeparator />
  <DropdownMenuItem variant="destructive" icon="log-out" onSelect={logOut}>Log out</DropdownMenuItem>
</DropdownMenu>

// An icon button's overflow menu, aligned to its end, kept open on a toggle.
<DropdownMenu
  align="end"
  trigger={<Button variant="ghost" iconOnly icon="ellipsis" accessibilityLabel="More actions" />}
>
  <DropdownMenuItem onSelect={rename}>Rename</DropdownMenuItem>
  <DropdownMenuCheckboxItem closeOnSelect={false} checked={pinned()} onChange={({ checked }) => pinned.set(checked)}>
    Pinned
  </DropdownMenuCheckboxItem>
  <DropdownMenuItem variant="destructive" disabled={!canDelete()} onSelect={remove}>Delete</DropdownMenuItem>
</DropdownMenu>

// Free content in a row: an icon of the app's own set or a logo before the label, a badge at the end, a
// description under the label.
import { Icon as AppIcon } from "nsh-icon";
import { Pencil, Pin } from "nsh-icon-lucide";

<DropdownMenu trigger={<Button variant="outline">Actions</Button>}>
  <DropdownMenuItem onSelect={rename}>
    <AppIcon icon={Pencil} size={16} />
    Rename
    <DropdownMenuShortcut>{keymap.label("f2")}</DropdownMenuShortcut>
  </DropdownMenuItem>
  <DropdownMenuItem onSelect={pin}>
    <AppIcon icon={Pin} size={16} />
    Pin
    <Badge variant="secondary">New</Badge>
  </DropdownMenuItem>
  <DropdownMenuSeparator />
  <DropdownMenuRadioGroup value={mode()} onChange={({ value }) => mode.set(value)}>
    <DropdownMenuRadioItem value="fast" description="Answers right away">Fast</DropdownMenuRadioItem>
    <DropdownMenuRadioItem value="thorough" description="Takes longer, checks more">Thorough</DropdownMenuRadioItem>
  </DropdownMenuRadioGroup>
</DropdownMenu>

// Icons at the rows' start, the checks at their end; a wider submenu.
<DropdownMenu trigger={<Button variant="outline">Speed</Button>}>
  <DropdownMenuRadioGroup value={speed()} onChange={({ value }) => speed.set(value)}>
    <DropdownMenuRadioItem icon="activity" value="fast">Fast</DropdownMenuRadioItem>
    <DropdownMenuRadioItem icon="search" value="thorough">Thorough</DropdownMenuRadioItem>
  </DropdownMenuRadioGroup>
  <DropdownMenuSeparator />
  <DropdownMenuSub contentClass="w-64" trigger={<DropdownMenuSubTrigger>More options</DropdownMenuSubTrigger>}>
    <DropdownMenuItem onSelect={openSettings}>Settings</DropdownMenuItem>
  </DropdownMenuSub>
</DropdownMenu>
```

The icons named here (`settings`, `log-out`, `ellipsis`) are lucide names the library adds to `IconName` with this component.

```rust
use nsh_core::{element::key_label, prelude::*};
use nsh_longbridge::{
    button, dropdown_menu, dropdown_menu_checkbox_item, dropdown_menu_item, dropdown_menu_separator,
    dropdown_menu_shortcut, dropdown_menu_sub, dropdown_menu_sub_trigger, ButtonVariant, MenuItemVariant,
};

let status_bar = signal(true);

dropdown_menu()
    .trigger(button().variant(ButtonVariant::Outline).child("Open"))
    .content_class("w-56")
    .child(
        dropdown_menu_item()
            .on_select(move || open_profile())
            .child("Profile")
            .child(dropdown_menu_shortcut().child(key_label("shift+mod+p"))),
    )
    .child(dropdown_menu_separator())
    .child(
        dropdown_menu_sub()
            .trigger(dropdown_menu_sub_trigger().child("Invite users"))
            .child(dropdown_menu_item().child("Email"))
            .child(dropdown_menu_item().child("Message")),
    )
    .child(
        dropdown_menu_checkbox_item()
            .checked(move || status_bar.get())
            .on_change(move |checked: &bool| status_bar.set(*checked))
            .child("Status Bar"),
    )
    .child(dropdown_menu_item().variant(MenuItemVariant::Destructive).child("Log out"))

// Free content: an app's element before the label, a description under it.
dropdown_menu()
    .trigger(button().child("Mode"))
    .child(
        dropdown_menu_item()
            .child(logo()) // the app's element: an image, its own icon
            .child("Large")
            .description("The most capable"),
    )
```

## NSH gaps

1. **The popup surface is `nsh/base`'s part, styled through `popupClass` / `popupStyle`** (accepted limits, shared with
   Popover). The items' scroll view is inside the popup, so the surface cannot be a view of this library's
   (conventions' rule for parts the app restyles). `popupStyle`'s Rust setter takes only a style built once, which
   could neither follow the tokens nor merge the app's `contentStyle`, a prop. Workaround: the library writes the
   `popupStyle` prop itself, bound, through the component element's props (what the generated setter writes, a
   hidden but public part of `nsh-core`'s builder API). The library's look is an inline style, which wins over the
   app's `contentClass`: an app changes the surface with tokens or `contentStyle` (merged after the look). ★ Checked:
   the shadow (two layers of tier 3) reaches the popup and nothing around it clips it. A public setter for a bound
   `Style` prop, or a surface slot around the scroll view, would remove the workaround.
2. **Whether a menu is a sheet is private** (`menu.rs`'s `as_sheet()`), and `popupClass` serves both forms.
   Workaround: the library computes the same condition from public functions (`is_desktop`, `os`, `idiom`,
   `is_catalyst`, `horizontal_size_class`) in the bound popup style, so it follows an iPad window resized across its
   size class. `nsh/base` exporting it, or taking separate `sheetClass` / `sheetStyle`, would remove the copy (asked of
   NSH).
3. **Submenus take their menu's popup class and style**, so a submenu cannot have a `shadow-lg` while the menu
   has `shadow-md`: both use `popover-shadow` (3). A per-level popup look in `nsh/base` would allow the `lg` tier.
   What a submenu most often needs of its own, its width, goes on a column the library puts around its items
   (`DropdownMenuSub`'s `contentClass` / `contentStyle`): the popup is as wide as its content. The surface (fill,
   edge, corners, shadow, padding) and the motion stay the menu's.
4. ★ **The slide follows the side only if `onPosition` comes before the first frame.** `Menu` reports its placement,
   but the starting look is applied as the popup is made. Checked with Popover's headless test: it comes before the
   first frame, so the slide is kept. Submenus take the menu's starting look, so they slide from the menu's side,
   not from their own (NSH gaps 3).
5. ★ **The popup reads the `ThemeScope` around the `DropdownMenu`**: it is made under the menu, so the context reaches
   it. Checked by a headless test: a menu in a dark scope that changes `menu-item-focus` has a dark popup and the
   scope's highlight.
6. **No descendant selectors** (CSS's `[&_svg]:size-4 text-muted-foreground`): an `Icon` child gets its size from the
   item's context (`provide_icon_size`), and its color from the lane the row puts it in: an element before the label
   sits in a view in `menu-item-icon-foreground` (lit on the row's group), whose color an `Icon` and an svg in
   `currentColor` take; one after the label, in the row's text color. An icon after the label is not muted, as a
   `[&_svg]` rule would make it: it reads as part of the end (a badge's, a mark's) more often than as decoration.
7. **String children** (Button's G0, fixed in NSH 0.7.2).
8. **A pressable in the trigger slot takes the press** (Popover's NSH gap 7): the library keeps the open state
   (`nsh/base`'s menu is controlled) and a library `Button` as the trigger opens it through `foundation::trigger`;
   the items are drawn under a component of their own that ends the context. A TSX test guards it.
9. **A submenu keeps no margin from the window's edges**: `nsh/base`'s `Submenu` takes no `margin` (its popup is placed
   beside its row with `offset` only), so a submenu flipped or shifted at an edge can touch it, where the menu keeps
   `popover-margin`. A `margin` on `Submenu` (or the menu's passed down) would close it.
10. **A menu outlives its trigger scrolling away** (Popover's NSH gap 8): an open menu whose trigger scrolls out of
    the window stays clamped at the window's edge; only submenus are hidden.
11. **A submenu's trigger row cannot style its icons by its `expanded` state.** `DropdownMenuSub` puts the app's
    `DropdownMenuSubTrigger` in `nsh/base`'s `trigger` slot as it is, so `nsh/base` makes the row itself the item
    (the slot's look and listeners go to the app's element when the slot holds it alone; a box of the library's
    around it would be the item instead, and a ref the app holds on the row would not reach the focus). The row's own
    `focus:` and `expanded:` light it, but the typed styles have no `group-aria-expanded` for its icons. Workaround:
    `DropdownMenuSub` provides its trigger a context (whether it is disabled, whether it is lit: the focus on it or in
    the submenu, or the submenu open); the row shows itself hovered while lit (a projected state) and its icons
    light on the row's `group-hover`. Disabled, the row is dimmed and takes no pointer, and its icons never light
    (over a part of it the pointer still hovers the row's group). A Rust app's row reads that context with the nsh
    release after 0.7.2 (12); before it, the row is the item and lights while focused or open, but a disabled
    submenu's row is not dimmed. Headless tests guard it from Rust and from TSX. A typed `group_expanded` would
    remove the projected hover.
12. **A `DropdownMenuSubTrigger` a Rust app makes takes `md` sizes, with nsh 0.7.2 and earlier.** Slot content a
    Rust app passed was made under the app's component, so the menu's `MenuLook` (its `size`) never reached it, while
    the items (children) and a TSX app's trigger got it: in a `sm` menu its row, text, icon and chevron stayed `md`.
    nsh now makes Rust slot content read the context where the component places it, as children and TSX slot
    content do; an app gets that with the release after 0.7.2. This repository's tests run against that nsh already
    (`[patch.crates-io]` in `Cargo.toml`) and check the trigger's size from Rust. Once the release is out, the
    minimum moves to it, and gap 11's note on the earlier releases can go.

13. **The `indicator` slot's place in the row is `nsh/base`'s.** `MenuItem` lays its `indicator` slot's content out
    in a view of its own beside the children; with the nsh this repository tests against that view came after the
    children, but where it goes, and what spacing it has, is `nsh/base`'s to change. The library places the indicator
    box itself, as the row's last child in its end lane, after a shortcut; headless tests check that it ends the row
    and that the label starts as a plain row's.
14. **A submenu waits for the pointer (resolved by NSH).** Since longbridge/nsh#4008 (nsh after 0.8.0) `nsh/base`'s
    `Submenu` opens once the pointer rests on its trigger (120 ms; leaving the trigger sooner opens nothing, so a
    pointer running down a column of submenu triggers opens none of them), and a `MenuItem` the pointer enters closes
    the open submenu of its level only after a short delay (300 ms), dropped if the pointer reaches the submenu or
    comes back to its trigger: a pointer moving diagonally from the trigger toward the submenu, across the item below,
    keeps it open. The keys and presses still open and close at once. The library adds nothing: the hover is
    `nsh/base`'s.
15. **No press-and-release choosing** (`nsh/base`'s decision). The trigger opens the menu on a press, which completes
    as the button comes up (`nsh/base`'s trigger listens to the press), and an item chooses on its own press, which
    has to start on it. So holding the button down on the trigger, moving onto an item and letting go chooses nothing,
    where a desktop's native menus choose that item; and the menu appears only as the button comes up. nsh keeps it
    so: a press, a move and a release followed across the trigger and the items, with exceptions per platform (a
    Windows context menu opens as the button comes up), cost more than the gesture gives.
16. **The pointer over a disabled submenu's trigger leaves another row's submenu open.** A `MenuItem` the pointer
    enters closes the open submenu of its level (after the grace of 14), a disabled one too, but a `Submenu`'s trigger
    does so only while it is enabled (its hover asks to open it, and a disabled one asks nothing): so a pointer moving
    from an open submenu's trigger onto a disabled submenu's trigger keeps the first submenu open, where it moving
    onto a disabled item closes it. The trigger row keeps the pointer (its tooltip shows, "States"); `nsh/base`'s
    disabled `Submenu` closing the other submenus of its level on hover, as a disabled `MenuItem` does, would close
    this.
17. **Where the focus goes as it closes is `nsh/base`'s, privately.** `PopupPresence::focus_back_on_close` and the
    trigger it gives the focus to are in `nsh-base`'s private `popup` module, and NSH's events cannot be cancelled.
    The library follows the focus in its own view around the items and the close requests' reasons, and emits
    `onCloseAutoFocus` as the menu closes with the focus in it, not after a press outside; the app's `focus()` there
    outranks the trigger's in the core. Not covered: a menu removed by its own choice (its events stop with it), and
    the focus after a dialog an item opened (the dialog's own). A target for the return in `nsh/base`'s popups (a
    `ViewRef` the core can focus from Rust) would remove the copy.

## Decisions

1. **`trigger` is a prop and `DropdownMenu` takes the content's props**, not `DropdownMenuTrigger` /
   `DropdownMenuContent` children: NSH's `Menu` binds its trigger as a slot (see "Why the trigger is a slot").
   The same for every overlay of the library (Dialog, Popover).
2. **Item heights follow the control density** (28 at `md`, 32 at `lg`), as every control here. Item
   corners concentric (4).
3. **A trigger stays visibly open**: gpui-kit's Design Guides ask that "a Button that owns a dropdown remain visibly
   pressed or open until the popup closes". `Menu` sets
 the trigger's `expanded` state,
   so the library's `Button` draws its hover fill under `expanded:`, a public change to Button's look recorded in
   [Button](button.md)'s States and made with Popover's implementation; Select's trigger keeps its focus edge while
   open.
4. **Checkable items report `onChange({ checked })`**, as the library's `Checkbox`, rather than `nsh/base`'s bare
   `onSelect`; radio groups report `onChange({ value })`.
5. **The menu look is shared** (`foundation::menu`, `menu-*`: the rows, separators, shortcuts, the sheet), owned by
   this spec: ContextMenu, Select's and Combobox's lists and Command use it. The surface is Popover's
   (`foundation::popup::surface`, `popover-*`).
6. **Close reasons are `nsh/base`'s** (`"select"`, `"cancel"`, …); none is added.
7. **A row's content is its children, in order**, as Radix's `DropdownMenu.Item` takes any children (shadcn/ui puts
   the icon, the label and `DropdownMenuShortcut` in it): no `leading` / `trailing` slots. Each child is placed on its
   own (`children_each`), so the row keeps where its string children are and each child places itself against the
   first of them (before it: the leading part; after it: the end). An element first used to take the room left,
   which pushed the label to the row's end; it now does only when no string child follows (a look change, V4).
8. **Icons the library does not draw go in as children**, not as new `IconName` values. The library's `Icon` draws the
   few icons its own parts need; an app brings its own set (`nsh-icon`) or a logo, and the row gives it the leading
   icon's look. Growing `IconName` for the icons apps put in menus would make the library an icon set, and still miss
   the next app's.
9. **`description` is a prop of the row, not a child part.** The description shares the label's column (under it,
   with the leading part and the end centered on both lines), and a child cannot reach another child's place: each is
   placed on its own. As `toast()`'s `description`, `AlertDialog`'s and the platforms' menu item subtitles (AppKit's
   `NSMenuItem.subtitle`, iOS's `UIAction.subtitle`, Fluent's `subText`, React Aria's `description` slot), it is
   text; the name is shadcn/ui's (`CardDescription`, `DialogDescription`, A3). Content richer than a line of text is
   the app's own element, as the row's child. It is read with the label rather than as an accessibility description:
   a row's name is the text in it (with its shortcut), so a separate description would be read twice.
10. **A row is as tall as its content, at least the size's height**, as Radix's `DropdownMenu.Item` (shadcn/ui's
    `min-h`-less `py-1.5`: the row's padding, not a fixed height). A fixed height cut what was taller than a line: a
    32 avatar, a block of several lines. A block that is the whole row (an account card, a note with a link) is a
    child of the item with the item's padding taken off by the app, as shadcn/ui's `className="p-0"`, and an
    `accessibilityLabel` for its name when no string child gives one; it is highlighted, reached with the keyboard
    and chosen as any row. No `asChild`: the item is the row the menu moves through, and a part made of the app's
    element would leave the row's focus, roles and keys to it.
11. **Radio items draw the check, as checkbox items do**, as shadcn/ui's current styles do, not the earlier
    `new-york-v4`'s `CircleIcon size-2 fill-current` dot. macOS and iOS menus mark the chosen row with a check, whether
    the row is one of a set or an option on its own; screen readers tell the two apart by the role (`menuitemradio`,
    `menuitemcheckbox`), not by the mark. One mark also keeps the rows of a menu that has both kinds lined up and
    alike.
12. **The check sits at the row's end**, as shadcn/ui's current styles place it (`pr-8`, the indicator `absolute
    right-2`), not at its start as `new-york-v4` did (`pl-8`, `absolute left-2`). A checkable row starts as any row
    (its icon or leading element, else its label), so a menu that mixes commands and settings keeps one start for
    its labels, and a checkable row can lead with an icon without a column of checks before it. `inset` follows: it
    lines a label up with the rows that have an icon, no longer with a check column. A look change (V4): the props
    and parts are the same, `indicatorClass` / `indicatorStyle` style the same box.
13. **Up and Down go around the ends**, `nsh/base`'s keys: Down on the last item comes to the first, Up on the first to
    the last, as the desktops' native menus do and WAI-ARIA's menu pattern allows. A long menu is reached from either
    end with one key, and a menu that stops at its ends (a web menu's default) has no switch here: the keys are
    `nsh/base`'s, not rewritten (conventions.md, "What decides what").
14. **`align` is `"start"` by default**, `nsh/base`'s `Menu` default (api-design.md A1, D1) and the desktops'
    pull-down menus, which hang from the trigger's start edge, so the eye goes from the trigger's label straight down
    the rows. A web menu's content is centered on its trigger by default: a menu brought over from such code keeps
    its centering only with `align="center"`, to check for each menu moved over (the change shows most with a narrow
    trigger, an icon button, and a wide menu).
15. **Not modal**: while a menu is open the page keeps its hover and scrolling, and on the desktops a press outside
    closes the menu and goes on to what is under the pointer, as every popup of the library and `nsh/base` does
    (dialog.md, "Overlays"): one press both leaves the menu and does what the user pressed (another menu's trigger,
    a tab, a field), rather than a first press that only closes. A web menu that is modal by default (the page under
    it taking no pointer, its scrolling locked, the dismissing press swallowed) behaves otherwise; code brought over
    must not count on that press being swallowed: a button pressed to dismiss the menu acts. On touch screens a
    transparent backdrop takes the press, which only closes (`nsh/base`), so a tap on the page does not act by
    mistake there.
16. **`onCloseAutoFocus`, an event, not a `returnFocus` prop.** NSH's events cannot be cancelled (no
    `preventDefault()`), but a `focus()` asked for as the menu closes outranks the trigger's return, so the event
    alone lets the app choose, as Radix's does. A `returnFocus` ref prop would need NSH to focus a TSX `ViewRef` from
    Rust, which it does not offer (`NodeRef` only scrolls). The name is Radix's (A3); `ContextMenu` and `Popover` have
    the same event.
17. **Tab leaves the menu in one press**, `nsh/base`'s menu behavior since nsh#4015 (nsh after 0.8.0), as WAI-ARIA's
    menu button has it: Tab and Shift+Tab in an open menu, from any level, close every level (reason `"focus"`, as
    `Select`'s list closes) and move the focus on to the stop after the trigger (before it, on Shift+Tab; the window's
    stops, or the dialog's the menu is in, wrapping around at the ends), however the menu opened. `onCloseAutoFocus`
    is heard first, and a `focus()` the app asks for there outranks the move. The items are no Tab stops, and a menu
    left open would cover where the focus went. Before it (nsh#3989, nsh#4008) the key stopped on the trigger, so
    leaving took a second Tab. The keys are `nsh/base`'s; the library adds nothing.
18. **Leading icons, group lines and shortcuts are a host's to turn off, with tokens.** Desktop and phone apps draw
    an icon before a menu row's label and a line between its groups; menus on web pages mostly draw neither, the
    labels starting at the row's start and the groups running on. Desktop menus show a command's shortcut; a phone
    app's menus, with no keyboard, do not. That is the host's convention, not the screen's choice, so it is a theme
    token (`menu-item-icon-visible`, `menu-group-separator-visible`, `menu-shortcut-visible`, 1 by default: the look before them) that each
    host sets once, rather than an app checking which platform it runs on around every `icon`, separator and
    shortcut.
    Without the line the groups keep no space between them either, as such web menus do: a gap with no line would
    read as a stray margin, and a group that needs naming has its `DropdownMenuLabel`. `menu-item-icon-visible` 0 takes the
    `inset` blank away too, since there is no icon to line up with (a check at the start keeps it: Decisions 19). Named after the part with `-visible`, the
    property a part's visibility switch ends in ([tokens.md](../tokens.md), "Host conventions"), so none reads as a
    color beside `menu-item-icon-foreground` or `menu-separator` (the line's color).
19. **Which side a row's icon and check are on, and whether a menu is a sheet, are a host's, with tokens**
    ([tokens.md](../tokens.md), "Host conventions"):
    - `menu-item-icon-side` (0 start, the default; 1 end): iOS's menus put a row's image after its title; macOS's,
      Windows', Material 3's ([Menus](https://m3.material.io/components/menus/guidelines)) and the web's before it.
      It moves the `icon` prop's icon, which the library draws, after the label and its shortcut; an element the
      app places before the label stays there (NSH has no `order` to move it), so an icon a host may move is given
      as `icon`. With icons at the end, an `inset` row or label keeps its blank only while the checks are at the
      start (`menu-item-check-side` 1), so its label lines up with a checkbox's or a radio item's; else it has
      nothing to line up with and leaves none.
    - `menu-item-check-side` (0 end, the default; 1 start): macOS's and Windows' menus, and Radix's own examples,
      put the check before the label; shadcn/ui's current styles put it at the end (Decisions 12). The rows of
      `Select`, `Combobox` and `Command` follow the same token, so a host's checks are on one side everywhere.
    - `menu-presentation` (0 the device's way, the default; 1 a popup; 2 a sheet): `nsh/base`'s `presentation`,
      for a host whose menus on a phone are popups (a web page, as shadcn/ui's are) or whose menus are sheets on
      a tablet too. Its Rust type is `nsh/base`'s `MenuPresentation` itself (`Auto`, `Popover`, `Sheet`, X4 and
      A1): its variants, in their order, are the token's numbers, which a compile-time check holds to them. A phone's menus are sheets by default, so the sides above apply in the sheet too: iOS's own
      menus there (`UIMenu`) keep the image after the title, which `menu-item-icon-side` 1 gives.

    The parts drawn on the side not taken are made but not laid out (`hidden`), so a theme change moves them with
    no new rows.

Settled in implementation (a phone app's rows):

20. **Rows take the list rows' tokens.** A row's press is `foundation::menu::pressed` (the highlight at
    `menu-item-active-opacity`, 1 by default: unchanged), a checkbox's and a radio item's check is `check_icon`
    (`menu-item-check-size-<size>`, `menu-item-check-foreground` and `-focus-foreground`: the box, the check and its
    colors as before by default), and while `menu-item-separator` shows, a line runs under each row (items, checkable
    items, submenu triggers) from its label's start (past a check at the start and the `icon` or an `inset` blank; an
    element the app places before the label is not counted) to its end, as `Select`'s rows have it. The menu does not
    know its rows' order (they are the app's children, added and removed as it likes), so the line sits just below the
    row's edge and the last row clips its own (`last:overflow-hidden`, made only while the line shows): the lines fall
    between rows, and a highlighted row covers the line above it, as a phone's lists do. `last:` is the last child of
    the row's parent, so the last row of a `DropdownMenuGroup` or `DropdownMenuRadioGroup` clips its line too (the
    group's separator divides the groups; with `menu-group-separator-visible` 0 nothing does); a submenu trigger,
    which `nsh/base` wraps in a view of its own, does not clip (it would always be that view's last child), so a menu
    ending with one ends with a line. A check whose indicator the app colors (`indicatorClass` / `indicatorStyle`)
    keeps taking the box's color, as before: `check_icon` sets the check's own color, which the box's color
    cannot reach. `check_icon` draws its colors as classes keyed to the row's group (`group-focus/…`,
    `group-active/…`): `nsh/base` marks a `Select`'s, `Combobox`'s or `Command`'s highlighted row by projecting focus
    on it, which a group's `focus:` sees and a typed `focus-within` does not. No API changes.
