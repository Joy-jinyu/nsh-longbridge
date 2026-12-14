# FilterChip

Status: implemented (P3).

A filter of a list, a table or a board, drawn as a compact pill. It names the filter ("Status ⌄"). Once applied, it
shows the value on a neutral fill ("Status: **Approved**") and offers a button that clears it. A row of them, beside a
search field, is a list's filter bar. It opens nothing itself: it is the `trigger` of the app's
[Popover](popover.md) or [DropdownMenu](dropdown-menu.md), which holds the choices (a list, checkboxes, a date range).

## Usage

- The filters of a list or a table, each its own chip in a row above it: status, owner, created date, amount. The app
  shows the choices in the chip's popover and passes back the value in words.
- Search terms: filter chip, filter pill, filter button, filter bar, facet, query chip, token filter.

## When not to use

| Need | Use instead |
|---|---|
| An option on or off, with no value to pick (Only mine, Unread) | [Toggle](toggle.md) `variant="outline"` |
| One of a few views of a page (All, Open, Closed) | [Tabs](tabs.md), [ToggleGroup](toggle-group.md) |
| A value in a form, submitted with it | [Select](select.md), [Combobox](combobox.md), [DatePicker](date-picker.md) |
| A status mark that is not pressed | [Badge](badge.md) |
| An entered keyword with an "×" | A `Button` `size="xs"` with the icon at its end |

## Built on

`nsh/base` has no filter chip. A chip is a row of two of `nsh/base`'s `Button`s in one pill: the chip itself (the label,
the value and a chevron) and the clear button (an "×"), apart so that clearing does not open the popup, and so that
each is one control for screen readers and the keyboard. What `nsh/base`'s `Button` provides, not rewritten:

| Provided by `nsh/base` | |
|---|---|
| Presses | A tap, a click, Space or Return, a screen reader's activation |
| Disabled | No presses |
| Accessibility | The `button` role, `accessibilityLabel`, "has a popup" and "expanded" in a trigger slot |
| Hit area | `hitSlop` |

This library adds the pill and its look (tokens), `size`, the label and value parts, the clear button and its
`onClear`, and the trigger behavior that a library `Button` has in an overlay's `trigger` slot: a press opens or
closes the overlay, and the chip is lit while the overlay is open (`foundation::trigger`).

Both buttons have a fixed button role. The overlay supplies `expanded` and `hasPopup`, and the chip computes
`hitSlop` from the control height. The chip has no busy or selected state. Feedback uses classes, and only
the completed press is reported. The label, value and trailing icon supply the buttons' children.

## API

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `label` | `label` | `string` | `""` | The filter's name: "Status", "Created" |
| `valueText` | `value_text` | `string \| null` | — | The filter's value in words ("Approved", "3 selected", "Last 30 days"). Given: applied, shown after the label on the applied look; left out: not applied |
| `cleanable` | `cleanable` | `boolean` | `true` | An applied chip has a clear button (`onClear`) in its chevron's place |
| `size` | `size` | `Size` | `"md"` | Height, type, icons and padding together |
| `disabled` | `disabled` | `boolean` | `false` | No presses, no hover, at `opacity-disabled` |
| `accessibilityLabel` | `accessibility_label` | `string` | label and value | What screen readers say for the main button (R1) |
| `clearButtonAccessibilityLabel` | `clear_button_accessibility_label` | `string \| null` | translated "Clear" | The clear button's name, such as "Clear status" (A1, R3) |
| `class` / `style` | `class` / `style` | | | The root (the pill), merged last |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | The `label` part |
| `valueClass` / `valueStyle` | `value_class` / `value_style` | | | The `value` part |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | string / Style | — | The trailing icon (P2, P4) |
| `clearButtonClass` / `clearButtonStyle` | `clear_button_class` / `clear_button_style` | string / Style | — | The clear button (P2, P4) |

`valueText` is words, not a value: the filter's value is the app's, in its own types (a status, a date range), and
only the app knows how to say it ("3 selected", "Mar 1 – 31"). It is named after ARIA's `aria-valuetext`, the
words for a value. It is not `value`, which C1 pairs with `onChange`.

`cleanable` is `nsh/base`'s name for a combobox's clear button (A1), `true` by default as a part's visibility (D3).

### Events

| TSX | Rust | When |
|---|---|---|
| `onPress(e)` | `FilterChipEvent::Press(PressEvent)`; `.on_press(move \|e: &PressEvent\| ..)` | The main button was pressed, with [Button](button.md)'s `PressEvent`. In an overlay's `trigger` slot the press also opens or closes the overlay |
| `onClear` | `FilterChipEvent::Clear`; `.on_clear(..)` | The clear button was pressed: the app clears the filter and leaves out `valueText` |

The open state is the overlay's (`open` / `onOpenChange` on the `Popover` or `DropdownMenu`). The chip has none of
its own.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The pill: a row with the edge, the fill and the focus ring | `class` / `style` |
| `label` | The filter's name | `labelClass` / `labelStyle` |
| `value` | The value, while applied | `valueClass` / `valueStyle` |
| `icon` | The chevron or cross | `iconClass` / `iconStyle` |
| `clearButton` | The separate clear action | `clearButtonClass` / `clearButtonStyle` |

The chevron and cross use `filter-chip-icon-foreground`. An applied, cleanable chip keeps the clear button
in the tab order. Only its icon changes on hover or focus. Clearing from the keyboard returns focus to the
main button.

## Variants and sizes

No variants: a chip is applied or not, a state the app gives through `valueText`.

| | Not applied | Applied |
|---|---|---|
| Fill | `filter-chip` (`background`) | `filter-chip-applied` (`muted`): neutral, not the primary color, so a row of applied filters stays quiet |
| Edge | `border-width` × `filter-chip-border` (`input`) | `filter-chip-applied-border` (`input`) |
| Text | The label, `filter-chip-foreground` (`muted-foreground`) | The label, a ":" and the value in `filter-chip-value-foreground` (`foreground`), `font-weight-medium` |
| End | A chevron | A chevron; the clear button in its place under the pointer or while focused, and always on touch screens |

The look in classes: `inline-flex h-8 items-center gap-1 rounded-md border border-input bg-background px-2.5 text-sm
text-muted-foreground`; applied `bg-muted`. The padding is counted from the outer edge (the border takes its width off
it).

### Sizes

| `size` | Height (pointer / touch) | Padding | Text | Icons |
|---|---|---|---|---|
| `xs` | 24 / 32 | `filter-chip-padding-x-xs` (6) | `text-control-xs` | `icon-size-xs` |
| `sm` | 28 / 36 | `filter-chip-padding-x-sm` (8) | `text-control-sm` | `icon-size-sm` |
| `md` | 32 / 40 | `filter-chip-padding-x-md` (10) | `text-control-md` | `icon-size-md` |
| `lg` | 36 / 48 | `filter-chip-padding-x-lg` (12) | `text-control-lg` | `icon-size-lg` |

The chip fits its content by default. The label keeps its width. A long value is cut with an ellipsis at the chip's width, which is at most its parent's.

## States

| State | Look | Behavior |
|---|---|---|
| hover (pointer) | `filter-chip-hover` (`muted` at 50 %); an applied chip shows its clear button | — |
| open (its overlay) | `filter-chip-hover`, until the overlay closes | Announced as expanded |
| applied (`valueText`) | Variants and sizes | The value is read with the label |
| focus-visible | A `ring-width` ring of `filter-chip-ring` around the pill and its edge in `filter-chip-border-focus`, while either button has the keyboard focus; an applied chip shows its clear button while that button has the focus | Two Tab stops while applied and cleanable: the chip, then its clear button |
| disabled | `opacity-disabled`, no hover, no clear button | No presses |

Each button sinks while held, the main one by `scale-active` and the clear one by `scale-active-sm`.
Colors transition over `duration`. Reduced motion turns off both effects.

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| Height | `control-height-*` | `control-height-touch-*` |
| Hit area | The box | Vertical hit slop up to `touch-target` (44) on each button so their targets stay separate |
| Clear button | Under the pointer or focused | Always, while applied |

## Accessibility

- **The chip** is a button named by its label and value ("Status: Approved"), or by `accessibilityLabel`. In a
  trigger slot it also says that it opens a popup, and whether the popup is expanded.
- **The clear button** is named by `clearButtonAccessibilityLabel` or the translated "Clear".
- The chevron is decorative.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:filter-chip -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `filter-chip-radius` | length | `radius-md` | 8 |
| `filter-chip-height-xs` | length | `pointer_touch(control-height-xs, control-height-touch-xs)` | 24 (touch 32) |
| `filter-chip-height-sm` | length | `pointer_touch(control-height-sm, control-height-touch-sm)` | 28 (touch 36) |
| `filter-chip-height-md` | length | `pointer_touch(control-height-md, control-height-touch-md)` | 32 (touch 40) |
| `filter-chip-height-lg` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `filter-chip-padding-x-xs` | length | `spacing × 1.5` | 6 |
| `filter-chip-padding-x-sm` | length | `spacing × 2` | 8 |
| `filter-chip-padding-x-md` | length | `spacing × 2.5` | 10 |
| `filter-chip-padding-x-lg` | length | `spacing × 3` | 12 |
| `filter-chip-gap` | length | `spacing` | 4 |
| `filter-chip` | color | `background` |  |
| `filter-chip-border` | color | `input` |  |
| `filter-chip-foreground` | color | `muted-foreground` |  |
| `filter-chip-hover` | color | `muted × 50%` |  |
| `filter-chip-applied` | color | `muted` |  |
| `filter-chip-applied-border` | color | `input` |  |
| `filter-chip-value-foreground` | color | `foreground` |  |
| `filter-chip-icon-foreground` | color | `muted-foreground` |  |
| `filter-chip-border-focus` | color | `ring` |  |
| `filter-chip-ring` | color | `ring × ring-opacity` |  |
<!-- /tokens -->

- `applied` takes the variant's place in the names (`filter-chip-applied`), as `toggle-pressed` does: it is the chip's
  state, not an interaction state. It is not `active`, which names the pressed-down state.
- Other tokens it reads: `icon-size-*`, `text-control-*`, `font-weight-medium`, `border-width`, `ring-width`,
  `opacity-disabled`, `touch-target`, `scale-active`, `scale-active-sm`, `duration`.

## Examples

```tsx
import { DropdownMenu, DropdownMenuItem, FilterChip, Popover } from "nsh-longbridge";

<View class="flex-row flex-wrap gap-2">
  <Popover align="start" trigger={<FilterChip label="Status" valueText={label(status)} onClear={() => setStatus(null)} />}>
    {/* a list of statuses */}
  </Popover>
  <DropdownMenu trigger={<FilterChip label="Owner" />}>
    <DropdownMenuItem onSelect={() => setOwner("me")}>Me</DropdownMenuItem>
  </DropdownMenu>
</View>;
```

```rust
use nsh_longbridge::*;

popover()
    .align(Align::Start)
    .trigger(
        filter_chip()
            .label("Status")
            .value_text(move || status.get().map(|s| SharedString::from(s.label())))
            .on_clear(move || status.set(None)),
    )
    .child(status_list());
```

## NSH gaps

- **No `:focus-visible` within**: the pill draws the ring while either button has the focus, a press's focus included,
  where `nsh/base` gives a pressed button the focus.

## Decisions

1. **Two buttons in a pill, not a button with a clear icon inside.** A button inside a button is one control for
   screen readers and the keyboard, so the inner one cannot be reached. Two siblings are two controls, and clearing
   does not open the popup.
2. **The chip opens nothing.** The choices vary (one of a list, several, a date range, a number range), and the
   library has a component for each. The chip is a trigger for any overlay, as a `Button` is.
3. **The applied look is neutral** (`muted`, not `primary`): applied filters are many in a dense list, and a row of
   colored chips competes with the data. A theme gives it color through `filter-chip-applied`.
4. **"Clear filters" for several chips, and "More filters", are the app's**: a `Button` `variant="link"` at the row's
   end, and a chip whose popover holds the rest.
