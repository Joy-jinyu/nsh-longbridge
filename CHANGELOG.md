# Changelog

Changes to the public API, newest first. Within `0.1.x` the API only grows ([docs/api-design.md](docs/api-design.md),
"Versions"); a breaking change is listed here with its migration, and in that document's "Exceptions".

## Unreleased

### Stepper: indicator edges

A step's indicator can have an edge, for design systems that outline the current step (a ring with its number) or the
upcoming ones rather than fill them: `stepper-indicator-border`, `stepper-current-indicator-border` and
`stepper-done-indicator-border` (transparent), `stepper-indicator-border-width` (`border-width`) and
`stepper-current-indicator-border-width` (the former's). The edge is inside the indicator's size. Additive; the
components look the same.

### Tables: the header's edge has its own token

`table-head-border`, the line under a `Table`'s or a `DataTable`'s column titles, for design systems whose header line
is stronger than the lines between rows. It defaults to `table-border`, so the components look the same. Additive.

### Tabs: a segmented track's edge, a line list's baseline and gap

Three `Tabs` tokens, for design systems whose segmented control has an edge and whose underlined tabs stand on a line:
`tabs-list-border` (the `default` list's edge, drawn inside it as an inset ring), `tabs-line-border` (a `line` list's
line along its panel side, the underline over it) and `tabs-line-gap` (the space between a `line` list's triggers,
`spacing` as before). Additive; both colors default to transparent, so the components look the same.

### Small and large controls' text is 14 and 16

The controls' four text sizes now follow the steps most desktop and web design systems give their controls, 12 / 14 /
14 / 16: `text-control-xs/sm/md/lg` = `text-control` − 2 / ± 0 / ± 0 / + 2. They were − 2 / − 1 / ± 0 / ± 0 (12 / 13 /
14 / 14), so a large control's text was no larger than a medium one's. No token is added, renamed or removed; their
defaults change, and with them the look (docs/api-design.md, V4):

- `size="sm"`: text 13 → 14, on a line of 20 (was 18). The extra small and medium sizes keep 12 and 14.
- `size="lg"`: text 14 → 16, on a line of 24 (was 20).
- Every control that takes the size's text changes with it: buttons and a `ButtonGroup`'s text, toggles, tabs,
  pagination, fields (`Input`, `Textarea`, `Select`, `Combobox`, `NumberInput`, `TimeField`, `DatePicker`,
  `InputGroup`), menu and command rows, table rows, a `SelectionBar`, calendar days, tree rows, and the labels of
  checkboxes, radios and switches. On touch screens, fields and menu rows keep their own 14 / 16, so only their
  pointer sizes change. A `Stepper`'s description (`text-control-sm`) is 14, as its label, and a `DatePicker`'s presets
  (the small size's text) are 14.
- Heights and icons do not change. To keep the previous text, a theme sets
  `"text-control-sm": "calc(var(--text-control) - 1px)"` and `"text-control-lg": "calc(var(--text-control))"`.

### Text tiers have line heights; new tiers `text-xl` to `text-3xl`, `text-2xs`, `text-body` and `text-article`

Each text tier has its line height as a token, named as Tailwind 4 names it: `text-xs--line-height` to
`text-lg--line-height`, Tailwind's (16, 20, 24, 28), derived from the tier's size. New tiers: Tailwind's `text-xl`
(20 / 28), `text-2xl` (24 / 32) and `text-3xl` (30 / 36); `text-2xs` (10 / 14), below Tailwind's scale; and two roles,
`text-body` (body text: `text-sm` and its line height by default) and `text-article` (the body of a long read:
`text-base`, line height 28). Rust: `theme::semantic::TEXT_2XS`, `TEXT_XL`, `TEXT_2XL`, `TEXT_3XL`, `TEXT_BODY`,
`TEXT_ARTICLE` and a `*_LINE_HEIGHT` for each tier. Additive; the components look the same
([docs/tokens.md](docs/tokens.md), "Text tiers").

### NSH 0.9

The library requires NSH 0.9 (`nsh-core = "0.9"`, `nsh-base = "0.9"`). Install it in an app built with a 0.9 CLI; an app
on NSH 0.8 keeps an earlier commit of this crate. The NSH behavior the entries below credit to the release after 0.8.0
is in 0.9.0, so every app that installs the library now has it. NSH 0.9.0 still refuses two kinds of entry of
`themes/default.json`: the weights (`font-weight-*`, read as font families) and the tokens written with `min()` or
`max()` (`radius-xs`, `scale-active-sm`, `kbd-tooltip-radius`); the next 0.9.x reads both (nsh#5169, nsh#5167), and
until then this repository builds against nsh at that commit (`[patch.crates-io]`). The components look the same either
way: what NSH does not read, they derive. One change of the public API comes with it: the controls' type tokens are
renamed (below).

### Breaking: the controls' type tokens are `text-control`

NSH reads a theme file's `font-*` name as a font family, so the number tokens `font-size` and `font-size-xs` to
`font-size-lg` could never be set in a theme file, nor named by a `calc()` in one; and NSH 0.9, which reads `calc()`,
refuses a theme file that names them (`setTheme` throws, `nsh build` warns). They move to Tailwind 4's type namespace,
`--text-*`, beside the body text's `text-xs` to `text-lg`, with no alias for the old names. This is an exception to "the
API only grows" within `0.1.x` ([docs/api-design.md](docs/api-design.md), V1 and "Exceptions").

| Before | After |
|---|---|
| `font-size` (the seed, 14) | `text-control` |
| `font-size-xs`, `-sm`, `-md`, `-lg` | `text-control-xs`, `-sm`, `-md`, `-lg` |
| Rust `theme::seeds::FONT_SIZE` | `theme::seeds::TEXT_CONTROL` |
| Rust `theme::semantic::FONT_SIZE_XS` … `FONT_SIZE_LG` | `theme::semantic::TEXT_CONTROL_XS` … `TEXT_CONTROL_LG` |

The tokens that derive from them keep their names (`icon-size-*`, `badge-font-size`, `input-font-size-md`), and so
do the weights (`font-weight-medium`, `font-weight-semibold`, read as numbers as in Tailwind 4).

Migration:

- **A theme file** (`nsh.json`'s `"theme"`, a file passed to `setTheme`) copied from `themes/default.json` or a
  preset: rename the keys and the `var()`s that name them, or copy the file again. This turns the previous
  `themes/default.json` into the new one:

  ```sh
  perl -pi -e 's/"font-size(-xs|-sm|-md|-lg)?"/"text-control$1"/g; s/--font-size(-xs|-sm|-md|-lg)?(?![\w-])/--text-control$1/g' theme.json
  ```

- **TSX**: a `ThemeScope`'s `tokens` and a `setTheme` theme name the new tokens: `tokens={{ "text-control":
  "13px" }}`. A Tailwind class can name them too, now that the theme file has them: `text-(length:--text-control-sm)`.
- **Rust**: rename the constants above, and the names passed to `set_tokens` and `provide_theme_scope`.

### Web apps link only the components they import

On the web, an app's runtime links only the components the app imports, and those used only by code loaded with
`import()` come with that code: an app that renders one `Button` no longer ships every component. Native builds, and
apps whose root is Rust, link every component as before. It needs the NSH release after 0.8.0 to link only the
components an app imports: that release splits a UI set by the components it registers. With 0.8.0 the library still
works, linked whole. The public API does not change.

### TSX's `setTranslator` works on NSH 0.9

On NSH 0.9 a TSX app's `setTranslator` threw (`no reactive runtime: signals are used on the engine thread`) wherever it
was called: while a component ran, in an effect, a listener or a timer. The words are a signal, and NSH 0.9 runs a
plain module function in the JS call, where no signal is reached. It now runs with the UI, as `dismissToast` does, and
asks `translate` for every key in the next JS turn: the words change once it has answered, and of several calls the
last one wins. The public API does not change.

### Tab leaves a menu in one press, and Escape passes a tooltip by

Two behavior changes of `nsh/base`'s, in the NSH release after 0.8.0; the public API does not change:

- `DropdownMenu`, `ContextMenu`: Tab and Shift+Tab in an open menu close every level, as before, and in the same
  press move the focus on to the stop after the trigger (before it, on Shift+Tab), as WAI-ARIA's menu button does
  (nsh#4015). The focus used to stop on the trigger, so leaving took a second Tab. `onCloseAutoFocus` is still heard
  first, and a `focus()` there still wins ([dropdown-menu.md](docs/components/dropdown-menu.md), Decisions 17).
- `Tooltip`: a shown tooltip binds no key (nsh#4163), so Escape does what it does without one on the first press
  (clears a field, closes a popup, `SelectionBar`'s `onClear`), and the tooltip stays. `onOpenChange` no longer
  reports `"cancel"` ([tooltip.md](docs/components/tooltip.md), Decisions 6).

### NSH 0.8

The library requires NSH 0.8 (`nsh-core = "0.8"`, `nsh-base = "0.8"`). Install it in an app built with a 0.8 CLI; an
app on NSH 0.7 keeps an earlier commit of this crate. The public API does not change.

### Breaking: Delete and Backspace no longer clear a `DatePicker`

`nsh/base`'s `DatePicker` now clears the value with Delete or Backspace on its closed trigger only when it is
`cleanable`, as its clear button does, so a required date is no longer one stray key from empty. The library's
`DatePicker` does not take `cleanable` yet (it comes with a clear button and its look), so these keys clear nothing,
with or without `confirm`, and `onChange` no longer reports `null` for them (on the default path with the nsh release
after 0.8.0, which has the change; with `confirm` at once). An exception to "the API only grows"
within `0.1.x`, approved by the maintainer ([docs/api-design.md](docs/api-design.md), "Exceptions";
[date-picker.md](docs/components/date-picker.md), NSH gaps 16).

Migration: an app that relied on Backspace to clear a date gives the user a control of its own until `cleanable`
lands, such as a button beside the field that sets `value` to `null`:

```tsx
<DatePicker value={due()} onChange={({ value }) => setDue(value)} />
<Button variant="ghost" iconOnly icon="x" accessibilityLabel="Clear date" onPress={() => setDue(null)} />
```

### Breaking: press events carry a `PressEvent`

Every press event of the library passes the press, as NSH's elements pass theirs to `onPress`: `onPress(e)` with
`{ position, pagePosition, modifiers, clickCount, pointerType }`. `clickCount` is 0 when no pointer made the press
(Enter or Space while focused, an assistive technology's activation); `pointerType` is `"mouse"`, `"pen"` or
`"touch"`, `null` without a pointer. This is an exception to "the API only grows" within `0.1.x`
([docs/api-design.md](docs/api-design.md), E4, E5 and "Exceptions").

Changed: `Button`, `AlertDialogAction`, `AlertDialogCancel`, `DialogClose` (`ButtonEvent::Press`),
`SelectionBarAction` (`SelectionBarActionEvent::Press`) and `InputGroupButton` (`InputGroupButtonEvent::Press`) now
have `Press(PressEvent)`.

Migration:

- **TSX**: nothing to change; `onPress={() => save()}` still type-checks, and `onPress={(e) => …}` reads the press.
- **Rust**: a listener takes the event.

  ```rust
  // Before
  button().on_press(move || save())
  // After
  button().on_press(move |_: &_| save())
  // Reading the press: a menu opened from the keyboard takes the focus.
  button().on_press(move |e: &PressEvent| open_menu(e.pointer_type.is_none()))
  ```

  `move |_| ..` does not compile (the argument must be a reference to be general over its lifetime): write
  `move |_: &_| ..`. A function passed as the listener (`.on_press(save)`) becomes a closure that calls it.
  NSH's prelude also exports a `PressEvent` (its elements' own); with both `use nsh_core::prelude::*` and
  `use nsh_longbridge::*`, name this one `nsh_longbridge::PressEvent` or rename it on import.
- A Rust `match` on `ButtonEvent::Press`, `SelectionBarActionEvent::Press` or `InputGroupButtonEvent::Press` binds
  the payload: `ButtonEvent::Press(e)` (or `Press(_)`).

### Added

- `Accordion`, `AccordionItem`, `AccordionTrigger`, `AccordionPanel` (new): stacked sections that each expand and
  collapse under a title, on `nsh/base`'s `Accordion` (its part names). `value` (the open items' values, controlled
  only, as `nsh/base`'s) with `onChange({ value })`, `multiple`, `disabled`; `AccordionItem`'s `value` and `disabled`;
  `AccordionTrigger`'s `class` / `style` (the pressable row), `testID` and `accessibilityLabel` (forwarded to it),
  `labelClass` / `labelStyle`, `iconClass` / `iconStyle` (the chevron); `AccordionPanel`'s `class` / `style` (the
  content's box). A heading of level 3 around each trigger, a chevron that turns as its item opens, a divider between
  items, the content's height springing open and shut (none with reduced motion). Tokens `accordion-border`,
  `accordion-trigger-padding-y`, `accordion-trigger-radius`, `accordion-trigger-font-size`, `accordion-trigger-ring`,
  `accordion-trigger-icon-foreground`, `accordion-panel-font-size`, `accordion-panel-padding-bottom`,
  `accordion-duration`, `accordion-animate`.
- `Breadcrumb`, `BreadcrumbList`, `BreadcrumbItem`, `BreadcrumbLink`, `BreadcrumbPage`, `BreadcrumbSeparator`,
  `BreadcrumbEllipsis` (new): where the current page sits in the app's hierarchy, a `navigation` landmark around a
  wrapping row of links to its ancestors. `BreadcrumbLink` is `nsh/base`'s `Link` (`href`, `onOpen({ href })`,
  `onPress(e)` with a `PressEvent`, `hitSlop`, automatic on touch screens when left out); `BreadcrumbPage` the current
  page (`current="page"`, no press); the separator a chevron by default or its children; the ellipsis stands for levels
  left out, inside a `Button` in a `DropdownMenu`'s trigger to open a menu of them. `Breadcrumb`'s `accessibilityLabel`
  ("Breadcrumb", label `breadcrumb`); tokens `breadcrumb-foreground`, `breadcrumb-link-hover-foreground`,
  `breadcrumb-link-ring`, `breadcrumb-link-border-focus`, `breadcrumb-page-foreground`, `breadcrumb-font-size`,
  `breadcrumb-gap`, `breadcrumb-item-gap`.
- `ButtonGroup`, `ButtonGroupSeparator`, `ButtonGroupText` (new): buttons, a split button (a `Button` and a
  `DropdownMenu` whose trigger is a `Button`), an `Input` and a `Select` joined into one row or column
  (`orientation`: `"horizontal"` | `"vertical"`), with shared outer corners and one line between items; the root is a
  `group` named by `accessibilityLabel`, and each item keeps its own Tab stop. `ButtonGroupSeparator` draws a line
  between filled buttons, across the group; `ButtonGroupText` (`size`, `labelClass` / `labelStyle`) puts words in a
  box joined to its neighbors. Tokens `button-group-text`, `button-group-text-foreground`, `button-group-separator`.
  `Button`, `Input`, `Select` and `DropdownMenu` join a group they are in; outside one nothing changes.
- `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` (new): an empty state (an
  empty list, a search with no results, a first-run page, a missing permission), a media, a title, a description and
  actions centered in the room it fills. `EmptyMedia`'s `variant` (`EmptyMediaVariant`): `default` places its content
  as it is, `icon` draws an icon in a tinted square; it is hidden from screen readers, and `EmptyTitle` is a heading.
  `class="border"` draws a dashed box. Tokens `empty-border`, `empty-description-foreground`, `empty-media`,
  `empty-media-foreground`, `empty-radius`, `empty-padding`, `empty-gap`, `empty-header-gap`, `empty-content-gap`,
  `empty-max-width`, `empty-media-size`, `empty-media-icon-size`, `empty-title-font-size`,
  `empty-description-font-size`.
- `HoverCard` (new): a preview of what a mention, a name or a link points at, shown in a card next to it while the
  pointer rests on it, on `nsh/base`'s `HoverCard`: `trigger` (a slot), `open` / `defaultOpen`, `openDelay` (600) /
  `closeDelay` (300), `placement`, `align`, `class` / `style` (the card); `onOpenChange({ open, reason })`, `onOpen`,
  `onClose`, `onPosition({ placement, bounds, available })`. The keyboard focus opens nothing; on touch screens a press
  on the trigger opens and closes it. The card is the popup surface (`popover-*`, `popover-padding`); token
  `hover-card-width`.
- `NumberInput` (new): a number typed into a field or stepped with buttons and keys (a quantity, a price, a size), on
  `nsh/base`'s `NumberInput` (`value` / `defaultValue`, `min`, `max`, `step`, `readonly`, `placeholder`,
  `controlsRight`, the `prefix` and `suffix` slots, `onChange({ value })`, `onSubmit({ value })`, `onFocus`,
  `onBlur`, the ref's `focus()`), in the field look with Input's `size` and `invalid`; a minus and a plus at its
  ends, or with `controlsRight` a column of chevrons after the number. It joins a `Field`, and a `Label`'s `htmlFor`
  takes its `NumberInputRef`. Parts `input`, `decrementButton`, `incrementButton`, `controls`; token
  `number-input-icon-foreground`; icon `chevron-up`.
- `ResizablePanelGroup` and `ResizablePanel`: panels side by side or stacked that the user resizes by dragging the
  line between them, on `nsh/base`'s resizable panels; nested groups, a grip on each line (`handleThumb`), the line
  marked while dragged, sizes reported when a drag ends (`onResize`) to pass back as `preferredSize`; the
  `resizable-*` tokens.
- `ScrollArea` (new): a region that scrolls its content, `orientation` `"vertical"` (default), `"horizontal"` or
  `"both"`, over a core scroll view with `nsh/base`'s `Scrollbar` over each edge that scrolls. On the desktops its
  thin, round bars in the theme's colors replace the platform's indicator; touch screens and terminals keep their own.
  `mode` (`nsh/base`'s `ScrollbarMode`, re-exported; `"scrolling"` by default), parts `scrollbarClass` /
  `scrollbarStyle` and `thumbClass` / `thumbStyle`. Its bars read a new `scrollbar-*` token family
  (`foundation::scrollbar`), for the library's scroll bars to share: `scrollbar`, `scrollbar-width`,
  `scrollbar-padding`, `scrollbar-thumb`, `scrollbar-thumb-hover`, `scrollbar-thumb-radius`.
- `Stepper` and `StepperItem` (Rust `stepper()`, `stepper_item()`): the steps of a flow and where the user is in
  it. `Stepper` takes `step` (the current step, from 1, controlled), `orientation` (`Axis`, `"horizontal"` by
  default) and `selectable` (done steps take a press that reports `onChange({ step })`); `StepperItem` takes `step`,
  `icon` (`IconName`), `description`, `invalid` and the `indicator`, `label` and `description` parts. Done steps are
  checked, the current one filled and announced as the current step (`aria-current="step"`), an `invalid` one
  crossed; a line joins each step to the next. Labels `step-of` ("Step {step} of {count}") and `step-of-completed`;
  the `stepper-*` tokens.
- `TimeField` (new): a time of day typed or stepped a segment at a time (hours, minutes, with `precision="second"`
  seconds, on a 12-hour clock AM / PM) in an `Input`'s field look, on `nsh/base`'s `TimeField`. `value` /
  `defaultValue` / `onChange({ value })` (`"HH:MM"` or `"HH:MM:SS"`, 24-hour), `min`, `max`, `precision`,
  `hourCycle` (the user's when left out, as `DatePicker`'s), `size`, `disabled` and `invalid` (or'ed with a `Field`'s),
  `accessibilityLabel` ("Time" by default), `accessibilityDescribedBy` (on the native field, over a `Field`'s), parts
  `segment` and `separator`, their looks classes the app's classes override; tokens `time-field-segment-focus` and
  `time-field-segment-focus-foreground`. `DatePicker`'s time row is drawn by the same code (the same look, now
  overridable by `timeFieldClass` and `segmentClass` too), and its `date-picker-segment-focus` tokens now derive from
  these (the same values).
- `Tree` (new): items that hold items (a project's files, a settings sidebar, an outline) on `nsh/base`'s `Tree`:
  `items` of `TreeItem` (`nsh/base`'s, re-exported with `TreeEntry`), `expanded` / `defaultExpanded` /
  `onExpandedChange({ expanded })`, `selected` / `defaultSelected` / `onSelectedChange({ selected })`, `onExpand`,
  `onCollapse` and `onAction({ id })`, `disabled`, `empty`, `accessibilityLabel`, the ref's `focus()` and
  `revealItem(id)`, `listClass` / `listStyle` and `itemClass` / `itemStyle`, all as `nsh/base`'s; the library adds
  `size` (rows as tall as the controls), `guides` (indentation guides, on by default) and `renderItem` (a row's
  content after its chevron: an icon and a label). Each folder's chevron turns as it expands; the selected row takes
  the menu rows' highlight. Tokens `tree-item-height-xs` … `-lg`, `tree-item-padding-x`, `tree-item-gap`,
  `tree-item-radius`, `tree-item-hover`, `tree-item-selected`, `tree-item-selected-foreground`,
  `tree-item-chevron-foreground`, `tree-item-ring`, `tree-guide`. Icons `folder` and `file`.
- `Dialog` and `AlertDialog`: `pressPosition` (`Point | null`, `null` by default), where in the window a pointer
  pressed what opens a dialog the app opens with `open` (a menu item, a button outside the trigger slot, a command
  palette's row): its press's `pagePosition`. A centered panel grows out of it and back into it, as one its trigger's
  press opens (`dialog-from-press`); `null`, the default, keeps the zoom in place, for openings no pointer made. The
  trigger's own openings do not use it.
- `DropdownMenu`, `ContextMenu` and `Popover`: `onCloseAutoFocus` (`CloseAutoFocus`), Radix's name: the keyboard focus
  in the popup goes back as it closes (Escape or back, a choice, the app closing it; not after a press outside), to
  the trigger unless the app moves it elsewhere there with a ref's `focus()`: a list whose rows take no focus, a
  trigger the choice disabled. An item that removes its menu (a deleted row) gives the focus in its `onSelect`.
- `Tooltip`: tokens for the bubble's edge and shadow, `tooltip-border` (`border`), `tooltip-border-width` (0) and
  `tooltip-shadow` (0, a shadow tier as `popover-shadow`'s). The defaults keep the inverted bubble as it was. A theme
  drawing tooltips light (in the `popover` colors) sets them, so every bubble gets an edge, those the library shows
  itself (in a `SelectionBar`) too; a `class="border"` on each tooltip did not reach those. A `Slider`'s value bubble,
  drawn in the tooltip's colors, follows them through `slider-bubble-border`, `slider-bubble-border-width` and
  `slider-bubble-shadow`; `kbd-tooltip-radius` takes the edge off, to stay concentric.
- `DatePicker`: label `done` ("Done"), the button under the time that closes a date and time picker on desktops
  (without `confirm`); `footerClass` / `footerStyle` reach its footer too.
- Tokens `scale-active` (0.97) and `scale-active-sm` (derived from it, 0.9, kept between 0.8 and 1): how far a control
  sinks while pressed, read by `Button`, `Toggle` (and `ToggleGroup`'s items), `InputGroupButton` and `Pagination`
  (`scale-active`), and by the small controls `Checkbox`, `RadioGroup`, `TabsClose`, the close button of `Dialog` and
  `Sheet`, and the field buttons of `Select` and `Combobox` with a chip's remove button (`scale-active-sm`; `-sm` is
  not `size="sm"`). `scale-active: 1` turns every sink off, for a design system whose controls do not move when
  pressed (a held `Switch`'s thumb still stretches: its own motion, not a sink); it was fixed in code, and a part an
  app cannot reach with `active:scale-100` (a checkbox's box) always sank. `foundation::press::press_by` draws a sink
  from a token; `press` and the `BUTTON_SCALE` / `SMALL_SCALE` constants stay as they were.
- `Shimmer` (Rust `shimmer()`): shimmering text for a wait its words name ("Thinking…"), a highlight sweeping
  across them; its words are one string child. Tokens `shimmer-foreground`, `shimmer-highlight-foreground`,
  `shimmer-highlight-width`, `shimmer-duration` and `shimmer-animate`.
- `DataTable`: `cellRangeSelectable` (`nsh/base`'s, passed through): with `cellSelectable`, a drag or a Shift press
  selects a rectangle of cells, reported and set as `selection.range` in the app's columns; the library draws it
  (`selectionFill`, `selectionOutline`, `rowHeaderHighlighted`). `DataTableCellRange` and `DataTableCellPosition`
  (`nsh/base`'s) at the crate root.
- `Input`: `submitBehavior` (`"blurAndSubmit"`, the default and the behavior until now, or `"submit"`): whether Return
  keeps the focus in the field after `onSubmit`, as `Textarea`'s and `nsh/base`'s.
- `PressEvent` and `PointerType` (`"mouse" | "pen" | "touch"`), at the crate root.
- `Toggle`: `onPress(e)`, after each `onChange({ pressed })`; `onFocus`, `onBlur`.
- `TabsTrigger`: `onPress(e)` (also for the selected tab; not when the arrows reach it), `onFocus`, `onBlur`,
  `hitSlop`; its events are `TabsTriggerEvent`.
- `Button` (and `AlertDialogAction`): `selected`, `expanded`, `role`, `hitSlop`; with `AlertDialogCancel` and
  `DialogClose`, `onFocus` and `onBlur`.
- `DropdownMenuItem`: `role`.
- `Button`: `hasPopup`; with it, `expanded` is announced to screen readers (a button that opens the app's own menu
  or popover), passed to `nsh/base`'s `Button`.
- `DropdownMenuItem`, `DropdownMenuCheckboxItem`, `DropdownMenuRadioItem`, `DropdownMenuSubTrigger` (in a
  `DropdownMenu` or a `ContextMenu`): `description`, a line under the label, with its part `descriptionClass` /
  `descriptionStyle`; tokens `menu-item-description-foreground`, `menu-item-description-focus-foreground` (its
  color while the row is highlighted: `menu-item-focus-foreground`, which reads on the highlight's fill) and
  `menu-item-description-font-size`.
- `Dialog`: `toasts` (default `true`); `false` keeps the toasts below it, for a dialog whose content sits where the
  stack is (a command palette at the window's top).
- `ToasterOutlet` (Rust `toaster_outlet()`): placed in a modal of the app's own, the toasts show above it while it is
  open, as they do above the library's dialogs.
- `Toaster`: `renderIcon` (Rust `render_icon`), the app's icon for each kind of toast, given a `ToastIcon`
  (`{ kind }`); the loading spinner stays the library's.
- `toast()` options: `accessibilityLabel` (what screen readers read instead of the title and description), `testID`,
  `actionTestID`, `cancelTestID`, `closeTestID`; the Rust builder's `.accessibility_label(..)`, `.test_id(..)`,
  `.action_test_id(..)`, `.cancel_test_id(..)`, `.close_test_id(..)`.
- `Button`: `expandable`; with it, `expanded` is announced to screen readers without a popup (a button that shows
  content in place: a collapsible section's trigger, a "Show more"), and the button keeps its rest look while
  expanded.
- `Input` and `Textarea`: `onCaretMove(e)` with `InputCaretEvent` (`{ bounds, pageBounds }`), the host field's
  `onCaretMove`, to place what opens at the caret.
- `Select`: `variant` (`InputVariant`), `"unstyled"` for a trigger whose frame something else draws.
- Token `progress-animate` (1): 0 stills an indeterminate `Progress`, so a `ThemeScope` stills the bars of a part of
  the screen nobody can see.
- `InputGroup`: `variant` (`InputVariant`), `"unstyled"` for a group whose frame something else draws (a floating
  search bar): no frame and no padding at its edges; the addons, their buttons and the behavior stay.
- Token `kbd-button-opacity` (0.15): how much of a `Button`'s text color a `Kbd` inside it takes as its fill.
- `TabsList`: `variant="enclosed"`, folder tabs on a line along the panels, the selected one joined to its panel;
  tokens `tabs-enclosed-selected` and `tabs-enclosed-border`.
- `TabsClose` (Rust `tabs_close()`), the "×" of a closable tab, and `TabsTrigger`'s `onClose` (`TabsTriggerEvent::Close`):
  a tab with a `TabsClose` closes from it, and from Delete or Backspace while focused, and says so to screen readers;
  label `close-tab-hint` ("Press Delete to close"); tokens `tabs-close-radius` and `tabs-close-hover`.
- `foundation::popup::aligned_origin(s, side, align)`: the scale origin of a popup on `side` of its trigger, lined up
  with it as `align` says (`origin` is its centered case).
- `Toaster`: `offset` (`ToastOffset`: `{ top?, right?, bottom?, left? }`, points), the stack's distance from each window
  edge inside the safe area, as Sonner's object form; a side left out keeps `toast-offset`. Reactive.
- `TabsClose`: `hitSlop` (`number | Partial<Edges>`, 0 by default), how far outside the "×" presses still close its
  tab, as `TabsTrigger`'s: a 24-point or 44-point target without a larger look.
- `FieldError`: `role` (`AccessibilityRole | null`, `"alert"` when left out, the behavior until now), which also sets
  how screen readers hear the error as it shows, as ARIA's implied live regions do: `"summary"` (ARIA's `status`)
  once the user is idle; `"none"` not by itself, read only with its control, for an app that announces errors itself.
  Its `accessibilityLabel` (a host prop) is what screen readers hear in place of its text, announced and read with the
  control.
- `Toaster`: `onDismiss` (`ToasterEvent::Dismiss`, payload `ToastDismiss { id, action }`: a button, the "×", a swipe
  or `dismissToast`) and `onAutoClose` (`ToasterEvent::AutoClose`, payload `ToastAutoClose { id }`: the time ran out),
  emitted when a toast's exit starts, before `toast()` resolves; Sonner's names.
- `Dialog`: `autoFocus` (default `true`, the behavior until now), `nsh/base`'s: `false` opens it with no control
  focused until Tab moves the focus in, for a confirmation that content the user does not control can open.
- `AlertDialog`: `autoFocus` (default `true`: the focus on Cancel as it opens, the behavior until now), as
  `Dialog`'s: `false` opens it with no control focused, not even Cancel, until Tab moves the focus in.
- `Select`: `triggerTestID`, the id UI tests find the trigger (the `combobox`) by, and `searchTestID` (`nsh/base`'s),
  the search field's; `Combobox`: `inputTestID` (`nsh/base`'s), its text input's. `testID` stays on the root.
- `Alert`, `AlertTitle`, `AlertDescription`, `AlertAction` (new): a notice in the page, with `variant`
  (`AlertVariant`: `"default"`, `"destructive"`), `icon` (`IconName`), `role` (`"alert"` by default) and the `icon`
  part (`iconClass` / `iconStyle`); the `alert-*` tokens.
- `Command` (Rust `command()`), a command palette on `nsh/base`'s `Command`: a search bar over `items`
  (`CommandItem`, `nsh/base`'s: `{ id, label, keywords?, group?, shortcut?, disabled?, checked? }`) in groups,
  filtered as the user types, the menu's rows with the matched part, the shortcut and a check; `onSelect({ id })`,
  `onHighlightChange({ highlighted })`, `onQueryChange({ query })`, `onCancel`; a `CommandRef` with `focus()`,
  `highlight(id)`, `matchedCount()`. `CommandDialog` (Rust `command_dialog()`), a `Command` in a `Dialog` at the
  window's top that closes on a choice (`closeOnSelect`). Label `command-palette` ("Command palette"); tokens
  `command-icon-foreground`, `command-empty-foreground`, `command-list-max-height`, `command-search-padding-y`,
  `command-dialog-search-padding-y`, `command-shadow`.

### Changed

- `Button` and `InputGroupButton` with `iconOnly` and no `icon`: their element children are the square's icon, so an
  app with its own icon set (or a design's own glyph) gets the icon-only form. They used to be hidden, which left an
  empty square. With `icon` the children stay hidden, as before; string children are never shown in the square.
- `Toaster`: on the desktops, every toast's time stands still while the `Toaster`'s window does not have the keyboard
  focus (`window_state().focused` is false: another window or app in front), as Radix's and Base UI's toast viewports
  pause on `window` `blur`. A toast in a visible window that is not in front used to time out unread.
- A `Kbd` inside a `Button` takes the button's colors, as one in a `Tooltip` takes the tooltip's: the button's text
  color (following its hover and press), and that color at `kbd-button-opacity` as its fill. It kept the muted cap,
  which read as a disabled hint on a filled button.
- A menu row (`DropdownMenuItem`, its checkbox and radio items, `DropdownMenuSubTrigger`; `ContextMenu`'s too) is
  as tall as its content, at least `menu-item-height-<size>`, as Radix's: what is taller than a line (an avatar, a
  block of several lines) makes the row taller, with the same space above and below. It used to be cut to the
  size's height. A row taking a whole block (an account card) sets its own padding to 0.
- A menu row's children are placed in their order, as Radix's: an element before the label (an icon of the app's own
  set, a logo) is the row's leading part, as large as it is and in the leading icon's color, as `icon`'s. It used to
  take the room left and push the label to the row's end. What follows the label sits at the end, as before.
- `DropdownMenu` and `Popover` zoom in from where they line up with their trigger (`align`), as Radix's do: from the
  start or end corner of the edge facing the trigger when aligned to the trigger's start or end (mirrored in a
  right-to-left layout), from the middle of that edge when centered. They zoomed from the middle of that edge
  whatever their alignment, so a wide menu aligned to a small button seemed to grow from beside it. A
  `DropdownMenu` is aligned to its trigger's start by default; a `Popover` is centered by default and looks as
  before.

### Fixed

- `dismissToast()` from TSX closes the toast, from an event handler, an effect or a timer. It threw ("no reactive
  runtime: signals are used on the engine thread, while components run") wherever it was called, and the toast
  stayed: it ran in the JS call, where the toasts' state cannot be reached. It now runs with the UI's next update, in
  order with what the app did before it (a `toast()` called just before it in the same handler shows first, so it is
  closed too); its signature is unchanged (`void`).
- `Button` in an overlay's `trigger` slot (`DropdownMenu`, `Popover`, `Dialog`, `DatePicker`) wrapped in a view of the
  app's (a badge over it): screen readers announce the button as opening a popup, expanded while it is open. The
  state was given only to the slot's element, the wrapping view, which has no role, so the button said neither.
- `toast()`: a toast changed in place by `id` (a loading toast becoming its result) is read by screen readers with
  its new words. It stayed mounted, and its new title and description were never announced.
- `Toaster`: taken down by the app while one of the library's dialogs (or a `ToasterOutlet`) draws its stack, it no
  longer panics ("a signal read or written after its owner was disposed"); the stack goes with it, and a `Toaster`
  made again draws the queued toasts in the dialog.
- `DropdownMenuRadioGroup` (in a `DropdownMenu` or a `ContextMenu`): `onChange({ value })` is reported each time an item is
  chosen, the checked one too, as Radix's `onValueChange`. It was reported only for an item other than the checked
  one, so an app could not act on the current value chosen again.
- `DropdownMenu` and `ContextMenu`: an item whose `onSelect` removes the menu (signing out from an account menu) no
  longer panics as its rows are taken down.
- `Toaster` and `ToasterOutlet`: a modal holding two outlets (one of the library's dialogs with a `ToasterOutlet` in
  it) no longer panics as it opens or closes. Each outlet took the stack over in turn within the same update, and the
  stack made for the first was rendered after it was taken down.
- `DropdownMenuLabel` (in a `DropdownMenu` or a `ContextMenu`) is a `header` for screen readers, named by its text,
  as `Select`'s group headers are, so they can move from group to group by it. It was plain text. It is still not an
  item: not focusable, passed over by the keys and typeahead.
- `TabsTrigger`: a list of triggers taken down whole (a closable strip whose tabs an `each` makes inside the
  `TabsList`, in a panel the user hides) no longer panics. The list's state went first, and each trigger's cleanup
  still read it.

### Removed before any release

These were added in this unreleased cycle and never shipped (the library has had no release yet), so taking them
out breaks no released API. They served one app's look rather than a general need; a theme, `class` / `style` or a
`ThemeScope` covers the same ground.

- Tokens: `button-font-size-<size>`, `toggle-font-size-<size>`, `tabs-trigger-font-size-<size>`,
  `checkbox-label-font-size-<size>`, `switch-label-font-size-<size>`, `radio-group-item-label-font-size-<size>`;
  `button-<variant>-shadow` and `button-<variant>-shadow-hover` (`button-outline-shadow` stays); `button-press-scale`,
  `toggle-press-scale`, `checkbox-press-scale`, `radio-group-item-press-scale`. Controls read `font-size-<size>`
  again and sink by the fixed 0.97 / 0.9.
- Tokens: `input-radius-xs` / `-sm` / `-md` / `-lg` and `textarea-radius`. Every field's corners are `input-radius`
  again. `Input` and `Textarea` keep `variant="unstyled"`.
- `DropdownMenu`: `indicatorPlacement` and the `MenuIndicatorPlacement` type; `contentStartingClass`,
  `contentStartingStyle`, `contentEndingClass`, `contentEndingStyle`. `Popover`: `startingClass`, `startingStyle`,
  `endingClass`, `endingStyle`. `DropdownMenuSub` keeps `contentClass` / `contentStyle`; checkbox and radio items
  keep `icon`.
- `Toaster`: `renderContent` and the `ToastEntry` type. `ToastOptions`: `pressAction`, `data`. `ToastButton`:
  `shortcut`. The Rust builder's `.press_action(..)`, `.data(..)`, `.action_shortcut(..)`, `.cancel_shortcut(..)` and
  `toaster().render_content(..)`. Tokens `toast-hover`, `toast-shortcut-opacity`. `DialogContent` keeps `placement`
  (`"center"`, `"top"`, `"fullScreen"`).
