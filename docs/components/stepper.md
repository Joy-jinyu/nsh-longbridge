# Stepper

Status: implemented (P3, under review). The steps of a flow and where the user is in it: each step a numbered circle
(or an icon) with a label and an optional description, done steps checked, the current one filled, the ones to come
muted, a step with an error marked; a line joins each step to the next, in a row or a column. With `selectable`,
the steps already done can be pressed to go back to them.

## Usage

- A flow in a few steps on one page or in a dialog: a sign-up, a checkout, an import, a setup wizard. The app shows
  the current step's content below (or beside) the stepper and moves `step` with its own Back / Next buttons.
- A progress summary that is read rather than used: an order's shipping stages, a review's stages.
- Search terms: stepper, steps, wizard, progress steps, step indicator, multi-step form, checkout steps, timeline of
  steps.

## When not to use

| Need | Use instead |
|---|---|
| Switching between views the user may visit in any order | [Tabs](tabs.md) |
| The pages of a long list | [Pagination](pagination.md) |
| How much of a task is done, as a share | [Progress](progress.md) |
| A history of events with dates (an activity feed) | A list of the app's own |
| Moving between pages of the app (a breadcrumb) | Links in a row |

## Built on

`nsh/base` has no counterpart: no stepper, wizard or steps component. So there are no `nsh/base` props, events,
parts or slots to compare (S3). The names follow NSH's rules (A2) and the names steppers commonly have: `Stepper` and
`StepperItem`, the current step `step` reported by `onChange({ step })` as `Pagination`'s `page`, `orientation` an
`Axis` as `Tabs`' and `Separator`'s. This library composes `view`s, `text`s and its own icons; a step that can be
pressed is a plain pressable view with the `button` role, as `nsh/base`'s `Pagination` draws its pages.

```
Stepper (horizontal)   ( ✓ ) Account ──── ( 2 ) Shipping ──── ( 3 ) Payment
                             Your details        Where to          How to pay

Stepper (vertical)     ( ✓ ) Account
                         │   Your details
                         │
                       ( 2 ) Shipping
                         │   Where to
                         │
                       ( 3 ) Payment
```

What this library adds: the steps' states from `step` (done before it, current at it, upcoming after it) and
`invalid`, the indicator (number, icon, check, cross), the connectors and their colors, pressing a done step,
the current step's semantics for screen readers.

### Implementation

- **`Stepper`** provides its `step`, `orientation`, `selectable` and its `onChange` to its items in context, and a
  register of their `step`s: each `StepperItem` adds its `step` as it is made and takes it back in its cleanup (as
  `AlertAction` registers with its `Alert`). The highest registered step is the last one, which draws no connector,
  and the count screen readers hear ("Step 2 of 3"). NSH's `last:` variant is the node's own place, and
  its `group-*` variants carry no place, so a connector inside an item cannot hide itself by the item's place.
- **A step's state** is computed, not given: `done` while its `step` is below the stepper's, `current` at it,
  `upcoming` above it; `invalid` (the item's prop) draws the error look over any of them. A `step` past the last
  item's shows every step done (the flow is complete).
- **`orientation` changes in place**: the item and its connector take each orientation's layout from one style
  binding, so a stepper turns to a column without making its steps again (the focus stays where it is).
- **`StepperItem`** is a view holding the trigger (the indicator and the text: label, description) and the connector.
  Horizontal: a row, the trigger at its content's width and the connector growing (`flex: 1 1 0`) between it and the
  next step, centered on the indicator, `stepper-gap` from the text and from the next indicator; the last item takes
  its content's width. Vertical: a column, `stepper-item-gap` below each item but the last, the connector placed
  absolutely under the indicator's center from `stepper-gap` / 2 below it to `stepper-gap` / 2 above the next one, so
  it runs beside the description and through the gap. Its inset is taken from the start edge: `left`, or `right` in a
  right-to-left layout (NSH's `left` and `right` are physical).
- **Pressing.** With `selectable`, a done step and the current one are buttons: a Tab stop each, Return and Space
  pressing them (the core's press of a focusable view). A press of a done step reports `onChange({ step })`, an
  `invalid` one too (going back to fix it); a press of the current one reports nothing (as `Pagination`'s current
  page). The hover fill and the press's sink follow the report: a done step, `invalid` or not, shows both; the current
  one neither. Upcoming steps are never buttons. The current
  step stays a button so the keyboard focus a press brought to a done step stays on it once the app makes it current.

## API

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `Stepper` | `<Stepper>` | `stepper()` | The props below, `children`, `class`, `style` | The row (or column) of steps |
| `StepperItem` | `<StepperItem>` | `stepper_item()` | The props below, `children`, `class`, `style` | One step: its indicator, label, description and the connector to the next |

### `Stepper`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `step` | `step` | `number` | — | The current step, from 1 (controlled: the app sets it, in its Next / Back buttons and in `onChange`). The steps below it are done; one past the last step shows every step done |
| `orientation` | `orientation` | `"horizontal"` \| `"vertical"` (`Axis`) | `"horizontal"` | The steps in a row, or in a column (a narrow window, a side panel, steps with long descriptions). It may change while shown: a stepper turns to a column in a narrow window |
| `selectable` | `selectable` | `boolean` | `false` | The done steps can be pressed (and focused) to go back to them, reported by `onChange`; the current step is focusable too, the upcoming ones never. Left out, no step takes a press or the focus |
| `children` | `.child(..)` | `StepperItem`s | — | The steps, in their order |
| `class` / `style` | `class` / `style` | | | The root: as wide as its parent (`w-full`, a class the app's `class` goes over) |

`accessibilityLabel` and the other host props reach the root (R1): name the flow ("Checkout steps").

### `Stepper`'s events

| TSX | Rust (`StepperEvent`) | Payload | When |
|---|---|---|---|
| `onChange` | `Change(u32)` | `{ step }` | The user pressed a done step of a `selectable` stepper: the step to go back to, which the app makes `step` (or not, to refuse it). Never for the current or an upcoming step, never for the app's own `step` changes (E6) |

### `StepperItem`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `step` | `step` | `number` | — | Its number: the steps of a stepper are 1 to n, each once, in order. Shown in its indicator and compared with the stepper's `step`; the highest is the count screen readers hear and the last step |
| `icon` | `icon` | `IconName \| null` | — | An icon in place of its number while it is current or upcoming (the library's names: `"user"`, `"settings"`, …); a done step shows a check and an `invalid` one a cross either way |
| `description` | `description` | `string \| null` | — | A line under its label (what the step asks, a summary of what was entered) |
| `invalid` | `invalid` | `boolean` | `false` | The step has an error (the app's checks of its fields failed): a cross in the destructive color, announced as invalid |
| `indicatorClass` / `indicatorStyle` | `indicator_class` / `indicator_style` | `string` / `StyleProp<ViewStyle>` | — | The `indicator` part: the circle with the number or the icon |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | `string` / `StyleProp<TextStyle>` | — | The `label` part: the text a string child is in |
| `descriptionClass` / `descriptionStyle` | `description_class` / `description_style` | `string` / `StyleProp<TextStyle>` | — | The `description` part |
| `children` | `.child(..)` | string, elements | — | Its label: a string (or a `Text`) in the `label` part; any other element placed as it is |
| `class` / `style` | `class` / `style` | | | The root: the trigger and the connector |

No events of its own: a press is the stepper's `onChange`. No ref. With NSH 0.7.0, write a string child inside
`<Text>` (`Button`'s G0).

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | `StepperItem`'s view: the trigger and the connector | `class` / `style` |
| `indicator` | The circle: the number, the icon, the check or the cross | `indicatorClass` / `indicatorStyle` |
| `label` | The text a string child is in | `labelClass` / `labelStyle` |
| `description` | The text of `description` | `descriptionClass` / `descriptionStyle` |

The connector has no part of its own: its color and width are tokens (`stepper-connector`, `stepper-done-connector`,
`stepper-connector-width`), which a `ThemeScope` sets for one stepper.

## Variants and sizes

No variants and one size: the indicator is `stepper-indicator-size` (24), its number `text-control-xs` (12), its
icon `icon-size-sm` (14); the label `text-control-md` (14), medium; the description `text-control-sm` (14). A
denser or larger stepper sets `stepper-indicator-size` and the type in a `ThemeScope`.

### Look

| State | Indicator | Content | Connector after it |
|---|---|---|---|
| upcoming | `stepper-indicator` (`muted`), edge `stepper-indicator-border` (transparent) | Its number (or `icon`) in `stepper-indicator-foreground` (`muted-foreground`) | `stepper-connector` (`border`) |
| current | `stepper-current-indicator` (`primary`), edge `stepper-current-indicator-border` (transparent), `stepper-current-indicator-border-width` thick | Its number (or `icon`) in `stepper-current-indicator-foreground` (`primary-foreground`) | `stepper-connector` |
| done | `stepper-done-indicator` (`primary`), edge `stepper-done-indicator-border` (transparent) | `check` in `stepper-done-indicator-foreground` (`primary-foreground`) | `stepper-done-connector` (`primary`) |
| `invalid` | `stepper-indicator-invalid` (`destructive`), its edge the same | `x` in `stepper-indicator-invalid-foreground` (`destructive-foreground`) | As its position says |

| Part | Layout |
|---|---|
| Root | Horizontal: a row, `items-start`, `w-full` (a class). Vertical: a column |
| Item | Horizontal: a row; every item but the last grows (`flex: 1 1 auto`) so the connectors share the room left. Vertical: a column, `relative`, `stepper-item-gap` (24) below it but the last |
| Trigger | A row, `items-start`, `stepper-gap` (8) between the indicator and the text; corners half the indicator's size (a pill around the circle, for the focus ring) |
| Indicator | A circle `stepper-indicator-size` (24) across, its edge inside that size, `stepper-indicator-border-width` (`border-width`) thick (the current step's `stepper-current-indicator-border-width`) (`rounded-full`, a class, so `indicatorClass="rounded-md"` makes it a rounded square), its content centered, `font-weight-medium`, tabular figures |
| Text | A column; padded at its top so the label's first line is centered on the indicator ((24 − 20) / 2 = 2) |
| `label` | `text-control-md` (14) on its line height (20), `font-weight-medium`, `stepper-label-foreground` (`foreground`); not wrapped |
| `description` | `text-control-sm` (14) on its line height (20), `stepper-description-foreground` (`muted-foreground`) |
| Connector | `stepper-connector-width` (2) thick, rounded. Horizontal: it grows between the text and the next indicator, `stepper-gap` from each, at the indicator's middle height. Vertical: under the indicator's center, from `stepper-gap` / 2 below it to `stepper-gap` / 2 above the next indicator |

## States

| State | Look | Behavior |
|---|---|---|
| upcoming, current, done, `invalid` | Look above | — |
| hover (a done step of a `selectable` stepper, pointer) | The indicator's fill turns `stepper-done-indicator-hover` (`stepper-done-indicator` at 90%); an `invalid` one's `stepper-indicator-invalid` at 90%. The current step, which reports no press, has no hover | Cursor: the arrow (a button, not a link) |
| active (pressed; the same done steps) | The trigger sinks to `scale-active` (0.97; none with reduced motion) | — |
| focus-visible | A `ring-width` ring of `stepper-ring` around the trigger (a pill around the circle and the text) | Keyboard focus only; on touch screens no ring (the platforms' habit), screen readers' own focus |

Colors transition over `duration`, none with reduced motion. No `disabled`: a step that must not be revisited is one
the app does not take in `onChange`, or a stepper that is not `selectable`.

## Pointer and touch

| | Desktops and desktop browsers | Phones and tablets |
|---|---|---|
| Indicator | 24 | 24 |
| Hit area | The trigger | The trigger, with a hit slop up to `touch-target` (44), short of the next step's: in a row its sides reach at most `stepper-gap` (half the room around a line), in a column its top and bottom at most half of `stepper-item-gap` |
| Focus | Ring | None drawn |

A horizontal stepper of more than three or four steps with labels does not fit a phone's width: use `orientation="vertical"` there (Examples).

## Accessibility

- The root is a `group`, named by the app's `accessibilityLabel` ("Checkout steps").
- Each step is one element (its indicator hidden; its label and description read as its name), described as "Step 2
  of 3" (`step-of`, `{step}` and `{count}` replaced), a done one as "Step 1 of 3, completed" (`step-of-completed`).
  The count is the highest `step`: with steps numbered 1 to n, as `step` asks, the number of steps; with a gap in the
  numbers (1, 2, 4), a step's number still never exceeds it ("Step 4 of 4").
- The current step has `current: "step"` (ARIA's `aria-current="step"`): screen readers say "current step".
- An `invalid` step is announced invalid (`aria-invalid`).
- With `selectable`, done steps and the current one are `button`s; the upcoming ones have no role and take no focus.
- The library's words are translated with `setTranslator` / `labels::set_translator` (`step-of`,
  `step-of-completed`).

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:stepper -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `stepper-indicator-size` | length | `spacing × 6` | 24 |
| `stepper-indicator` | color | `muted` |  |
| `stepper-indicator-border` | color | `transparent` |  |
| `stepper-indicator-border-width` | length | `border-width` | 1 |
| `stepper-indicator-foreground` | color | `muted-foreground` |  |
| `stepper-current-indicator` | color | `primary` |  |
| `stepper-current-indicator-border` | color | `transparent` |  |
| `stepper-current-indicator-border-width` | length | `stepper-indicator-border-width` | 1 |
| `stepper-current-indicator-foreground` | color | `primary-foreground` |  |
| `stepper-done-indicator` | color | `stepper-current-indicator` |  |
| `stepper-done-indicator-border` | color | `transparent` |  |
| `stepper-done-indicator-foreground` | color | `stepper-current-indicator-foreground` |  |
| `stepper-done-indicator-hover` | color | `stepper-done-indicator × 90%` |  |
| `stepper-indicator-invalid` | color | `destructive` |  |
| `stepper-indicator-invalid-foreground` | color | `destructive-foreground` |  |
| `stepper-connector` | color | `border` |  |
| `stepper-done-connector` | color | `stepper-done-indicator` |  |
| `stepper-connector-width` | length | `border-width × 2` | 2 |
| `stepper-gap` | length | `spacing × 2` | 8 |
| `stepper-item-gap` | length | `spacing × 6` | 24 |
| `stepper-label-foreground` | color | `foreground` |  |
| `stepper-description-foreground` | color | `muted-foreground` |  |
| `stepper-ring` | color | `ring × ring-opacity` |  |
<!-- /tokens -->

- Other tokens it reads: `text-control-xs`, `text-control-sm`, `text-control-md`, `icon-size-sm`,
  `font-weight-medium`, `ring-width`, `scale-active`, `touch-target`, `duration`.
- The forms of a step (`current`, `done`) go where a variant goes (`stepper-done-indicator`), the error is the
  `-invalid` state suffix (tokens.md, "Component tokens").

## Examples

TSX:

```tsx
import { signal, Text, View } from "nsh";
import { Button, Stepper, StepperItem } from "nsh-longbridge";

const step = signal(2);

<Stepper step={step()} selectable onChange={({ step: to }) => step.set(to)} accessibilityLabel="Checkout steps">
  <StepperItem step={1} description="Your details">Account</StepperItem>
  <StepperItem step={2} description="Where to send it">Shipping</StepperItem>
  <StepperItem step={3} description="How to pay">Payment</StepperItem>
</Stepper>

<View class="flex-row justify-end gap-2">
  <Button variant="outline" disabled={step() === 1} onPress={() => step.set(step() - 1)}>Back</Button>
  <Button onPress={() => step.set(step() + 1)}>{step() === 3 ? "Place order" : "Next"}</Button>
</View>

// A column with icons, the second step failing its checks.
<Stepper step={3} orientation="vertical" accessibilityLabel="Import">
  <StepperItem step={1} icon="download">Upload</StepperItem>
  <StepperItem step={2} icon="settings" invalid description="3 rows have no email">Map columns</StepperItem>
  <StepperItem step={3} icon="circle-check">Review</StepperItem>
</Stepper>
```

With NSH 0.7.0, write a string child inside `<Text>` for now (see [button.md, NSH gaps](button.md#nsh-gaps), G0).

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{stepper, stepper_item};

let step = signal(2u32);

stepper()
    .step(move || step.get())
    .selectable(true)
    .on_change(move |to: &u32| step.set(*to))
    .accessibility_label("Checkout steps")
    .child(stepper_item().step(1).description(Some("Your details".into())).child("Account"))
    .child(stepper_item().step(2).description(Some("Where to send it".into())).child("Shipping"))
    .child(stepper_item().step(3).description(Some("How to pay".into())).child("Payment"))
```

## NSH gaps

1. **No place variants on a group**: NSH's `last:` is the node's own place among its siblings and `group-*` variants
   carry states only, so the connector (inside an item) cannot hide itself in the last item by a class. The items
   register their `step`s with the stepper instead ("Implementation"), which also gives the count screen readers
   hear.
2. **No list item role**: NSH's roles have `list` but no `listitem`, and ARIA requires a `list`'s children to be list
   items; the root is a `group` and the position is in each step's description ("Step 2 of 3").
3. **The headless screen reads hidden text into a name**: `nsh-testing`'s accessible name joins every text inside an
   element, the indicator's number included, which `accessibilityElementsHidden` hides from screen readers. The
   tests match a step's name by its end (`role:button[/Shipping$/]`).

## Decisions

1. **Composed items with an explicit `step`**, not a data array: the label is a child (an icon, a badge beside it),
   and the explicit number keeps the order and the states right when the app adds or removes a step, where an index
   from the order of registration would not.
2. **`step` / `onChange({ step })`**, as `Pagination`'s `page`: the stepper's value is a number, and the item's
   `step` is the same kind of number. Controlled only: the app owns the flow (its Next and Back buttons, its checks),
   so a stepper keeping its own step would show a step the app's content does not.
3. **`selectable`, a boolean, goes back only.** Going forward to a step already visited, or skipping ahead, is the
   app's call through its own buttons; a stepper that must allow it later takes a new union prop (U2), alternative
   recorded in review. The app refuses a press by not taking it in `onChange`.
4. **The state is derived**: done / current / upcoming from the position, `invalid` from the app. A `status` union
   per item would let an app mark a step done ahead of the current one, which no common flow needs.
5. **No `size`**: one size, tokens for the rest, as `Alert` and `Card`.
6. **The connector is drawn by the item**, not a `StepperSeparator` part between them: the app writes only steps,
   and the connector's color follows the step before it.
7. **The count is the highest `step`**, not the number of items: it is also the last step, so the count and the last
   step cannot disagree, and a step's number never exceeds the count. Steps are 1 to n; a stepper does not renumber or
   warn about a gap.
8. **An `invalid` done step's hover is derived, no token**: `stepper-indicator-invalid` at the 90% that
   `stepper-done-indicator-hover` uses. A `stepper-indicator-invalid-hover` token would take two state suffixes, which
   `docs/tokens.md`'s names do not have; it follows `stepper-indicator-invalid`, which an app or a `ThemeScope` sets.
