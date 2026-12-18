# Tabs

Status: implemented (P2). A set of views of one page, one shown at a time, switched by a row of tabs:
a segmented list, underlined tabs, folder tabs, outlined pills or a row of metrics. A tab with a
`TabsClose` is closable.

## Usage

- The sections of a settings page, the views of one object (Overview, Activity, Settings), a chart's periods, the panes
  of a dialog.
- Files or results the user opens beside each other in one pane and closes (a preview pane's open files, a query
  editor's result sets): `enclosed` tabs, each with a `TabsClose`.
- Search terms: tabs, tab bar, tab list, segmented control, segmented tabs, underline tabs, folder tabs, enclosed tabs,
  card tabs, pill tabs, outline tabs, outlined tabs, closable tabs, close button on a tab.

## When not to use

| Need | Use instead |
|---|---|
| Navigating between pages or windows of the app | The app's navigation (`nsh/base`'s navigation, a sidebar) |
| A document workspace: tabs dragged between panes, split, pinned, kept across launches | A dock or tab area of the app's (gpui-kit's document tabs). Closable `enclosed` tabs cover a pane's few open items, not a workspace |
| Choosing a value a form submits | [RadioGroup](radio-group.md), [Select](select.md) |
| The system's segmented control on phones | `nsh/mobile`'s `SegmentedControl` (native on iOS and Android) |
| A bar at the bottom of a phone app | `nsh/mobile`'s `TabBar` |

## Built on

`nsh/base`'s `Tabs` (the list) and `Tab` (`crates/nsh-base/src/tabs.rs`, keys in `roving.rs`). `nsh/base` holds no value
and no content: each tab is told whether it is selected and reports `onPress`. This library adds what tabs
need around them: the value (`Tabs`, controlled or not), the panels (`TabsContent`) and the look.

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Keyboard | The list is one Tab stop, at the selected tab (else the first enabled); with an orientation, Left / Right (a row) or Up / Down (a column) move between tabs around the ends, the other pair left to the page; Home / End; disabled tabs passed over |
| Activation | The tab the focus moves to reports `onPress` (automatic activation, the common default); Space and Return press the focused tab; presses from the pointer and touch |
| Accessibility | The list a `tablist` named by `accessibilityLabel`, with its orientation; each tab a `tab` with `selected`; `disabled` |
| States | `selected:` and `disabled:` on each tab; `focus-visible:` for keyboard focus |
| Terminal | Tabs in a row two Cells apart, the selected one bold on a band; this library's look does not apply there |

`nsh/base`'s indicator is **not used**; the list draws its own, which travels to the selected tab the same way: see
Decisions 2.

### Implementation

- **`Tabs`** (the root) is a view of this library's. It holds the value (the app's `value`, else its own signal from
  `defaultValue`) and provides a `TabsContext` (the value, the setter that reports `onChange`, the orientation).
- **`TabsList`** is `nsh_base::tabs()`, with `orientation` from the root's context (read when made, as `nsh/base`
  reads it) and `accessibilityLabel`; it provides the `variant` and `size` to its triggers. Its first child is the
  indicator, a view of this library's behind the triggers that follows the selected trigger (`View::follow`): along
  the list it spans the trigger, placed natively after each layout, and travels to the next one with a spring;
  across the list its style places it.
- **`TabsTrigger`** is `nsh_base::tab()` with `selected = context.value == value` and `onPress` setting the value
  (reported only when it changes). Its look is set on its root element with bindings; while selected it gives the list
  its element for the indicator to follow, and draws no fill, edge or shadow of its own. A trigger outside a `Tabs`
  renders unselected and logs a warning in development builds.
- **`TabsContent`** is a view of this library's, made only while its value is the selected one (a hidden panel
  holds nothing), with the `tabpanel` role.

## API

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `Tabs` | `<Tabs>` | `tabs()` | The root: the value, the list and the panels |
| `TabsList` | `<TabsList>` | `tabs_list()` | The row (or column) of triggers |
| `TabsTrigger` | `<TabsTrigger>` | `tabs_trigger()` | One tab |
| `TabsClose` | `<TabsClose>` | `tabs_close()` | The "×" in a trigger: makes the tab closable |
| `TabsContent` | `<TabsContent>` | `tabs_content()` | The panel shown while its tab is selected |

TSX apps that also use `nsh/base`'s `Tabs` rename one (`import { Tabs as BaseTabs } from "nsh/base"`), as conventions
say.

### `Tabs`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `string` / `Prop<Option<SharedString>>` | Uncontrolled | The selected tab's value (controlled): the app sets it in `onChange`. A value it does not take is not kept: left out later, the tabs go back to `defaultValue` |
| `defaultValue` | `default_value` | `string` | — | The first value while uncontrolled |
| `orientation` | `orientation` | `"horizontal"` \| `"vertical"` (`Axis`) | `"horizontal"` | The list's direction and keys; the layout: the list above the panels (horizontal) or beside them (vertical). Read when made |
| `children` | `.child(..)` | `TabsList`, `TabsContent`, elements | — | |
| `class` / `style` | `class` / `style` | | | The root |

Event: `onChange({ value })` (`TabsEvent::Change(SharedString)`, `#[args(value)]`), when the user selects another tab
(a press, or an arrow, Home or End moving the focus to it). NSH's name (conventions), not `onValueChange`.

### `TabsList`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"line"` \| `"enclosed"` \| `"metric"` \| `"outline"` (`TabsVariant`) | `"default"` | `default`: a segmented list; `line`: underlined tabs on no fill; `enclosed`: folder tabs on a line along the panels, the selected one joined to its panel; `metric`: figures to compare, each a label over its `count`, in equal framed columns; `outline`: a row of pills, each framed, the selected one's frame and text in the primary color (see Variants) |
| `size` | `size` | `Size` | `"md"` | The list's height and the triggers' type, icon and padding. In `metric`, only the label and icon scale |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the list ("Sections") |
| `role` | `role` | `AccessibilityRole \| null` | `null` (a tab list) | The list's role. `"radiogroup"`: a radio group and its triggers radios, for a list that filters or sets what the page shows rather than switching between panels; see Accessibility. Other roles are not taken (a debug build warns). Read when made |
| `overflow` | `overflow` | `"visible"` \| `"menu"` (`TabsListOverflow`) \| `null` | `null` (`tabs-list-overflow`: `"visible"`) | What a horizontal list does with tabs its parent has no room for: `"visible"` keeps them in the row, for the app's scroll view; `"menu"` moves those that do not fit to a "More" menu at its end ([Many tabs](#many-tabs)). Left out, the host's convention decides. Read when made; a vertical list and a `metric` list keep every tab |
| `children` | `.child(..)` | `TabsTrigger`s, elements | — | The triggers, or views around them (a badge beside one); with a "More" menu, what goes with a trigger goes inside it ([Many tabs](#many-tabs)) |
| `class` / `style` | `class` / `style` | | | The list, with the "More" menu too |

### `TabsTrigger`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `string` | — | Its value, unique in its `Tabs` |
| `children` | `.child(..)` | text, elements | — | Its label, in a `label` part; an element (an icon) as it is, beside it |
| `icon` | `icon` | `IconName` | — | An icon before the label |
| `count` | `count` | `string \| null` | — | A count or figure for the tab ("12", "1.2k", "$3,400"): muted after the label, or in a `metric` list large under it. Tabular digits |
| `disabled` | `disabled` | `boolean` | `false` | No presses, passed over by the keys, dimmed |
| `accessibilityLabel` | `accessibility_label` | `string` | — | Its name, when its children have no text (an icon-only tab) |
| `textValue` | `text_value` | `string` | its `accessibilityLabel`, else its `value` | Its label as text, which a list's "More" menu shows for it while it does not fit: the menu cannot show the children. Give it in a list with `overflow="menu"` |
| `accessibilityDescription` | `accessibility_description` | `string` | — | Read after the name |
| `hitSlop` | `hit_slop` | `number` \| `Partial<Edges>` (`EdgeInsets`) | 0 | How far outside its bounds presses still count (`nsh/base`'s): for triggers that stand apart; in a list they touch. No `null`, unlike `Button`'s (see Decisions) |
| `class` / `style` | `class` / `style` | | | The tab |
| `labelClass` / `labelStyle`, `iconClass` / `iconStyle` | `label_class` …, `icon_class` … | | | The `label` and `icon` parts |
| `countClass` / `countStyle` | `count_class` / `count_style` | | | The `count` part |

Selecting is the root's `onChange`. A trigger's own events (`TabsTriggerEvent`) are for what a press does besides
selecting (pressing the selected tab again scrolls its view to the top) and for the focus:

| TSX | Rust | When |
|---|---|---|
| `onPress(e)` | `Press(PressEvent)`; `.on_press(move \|e: &PressEvent\| ..)` | Pressed (never while `disabled`), selected already or not, with [Button](button.md)'s `PressEvent`; after the root's `onChange` when the press selected it. Not for a tab the arrows reach |
| `onFocus` / `onBlur` | `Focus` / `Blur`; `.on_focus(..)` / `.on_blur(..)` | It took the keyboard focus (Tab, or an arrow in its list) / lost it |
| `onClose` | `Close`; `.on_close(..)` | The user asked to close it: its `TabsClose` was pressed, the middle mouse button was released over it, or Delete or Backspace while it has the keyboard focus. Only a tab with a `TabsClose` in it, never while `disabled`. The app removes the tab, and selects another if it was the selected one |

A trigger with a `TabsClose` in it is closable: Delete and Backspace close it while it has the keyboard focus, the
middle mouse button anywhere on it (as a browser's and an editor's tabs), and its
`accessibilityDescription`, when left out, is "Press Delete to close" (`close-tab-hint`, translatable). A trigger the
app removes while it has the keyboard focus gives the focus to the tab selected once the update has rendered, the one
the app selected in `onClose`, so the keyboard stays in the list and Delete again closes that one. Select the next tab,
else the one before, as tab strips do.

`onPress`, `onFocus` and `onBlur` are heard on the root, as Button's (button.md, NSH gaps G4): `nsh/base`'s `Tab`
reports its press without the data, and also when the arrows reach it. A trigger's state
is its `Tabs`' value, and `nsh/base`'s `Tab` is a tab for screen readers: no `selected`, `expanded` or `role` prop.

### `TabsClose`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `accessibilityLabel` | `accessibility_label` | `string` | "Close" (`close`, translatable) | What screen readers call it; put the tab's name in it ("Close Report.pdf") |
| `hitSlop` | `hit_slop` | `number` \| `Partial<Edges>` (`EdgeInsets`) | 0 | How far outside its bounds presses still count, closing the tab (`nsh/base`'s type, as the trigger's): a larger target than its 16 points without a larger look. Around it, in its tab, a press selects the tab, so the slop takes those presses (see Decisions) |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | | | The "×" |
| `class` / `style` | `class` / `style` | | | The button (visibility on hover, its place) |

Written in a `TabsTrigger`'s children, after its label. Being there makes the tab closable; a press on it reports the
trigger's `onClose` and does not select the tab. It is not a stop of Tab (the focused tab's Delete is the keyboard's
way); it is a button for screen readers, disabled with its tab. Outside a trigger it closes nothing (a debug build
warns). No events of its own: closing is the trigger's (`onClose`), where the tab's value is known.

### `TabsContent`

| TSX | Rust | Type | Description |
|---|---|---|---|
| `value` | `value` | `string` | The tab it belongs to |
| `accessibilityLabel` | `accessibility_label` | `string` | What screen readers call the panel, when its first heading does not name it (Accessibility) |
| `children` | `.child(..)` | elements | Made while selected, released otherwise |
| `class` / `style` | `class` / `style` | | The panel (`flex: 1`) |

A panel is a stop of Tab after its list (not beside a `role="radiogroup"` list, where it is no tab panel): see
Accessibility.

A `forceMount` (keeping a hidden panel's state) is not offered in P2: an app that must keep a panel's state keeps
it in its own signals, or shows and hides its own views with the value.

### Many tabs

By default a horizontal list is as long as its tabs, past its parent's end: the app puts it in a horizontal scroll view.
With `overflow="menu"` (or, left out, `tabs-list-overflow` set to 1 by the host, as Material's and many desktop apps'
tab strips do), the tabs that do not fit leave the row for a "More" menu at its end:

- The list is no wider than its parent, and as wide while tabs are in the menu; `class` / `style` stay on the list,
  as without the menu (an app's `w-full` widens it, its `px-4` narrows the room). The room is inside the list's
  padding and border, the app's too, taken as wide at the end as before the first trigger. A `Tabs` in a parent
  that sizes to its content gives it no limit, so every tab fits.
- The triggers keep their own widths in the row (in the `default` look too, whose segments otherwise share it). A
  `metric` list keeps every tab: its tabs are equal columns sharing its width, so none is left out for want of room.
- As many tabs as fit stay, from the start, in the row's order (a tab made later, behind a condition, keeps its
  place); the selected one always does, in place of the last ones it needs room for. Each trigger is measured while
  it is in the row, and it alone: a view around it (a badge beside it) is not measured and stays in the row when
  the trigger goes to the menu, so with a menu what goes with a trigger goes inside it, as a child element (an
  icon, a badge) or its `count`.
- The "More" button has a trigger's look: "More" (`more-tabs`, translatable) and a chevron. Its menu lists the other
  tabs, by their `textValue` (else their `accessibilityLabel`, else their `value`), disabled ones disabled. Choosing
  one selects it, which brings it into the row.
- The arrows move between the tabs in the row; one in the menu is out of their reach until it is chosen.
- A vertical list, or a terminal, keeps every tab.

### Parts

| Part | What | Customize with |
|---|---|---|
| list | `nsh/base`'s tab list | `TabsList`'s `class` / `style` |
| trigger | `nsh/base`'s tab | `TabsTrigger`'s `class` / `style` |
| `label` | The text wrapping each string child of a trigger | `labelClass` / `labelStyle` |
| `icon` | A trigger's icon | `iconClass` / `iconStyle` |
| `count` | A trigger's `count` | `countClass` / `countStyle` |
| close | A trigger's `TabsClose` | `TabsClose`'s `class` / `style`, its "×" `iconClass` / `iconStyle` |
| content | A panel | `TabsContent`'s `class` / `style` |

## Variants and sizes

In classes (the list's `h-9` is `lg`):

- Root: `flex gap-2`, a column when horizontal.
- List: `inline-flex w-fit items-center justify-center rounded-lg p-0.5 text-muted-foreground h-9` (horizontal),
  `h-fit flex-col` (vertical); `default`: `bg-muted`; `line`: `gap-1 bg-transparent rounded-none`.
- Trigger: `h-full flex-1 items-center justify-center gap-2 rounded-md border border-transparent px-2
  py-1 text-sm font-medium whitespace-nowrap text-foreground/60 hover:text-foreground transition-all`, icons `size-4`;
  vertical `w-full justify-start`; selected `bg-background text-foreground shadow-sm`, dark `border-input
  bg-input/30 text-foreground`; dark rest `text-muted-foreground`. `line`: selected has no fill, border or shadow, and
  an underline (`after:`) `bg-foreground h-0.5` at `bottom-[-3px]`, on the list's bottom edge, fading in; vertical: no
  underline, the selected trigger filled `bg-accent` with a selected tab's text (`tabs-trigger-selected-foreground`, so a
  hovered tab, `foreground`, is never darker than the selected one) (Decisions 6). `gap-1` at `xs` and `sm`.
- Content: `flex-1 outline-none`.

### Variants

| | `default` (segmented) | `line` |
|---|---|---|
| List | Fill `tabs-list`, corners `tabs-list-radius` (10), padding `tabs-list-padding` (2); an edge `border-width` × `tabs-list-border` (transparent) inside its bounds, over the fill and under the triggers, taking no room (an inset ring) | No fill, square, the same padding, triggers `tabs-line-gap` (4) apart; a `border-width` line in `tabs-line-border` (transparent) along its panel side (under a row, at the end of a column), the whole list long, under the underline |
| Trigger at rest | No fill, a 1 pt edge in transparent, text `tabs-trigger-foreground` | Same |
| Trigger hovered | Text `tabs-trigger-hover-foreground` | Same |
| Trigger selected | Text `tabs-trigger-selected-foreground`, on the indicator: fill `tabs-trigger-selected`, edge `tabs-trigger-selected-border`, shadow tier `tabs-trigger-selected-shadow` (2, `sm`), the trigger's corners | Text `tabs-trigger-selected-foreground`; the indicator an underline `tabs-line-indicator-width` (2) thick in `tabs-line-indicator`, as long as the trigger, its bottom edge on the list's; a column: the indicator a fill `tabs-line-selected` with the trigger's corners, text `tabs-line-selected-foreground` |
| Dark | Rest text `muted-foreground`; selected fill `input` at 30%, edge `input` | Rest text `muted-foreground`; no selected edge |

`enclosed` (folder tabs):

- List: no fill, square, no padding, triggers touching; a `border-width` line in `tabs-enclosed-border` along its panel
  side (its bottom in a row, its end in a column), the list's whole length. Triggers keep their own width from the
  start of the line (no `flex: 1`), as tall as the list; their corners square on the panel side.
- Selected: the indicator in `tabs-enclosed-selected` (`background`, the panel's usual fill) with a `border-width` edge
  in `tabs-enclosed-border` on its other sides and `tabs-trigger-radius` corners away from the panel. It reaches the
  panel side and covers the line there, so the tab and the panel read as one surface; it travels to the selected tab as
  in the other variants.
- The root puts no `tabs-gap` between an `enclosed` list and its panels: the panel starts at the line. The panel's own
  fill and edges are the app's (`class` on `TabsContent`, or a `Card` in it); a panel in another fill sets
  `tabs-enclosed-selected` to it.
- Text and states as in the other variants.

`metric` (figures to compare: "Pending 128", "Resolved today 56"):

- List: as wide as its parent (`w-full`; a class goes over it), a `border-width` frame in `tabs-metric-border`,
  corners `tabs-metric-radius` (`radius-xl`), no fill, no padding; its contents clipped to its corners.
- Triggers: equal columns (`flex: 1 1 0`), as tall as their content; padding `tabs-metric-padding-x` (16) and
  `tabs-metric-padding-y` (12); the label (`tabs-metric-foreground`, `muted-foreground`) over the `count`
  (`tabs-metric-count-font-size`, `text-xl`, semibold, `tabs-metric-count-foreground`), `tabs-metric-gap` (4) apart,
  both measured from the column edge, including the transparent focus border in the padding. Long labels and
  counts truncate within their column. Each tab except the last draws a `border-width` divider in
  `tabs-metric-border` on its end edge. In a vertical list the divider runs along the bottom instead.
  Unselected tabs take `tabs-metric-hover` (`muted` at 50 %) on hover and while held. The focus ring sits
  inside the trigger so the frame cannot clip it.
- Selected: the label and the count in `tabs-metric-selected-foreground` (`primary`), the one variant whose text
  takes the primary color, and a `tabs-metric-indicator-width` (2) bar in `tabs-metric-indicator` along the list's
  bottom, the tab's whole width, travelling as the other variants' indicators do. In a column the bar stands at the
  tab's start edge.
- A row of figures that cannot be selected is not a tab list: it is a row of `Card`s.

`outline` (pill tabs: a row of views or filters, each tab framed on its own):

- List: no fill, square, no padding (a pill is as tall as the list: 24 / 28 / 32 / 36 on a pointer), no line along its
  panel side; triggers
  `tabs-outline-gap` (8) apart, keeping their own width from the start of the row (no `flex: 1`), as `enclosed`'s.
- Triggers: a `border-width` edge in `tabs-outline-border` (`border`), corners `tabs-outline-radius` (a pill: drawn at
  half the trigger's height), horizontal padding `tabs-outline-padding-x-<size>` (8 / 10 / 12 / 16, in place of
  `tabs-trigger-padding-x`). Text `tabs-trigger-foreground`; an unselected tab is filled with `tabs-outline-hover`
  (`secondary`) under the pointer and while held, its text `tabs-trigger-hover-foreground`.
- Selected: text `tabs-outline-selected-foreground` (`primary`); the indicator is a `border-width` edge in
  `tabs-outline-selected-border` (`primary`) with the trigger's corners and no fill, travelling as in the other
  variants, and the selected trigger's own edge gives way to it. A disabled selected tab keeps that edge, dimmed.
- A list with a "More" menu draws its "More" button as an unselected `outline` tab: the same edge, corners, padding
  and hover fill.

A `count` in the other variants follows the label, `tabs-count-foreground` (`muted-foreground`), in the label's size
and weight: "All 128" on a segmented list.

`TabsClose`: a square as large as the trigger's icon (16 at `md`), its "×" a size smaller (12 at `xs` / `sm` / `md`,
14 at `lg`) in the tab's text color, corners `tabs-close-radius`, `tabs-close-hover` under the pointer and while held,
when it also sinks to `scale-active-sm` (0.9, a small control's press, conventions; none with reduced motion).

### Sizes

The fixed heights, padding and content-based widths below apply to the single-line variants. A `metric`
list uses the label and icon sizes below and grows to fit its content.

| `size` | List height (pointer / touch) | Trigger height | Text | Icon |
|---|---|---|---|---|
| `xs` | 24 / 32 | 20 / 28 | 12 | 12 |
| `sm` | 28 / 36 | 24 / 32 | 14 | 14 |
| `md` | 32 / 40 | 28 / 36 | 14 | 16 |
| `lg` | 36 / 48 | 32 / 44 | 16 | 16 |

- The list's height is `tabs-list-height-<size>` (`control-height-<size>`): 32 at `md`, 36 at `lg`,
  as every control here. An `outline` trigger takes the list's whole height (its list has no padding): the list's
  column above. A vertical list sizes to its triggers instead, each as tall as in a row.
- A trigger fills the list's height inside its padding, its content centered: the band around the selected trigger is
  `tabs-list-padding` (2) on every side, so its corners are concentric with the list's (gpui-kit's Design Guides: the
  selected fill shares the container's silhouette). It has no vertical padding (a fixed `py-1` would fit one size
  only). Horizontal padding `tabs-trigger-padding-x` (8), icon-to-label gap 4 at `xs` and `sm`, 8 at `md` and `lg`
  (Button's), text `font-size-<size>` at `tabs-trigger-font-weight` (`font-weight-medium`), one line; the selected
  trigger at `tabs-trigger-selected-font-weight` (the same by default; a design system whose selected tab is bolder
  sets it). Both are read when the trigger is made (font weight takes no binding); the selected one follows the
  selection. The "More" button takes `tabs-trigger-font-weight`.
- Triggers share the list's width, each growing from its content (`flex: 1 1 auto`; see [NSH gaps](#nsh-gaps) 5); the
  list is as wide as its content (`w-fit`, and `h-fit` beside vertical panels: a root that stretches its children does
  not stretch the list, and a row's `items-center` still centers it), or as the app's `class` sets (`w-full`,
  `w-[400px]`). In a column each trigger takes the full width and starts its content at the start.
- Corners: the list `tabs-list-radius` (`radius-lg`, 10), the trigger `tabs-trigger-radius` = list radius − padding
  (8, `radius-md`): concentric (conventions). An `outline` trigger is a pill instead (`tabs-outline-radius`), with its
  own padding (`tabs-outline-padding-x-<size>`): a pill's round ends take more room as it grows.
- Root: the list and the panels `tabs-gap` (8) apart, in a column (horizontal) or a row (vertical).

## States

For `metric`, see the fill and focus ring exceptions above.

| State | Look |
|---|---|
| Hover (pointer, enabled) | Text `tabs-trigger-hover-foreground`, and in `outline` the fill `tabs-outline-hover`; the selected tab unchanged |
| Pressed | An unselected tab's text (and an `outline` tab's fill) takes the hover's while held (the hover's; on a touch screen the only feedback between the press and the release that selects); the selected tab unchanged; no sink, which the indicator behind the selected tab would not follow. A held `TabsClose` takes `tabs-close-hover` and sinks to `scale-active-sm` (0.9) |
| Selected | See Variants |
| Panel focus-visible | A `TabsContent` with the keyboard's focus: a `ring-width` band of `ring` at `ring-opacity` inside its edge, over its content; on a touch screen a `border-width` line of `ring`. See Accessibility |
| Focus-visible | Edge `tabs-trigger-border-focus` and a `ring-width` (3) ring in `tabs-trigger-ring` outside the trigger, taking no layout (`focus-visible:border-ring ring-[3px] ring-ring/50`; an extra `outline-1 outline-ring` would be the same edge drawn again and is not added). Touch: the edge only |
| Disabled | `opacity-disabled`, no hover; the arrow cursor |

The indicator travels to the newly selected tab on a spring (a 280 ms response, a damping ratio of 0.85: `nsh/base`'s),
at once with reduced motion; a layout that moves or resizes the selected tab moves it in the same frame. Where it
first shows it is placed at once, with no travel: tabs made later (in a dialog that opens), and a value given again
after none (the indicator hidden in between), as `nsh/base`'s placement does for a view that starts following or
shows again. It is hidden
while no tab is selected, and dimmed (`opacity-disabled`) while the selected tab is disabled. Colors transition over
`duration` (`transition-all`), none with reduced motion. The cursor is the arrow (a tab is not a link). The list's ring needs
`ring-width` of room around it: a `TabsList` against the edge of an `overflow-hidden` container gets its ring clipped
(as Input says).

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| List height | 24 / 28 / 32 / 36 | 32 / 36 / 40 / 48 |
| Hit area | The trigger | The trigger (no hit slop: NSH gaps 4) |
| Close hit area | The "×" (16 at `md`); `hitSlop` widens it, `4` reaching 24 (WCAG 2.5.8's minimum) | The same; `14` reaches 44 |
| Focus | Edge and ring | Edge only |
| Hover | Yes | No |
| Close | The "×", the middle button anywhere on the tab, Delete / Backspace | The "×" |
| Many tabs | The app puts the `TabsList` in a horizontal scroll view (`nsh/base` keeps the arrow pair across the row for the page); a tab the arrows reach out of its sight scrolls into view (NSH gaps 8). Or `overflow="menu"`: [Many tabs](#many-tabs) | The same |

The same look on every platform; a phone app that wants the system's segmented control uses `nsh/mobile`'s
`SegmentedControl`.

## Accessibility

- `nsh/base`'s: the list is a `tablist` with its orientation and `accessibilityLabel`; each trigger a `tab` with
  `selected` and `disabled`; one Tab stop, the arrows, Home and End (see Built on).
- `TabsContent` has the `tabpanel` role. NSH has no labelledby or controls link between elements a component does
  not own (Input's G1), so a panel is not named by its tab; give the panel an `accessibilityLabel` when its first
  heading does not name it.
- Each `TabsContent` is a stop of Tab after its list, as WAI-ARIA's tabs pattern has it: a panel with nothing
  focusable in it (text, a chart) is still reached from the keyboard, and a screen reader reads it there. Tab goes
  from the list to the panel, then into what is focusable in it. Its focus ring is drawn inside its edge, over its
  content (a view of the library's, the panel's last child, taking no layout, presses or reading), not outside as a
  control's: see Decisions 12. Its corners are square: a panel the app rounds gets a ring past its corners. A click on
  the panel's text shows no ring. Beside a `role="radiogroup"` list the panel is no tab panel, and no stop.
- Icons and the indicator are hidden from screen readers. An icon-only trigger needs `accessibilityLabel`.
- A closable tab (with a `TabsClose`) follows WAI-ARIA's tabs pattern for deletable tabs: Delete (and Backspace, the
  key Macs label Delete) closes the focused tab, and the tab says so in its description ("Press Delete to close"), as
  `nsh/base`'s `Tab` suggests for its `accessibilityDescription`. The `TabsClose` is a `button` for screen readers,
  named "Close" or the app's `accessibilityLabel`, and no Tab stop: the list stays one stop.
- With `role="radiogroup"` on the `TabsList` the same look is drawn on `nsh/base`'s `RadioGroup` and `Radio`: the list is a
  `radiogroup` named by `accessibilityLabel`, each trigger a `radio`, the selected one checked. The keyboard is the
  radio group's: one Tab stop at the selected trigger, every arrow moves to the next one and selects it (the list
  has no orientation for screen readers; there is no Home or End), Space selects the focused one. A trigger's
  `accessibilityDescription` is not read (`nsh/base`'s `Radio` takes none), and a `TabsContent` has no role: such a
  list usually has no panels, the page below it showing what `onChange` asks for. Use it for a segmented filter over
  one list ("All / Open / Closed"); views of a page keep `tabs`.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:tabs -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `tabs-gap` | length | `spacing × 2` | 8 |
| `tabs-list` | color | `muted` |  |
| `tabs-list-border` | color | `transparent` |  |
| `tabs-list-radius` | length | `radius-lg` | 10 |
| `tabs-list-padding` | length | `spacing × 0.5` | 2 |
| `tabs-list-height-xs` | length | `pointer_touch(control-height-xs, control-height-touch-xs)` | 24 (touch 32) |
| `tabs-list-height-sm` | length | `pointer_touch(control-height-sm, control-height-touch-sm)` | 28 (touch 36) |
| `tabs-list-height-md` | length | `pointer_touch(control-height-md, control-height-touch-md)` | 32 (touch 40) |
| `tabs-list-height-lg` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `tabs-trigger-radius` | length | `tabs-list-radius − tabs-list-padding` | 8 |
| `tabs-trigger-padding-x` | length | `spacing × 2` | 8 |
| `tabs-trigger-foreground` | color | `light_dark(foreground × 60%, muted-foreground)` |  |
| `tabs-trigger-font-weight` | number | `font-weight-medium` | 500 |
| `tabs-trigger-selected-font-weight` | number | `tabs-trigger-font-weight` | 500 |
| `tabs-trigger-hover-foreground` | color | `foreground` |  |
| `tabs-trigger-selected` | color | `light_dark(background, input × 30%)` |  |
| `tabs-trigger-selected-foreground` | color | `foreground` |  |
| `tabs-trigger-selected-border` | color | `light_dark(transparent, input)` |  |
| `tabs-trigger-selected-shadow` | number | `2` | 2 |
| `tabs-trigger-border-focus` | color | `ring` |  |
| `tabs-trigger-ring` | color | `ring × ring-opacity` |  |
| `tabs-line-gap` | length | `spacing` | 4 |
| `tabs-line-border` | color | `transparent` |  |
| `tabs-line-indicator` | color | `foreground` |  |
| `tabs-line-indicator-width` | length | `2` | 2 |
| `tabs-line-selected` | color | `accent` |  |
| `tabs-line-selected-foreground` | color | `tabs-trigger-selected-foreground` |  |
| `tabs-enclosed-selected` | color | `background` |  |
| `tabs-enclosed-border` | color | `border` |  |
| `tabs-count-foreground` | color | `muted-foreground` |  |
| `tabs-metric-border` | color | `border` |  |
| `tabs-metric-radius` | length | `radius-xl` | 14 |
| `tabs-metric-padding-x` | length | `spacing × 4` | 16 |
| `tabs-metric-padding-y` | length | `spacing × 3` | 12 |
| `tabs-metric-gap` | length | `spacing` | 4 |
| `tabs-metric-foreground` | color | `muted-foreground` |  |
| `tabs-metric-count-foreground` | color | `foreground` |  |
| `tabs-metric-count-font-size` | length | `text-xl` | 20 |
| `tabs-metric-hover` | color | `muted × 50%` |  |
| `tabs-metric-selected-foreground` | color | `primary` |  |
| `tabs-metric-indicator` | color | `primary` |  |
| `tabs-metric-indicator-width` | length | `2` | 2 |
| `tabs-outline-gap` | length | `spacing × 2` | 8 |
| `tabs-outline-radius` | length | `9999` | 9999 |
| `tabs-outline-padding-x-xs` | length | `spacing × 2` | 8 |
| `tabs-outline-padding-x-sm` | length | `spacing × 2.5` | 10 |
| `tabs-outline-padding-x-md` | length | `spacing × 3` | 12 |
| `tabs-outline-padding-x-lg` | length | `spacing × 4` | 16 |
| `tabs-outline-border` | color | `border` |  |
| `tabs-outline-hover` | color | `secondary` |  |
| `tabs-outline-selected-border` | color | `primary` |  |
| `tabs-outline-selected-foreground` | color | `primary` |  |
| `tabs-close-radius` | length | `radius-sm` | 6 |
| `tabs-close-hover` | color | `button-ghost-hover` |  |
| `tabs-list-overflow` | number | `0` | 0 |
<!-- /tokens -->

- `selected` is the trigger's form, so it goes where a variant goes (`tabs-trigger-selected-border`), as Checkbox's
  `checkbox-checked-border`; `tabs-trigger-hover-foreground` follows Button's `button-outline-hover-foreground`.
- The `line` variant uses the same trigger tokens and ignores the selected fill, edge and shadow; a theme that wants a
  filled line tab writes `class` on its triggers.
- `tabs-trigger-radius` is drawn between 0 and half the trigger's height.
- `tabs-enclosed-selected` is the selected folder tab's fill, as `tabs-line-selected` is a `line` column's; the edge
  shares `tabs-enclosed-border` with the list's line, so the two meet as one line.
- `tabs-close-hover` follows `button-ghost-hover`: the "×" lights as a ghost icon button does.
- `tabs-outline-selected-border` and `tabs-outline-selected-foreground` take `primary`, as `metric`'s selected tokens
  do: the two variants whose selection is in the primary color. `tabs-outline-radius` is 9999, drawn at half the
  trigger's height (`badge-radius`'s pill).

Other tokens it reads: `spacing`, `text-control-*`, `font-weight-semibold`, `icon-size-*`, `font-weight-medium`, `border-width`, `ring-width`,
`opacity-disabled`, `touch-target`, `shadow`, `duration`.

## Examples

```tsx
import { signal } from "nsh";
import { Card, CardContent, Tabs, TabsContent, TabsList, TabsTrigger } from "nsh-longbridge";

const tab = signal("account");

<Tabs value={tab()} onChange={({ value }) => tab.set(value)} class="w-[400px]">
  <TabsList accessibilityLabel="Settings">
    <TabsTrigger value="account">Account</TabsTrigger>
    <TabsTrigger value="password">Password</TabsTrigger>
    <TabsTrigger value="billing" disabled>Billing</TabsTrigger>
  </TabsList>
  <TabsContent value="account">
    <Card><CardContent>{/* account form */}</CardContent></Card>
  </TabsContent>
  <TabsContent value="password">
    <Card><CardContent>{/* password form */}</CardContent></Card>
  </TabsContent>
</Tabs>

// Underlined, uncontrolled, small, with icons.
<Tabs defaultValue="overview">
  <TabsList variant="line" size="sm" accessibilityLabel="Views">
    <TabsTrigger value="overview" icon="layout-dashboard">Overview</TabsTrigger>
    <TabsTrigger value="activity" icon="activity">Activity</TabsTrigger>
  </TabsList>
  <TabsContent value="overview">{/* … */}</TabsContent>
  <TabsContent value="activity">{/* … */}</TabsContent>
</Tabs>

// Outlined pills, the tabs that do not fit in a "More" menu.
<Tabs defaultValue="all">
  <TabsList variant="outline" overflow="menu" accessibilityLabel="Kinds" class="w-full">
    <TabsTrigger value="all" textValue="All">All</TabsTrigger>
    <TabsTrigger value="documents" textValue="Documents">Documents</TabsTrigger>
    <TabsTrigger value="images" textValue="Images">Images</TabsTrigger>
  </TabsList>
</Tabs>

// Folder tabs the user closes.
<Tabs value={file()} onChange={({ value }) => file.set(value)}>
  <TabsList variant="enclosed" accessibilityLabel="Open files" class="w-full">
    {files().map((f) => (
      <TabsTrigger value={f.id} onClose={() => closeFile(f.id)}>
        {f.name}
        <TabsClose accessibilityLabel={`Close ${f.name}`} />
      </TabsTrigger>
    ))}
  </TabsList>
  {files().map((f) => <TabsContent value={f.id} class="border border-t-0">{/* … */}</TabsContent>)}
</Tabs>

// Vertical.
<Tabs defaultValue="general" orientation="vertical">
  <TabsList accessibilityLabel="Preferences">
    <TabsTrigger value="general">General</TabsTrigger>
    <TabsTrigger value="appearance">Appearance</TabsTrigger>
  </TabsList>
  <TabsContent value="general">{/* … */}</TabsContent>
  <TabsContent value="appearance">{/* … */}</TabsContent>
</Tabs>
```

```tsx
// Each tab shows a label above its count.
const queue = signal("pending");
<Tabs value={queue()} onChange={(e) => queue.set(e.value)}>
  <TabsList variant="metric" accessibilityLabel="Queues">
    <TabsTrigger value="pending" count="128"><Text>Pending</Text></TabsTrigger>
    <TabsTrigger value="today" count="56"><Text>Resolved today</Text></TabsTrigger>
    <TabsTrigger value="overdue" count="3"><Text>Overdue</Text></TabsTrigger>
  </TabsList>
</Tabs>
```

The icons named here are lucide names the library adds to `IconName` as needed.

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{tabs, tabs_content, tabs_list, tabs_trigger, Size, TabsVariant};

let tab = signal(SharedString::from("account"));

tabs()
    .value(move || Some(tab.get()))
    .on_change(move |value: &SharedString| tab.set(value.clone()))
    .child(
        tabs_list()
            .variant(TabsVariant::Line)
            .size(Size::Sm)
            .accessibility_label("Settings")
            .child(tabs_trigger().value("account").child("Account"))
            .child(tabs_trigger().value("password").child("Password")),
    )
    .child(tabs_content().value("account").child(account_form()))
    .child(tabs_content().value("password").child(password_form()))
```

## NSH gaps

1. **`nsh/base`'s indicator is styled through a class and a `Style` only.** The library's look given as its
   `indicatorStyle` would win over the app's `indicatorClass`, and a `Style` takes no token bindings the way an
   element's builder does. Workaround: the list draws its own indicator with `View::follow`, the native placement and
   spring `nsh/base`'s uses (Decisions 2).
2. **No link between a tab and its panel** (the web's `aria-controls` / `aria-labelledby`): NSH has no labelledby
   between elements (Input's G1). Workaround: the panel's own `accessibilityLabel` when needed.
3. **String children** (Button's G0, fixed in NSH 0.7.2).
4. **No hit slop on a tab.** `nsh/base`'s `Tab` takes no `hitSlop`, and a component's element takes none from its
   parent, so a trigger on a touch screen is hit within its own bounds (33 tall in a 40 list at `md`), not the
   vertical (44 − list height) / 2 Input has. A `hitSlop` prop on `Tab` would add it.
5. **No content minimum for flex items** (CSS's `min-width: auto`). In a browser a `flex-1` trigger never shrinks below
   its label, so a list as wide as its content gives each label at least its padding. In NSH a trigger growing from 0
   could get less than its label (a long one lost most of its padding). Workaround: triggers grow from their content
   (`flex: 1 1 auto`): in a list as wide as its content each label has `tabs-trigger-padding-x` on both sides; in a
   wider list they share the extra room equally, where a browser makes them nearer to equal widths.
6. **Automatic activation only** (`nsh/base`'s design). `nsh/base`'s `Tabs` reports a press for the tab the arrows
   move the focus to, as it documents and as the platforms' tab controls do by default; it has no manual mode, where
   the arrows move the focus and Space or Return selects, and nsh adds no activation mode now. So the arrows across
   five tabs select each, and `TabsContent`, which makes its panel anew on each change (Decisions 4), makes and drops
   a panel per tab on the way: what was typed in one is lost, a panel that loads starts loading. A panel that is
   costly to make or holds unsaved input keeps its state in the app.
7. **No Home or End with `role="radiogroup"`** (Accessibility): the list is `nsh/base`'s `RadioGroup` then, whose keys
   are the arrows only ([RadioGroup](radio-group.md)'s NSH gaps 7).
8. **A focus the app (or `nsh/base`'s roving) moves does not scroll into view on every platform.** macOS scrolls a
   stop that takes the focus into view; the web focuses it without scrolling (`preventScroll`), and the headless
   engine scrolls only for Tab. So an arrow reaching a tab out of a scroll view's sight left it there. Workaround:
   a trigger that takes the focus asks the scroll views around it to reveal it (`ElementRef::reveal`, nearest on
   both axes, so a tab in sight stays where it is).
9. **The tree's order of elements is a hidden API.** A list with a "More" menu keeps its tabs in the row's order,
   not the order they are made in (a tab behind a condition is made later), with `nsh_core::element::watch_order`:
   public but `#[doc(hidden)]`, which `nsh/base`'s menus and roving focus use. Nothing documented gives that order,
   so it may change without notice: check it when the nsh the library builds against moves, and ask nsh to make it
   public.
10. **Font weight is read once** (Button's G2): `tabs-trigger-font-weight` and `tabs-trigger-selected-font-weight`
    are read when a trigger is made (the selected one switches between the two as the selection moves); a `setTheme`
    that changes them applies once the trigger is made again.

## Decisions

1. **The value lives in this library's `Tabs`** (controlled or not), with `TabsContent` panels; `nsh/base`
   keeps tabs stateless and its `Tab` / `Tabs` are used for the keys and accessibility only.
2. **The selected look is one indicator that travels between the tabs**, not a look drawn on each trigger: a
   selection that slides from the old tab to the new one (gpui-kit's spring-moving segment) reads as one control,
   where a fill fading out on one tab and in on another looks abrupt. It is a view of this library's, not
   `nsh/base`'s indicator, so its tokens stay bound (gap 1); it follows the selected trigger natively, with no
   layout event or JS per frame.
3. **`line` is supported**: `nsh/base`'s tabs need nothing more for it.
4. **No `forceMount`**: inactive panels are released.

5. **The list is as long as its triggers through `w-fit` / `h-fit`, not `align-self: flex-start`**: an `align-self` of
   its own would override the cross-axis alignment of a row it sits in (a toolbar), putting it at the top instead of
   the middle (as `Badge`'s decision 3).
6. **A vertical `line` list fills the selected trigger instead of drawing a bar along its edge.** A row of section
   tabs is underlined, as most apps do; a column of them reads as a sidebar's section list, which apps mark with the
   row's own fill. An edge bar breaks the trigger's rounded shape and adds a second edge to a column that already
   aligns on its text (gpui-kit's Design Guides, interaction states).
7. **Radio roles are the list's `role`, not another component.** A segmented list that filters what is below it
   looks like tabs and is a single choice for screen readers. Drawing it with `RadioGroup` would mean drawing the
   segmented look and its travelling indicator a second time; `role="radiogroup"` keeps one look on two roles. It
   is NSH's `role` prop (`AccessibilityRole | null`, as `nsh/base`'s `Button` takes it), on the element that takes
   the role, the list, not an enum of the library's (api-design.md R2): the triggers' role follows from the list's
   (`radio` in a radio group, `tab` otherwise) and the panels lose theirs. The list is `nsh/base`'s `Tabs` or
   `RadioGroup`, so a role that is neither is not taken.
8. **`TabsTrigger.hitSlop` is `nsh/base`'s `number | Partial<Edges>`, 0 by default, with no `null`**, unlike
   `Button.hitSlop` (`… | null`). A button's `null` means something of its own: the automatic 44-point press area on
   touch screens. A trigger has no automatic area: a list's triggers touch, and areas past their bounds would take
   each other's presses. So "not given" means none, which `0` says, and the prop takes `nsh/base`'s `Tab` type as it is
   (api-design.md, A1 and D4).
9. **`enclosed` for folder tabs.** A tab joined to its panel is a common form (Chakra's `enclosed`, Mantine's `outline`,
   Ant Design's `card`) that shadcn does not have, so the name is taken from that vocabulary (api-design.md A3, A4):
   `enclosed` says what is drawn (the tab enclosed by the panel's edge), where `folder` names a metaphor. It is a
   `TabsVariant` value, not a prop of its own, since it replaces the list's look as `line` does.
10. **Closing is the trigger's `onClose` and a `TabsClose` part, not a `closable` prop.** NSH cannot tell a component
    whether an event is listened to, so something must say a tab is closable; the part does, by being there (as an
    `InputGroupAddon` makes its group a column), and it is the "×" the pointer needs anyway, placed and styled by the
    app (api-design.md L4: parts composed as children). The event is on the trigger, where the value is known, and is
    named for what the user asked (E1). Delete and Backspace close the focused tab, as WAI-ARIA's tabs pattern
    says; the "×" is no Tab stop, so the list stays one stop. Whether a closed tab's neighbor is selected is the
    app's: it owns the list of tabs and the value. The keyboard focus follows that choice: only the selected tab is a
    stop of the list (`nsh/base`'s roving focus), so a closed focused tab hands the focus to the tab the app selects
    rather than to a neighbor of the library's choosing.
11. **`TabsClose.hitSlop` is the trigger's type, 0 by default.** The "×" is as large as the tab's icon (16 at `md`),
    under the 24-point minimum target (WCAG 2.5.8) with a pointer and the 44 of a touch screen. Widening its box with a
    class (a negative margin and padding) widens the hover fill drawn on it, so the press area is its own prop, as
    React Native's `Pressable` and `nsh/base`'s `Button` and `Tab` take one (shadcn/ui widens a small target with
    an `after:` area for the same reason). It is not automatic: the "×" sits in its trigger, and every point of its
    slop is taken from the presses that select the tab, which only the app can weigh. `0` says "none", as in
    Decisions 8.
12. **A panel is a stop of Tab, with its ring inside, over its content.** WAI-ARIA's tabs pattern makes a panel
    focusable when nothing in it is, and a library cannot tell what an app's panel holds, so every panel is a stop, as
    the web's common tab components make it (`tabIndex=0`). Its ring is not the conventions' ring outside the edge: a
    panel fills its container (a card, a scroll view), which clips past it, and sits under an `enclosed` tab, which
    a ring outside would cross. Nor the panel's own `ring-inset`: an inset ring is drawn under the children, so a
    panel filled by a card showed it only at the card's corners (seen on the web). So a view over the content, the
    panel's last child, draws it, from the panel's `focus-visible` state (`group-focus-visible:`). The colors are the
    semantic `ring` and `ring-opacity` (as a `Dialog`'s "×" takes them), with no `tabs-content-*` token: no theme has
    asked for a panel's own; a part for the ring would be new API, not added until one is needed.
13. **A held tab shows its press by its text, not a sink.** A tab selects on release (`nsh/base`'s press), so the
    moment between press and release needs a look of its own, or a touch screen shows nothing. The text takes the
    hover's color (no new token); the press scale of buttons is not used, since the selected look is the list's
    indicator behind the tab, which would not sink with it.
14. **The middle button closes a closable tab** (desktops), as browsers' and editors' tab strips do. It is the same
    `onClose` (E5: one act, one event), heard on release over the tab; a tab with no `TabsClose` ignores it.
15. **`metric` is a variant, and its figure the trigger's `count`.** A tab list of figures to compare (a support
    queue's "Pending", "Resolved today", "Overdue", each with its number) selects one view as any tab list does, so
    it is a `TabsVariant` value, as `enclosed` is, not a component of its own: it keeps the keyboard, the panels and
    the indicator's travel. The figure is a prop rather than a child, so that the trigger can place it (under the label
    in `metric`, after it elsewhere) and color it with the selection; it is a string, the app's own formatting
    ("1.2k", "$3,400"). `count` serves the other variants too ("Open 12" on a segmented list).
16. **Tabs that do not fit can go to a "More" menu** (`overflow`, `tabs-list-overflow`). The default keeps today's row,
    which the app scrolls; a host whose platform's tab strips collect the rest in a menu sets the token, and a screen
    that must look one way says so with the prop (api-design.md D6, a screen's choice). The menu lists the tabs by
    `textValue`, since NSH's children cannot be read as text or shown twice. The selected tab stays in the row, so the
    list's indicator always has a tab to mark.
17. **`outline` for framed pill tabs.** A row of tabs each in its own pill frame, the selected one's frame and text in
    the primary color, is gpui-kit's outline tab bar; shadcn has no such tab look, so the name is that vocabulary's,
    and the word shadcn gives a control drawn by its edge (Button's `variant="outline"`; api-design.md A3). It is a
    `TabsVariant` value, as `enclosed` and `metric` are. The selected frame is the list's indicator, which travels to
    the selected tab (Decisions 2), not an edge drawn on each trigger. Its padding is per size, unlike the other
    variants' one `tabs-trigger-padding-x`: a pill's round ends eat into a fixed padding as it grows. Its list has no
    padding, as `enclosed`'s and `metric`'s: `tabs-list-padding` is the band of track around a segment, and an
    `outline` list draws no track, so the band would only make its pills shorter than the other controls of the same
    size (gpui-kit's small outline tab is as tall as its small input).
