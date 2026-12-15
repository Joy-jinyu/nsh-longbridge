# NumberInput

Status: implemented (P3).

A number typed into a field or stepped with buttons and keys: a quantity, a price, a size, a delay. The behavior is
`nsh/base`'s `NumberInput`; this library draws it with foundation's **field look** (the `input-*` tokens, as
[Input](input.md)) and adds the steppers' look, `size` and `invalid`.

## Usage

- A number the user types exactly or nudges by a step: a quantity in a cart (− 1 +), a font size, a timeout in
  seconds, a price with its currency, a percentage, a limit in a settings form.
- Search terms: number input, numeric input, number field, stepper, spin button, spinner, spinbox, quantity input,
  increment / decrement buttons, plus / minus buttons, numeric up-down.

## When not to use

| Need | Use instead |
|---|---|
| A value where the position matters more than the exact number (volume, zoom), a range | [Slider](slider.md) |
| Digits that are no quantity: a phone number, a card number, a postal code, an account number | An [Input](input.md) (`keyboardType`), whose text keeps leading zeros and spaces |
| A verification code, one character per cell | `nsh/base`'s `OtpInput` |
| A few named steps (small, medium, large) | [ToggleGroup](toggle-group.md), [Select](select.md) |
| A date or a time | [DatePicker](date-picker.md) |
| An icon, a button or a key hint around a number field beyond a prefix and a suffix | Not offered: an `InputGroup` holds the library's `Input` and `Textarea` only (Decisions 4) |

## Built on

`nsh/base`'s `NumberInput` (`crates/nsh-base/src/number_input.rs`). It has no look; this library adds it. What
`nsh/base` already does, not rewritten:

| Provided by `nsh/base` | |
|---|---|
| Value | `value` (controlled: a number, or `null` for an empty field) / `defaultValue`; the app that owns it sets the one `onChange` reports, and whenever it sets one the input did not report, the field shows it |
| Typing | The field keeps a number or text on the way to one (`-`, `1.`, `0.50`) and refuses anything else (letters, a second point, a sign not first); other keyboards' digits, signs and decimal marks read as ASCII (`－１２`, `3,25`) |
| Steps | `step` (default 1; one that is not a positive number is 1), kept to the step's decimals without float noise (`0.1 + 0.2` is `0.3`); `min` / `max` stop the steps (a button there is disabled); a typed value outside them is held to them when the field is left or Return pressed, and reported |
| Keys | WAI-ARIA's spin button keys while the field has the focus, repeating while held: Up / Down a step, Page Up / Page Down ten; Home and End stay the field's (they move the caret) |
| Buttons | They step the field from wherever the focus is and never take it: a focused field keeps its caret and keys, an unfocused one stays unfocused (no software keyboard comes up); disabled with the input, while read-only, and where a step does nothing |
| Software keyboard | The decimal pad while `min` is 0 or more, else numbers and punctuation (a minus sign); no autocorrection |
| Events | `onChange({ value })` (typing, a step, a screen reader's increment or decrement, a value held to the range), `onSubmit({ value })` on Return, `onFocus`, `onBlur` |
| Layout | The decrement button before the field and the increment after it; with `controlsRight`, a column of both after the field (the increment over the decrement); `prefix` and `suffix` around the field, inside the buttons |
| Accessibility | The field a `spinbutton` with its value (`min`, `max`, `now`, the text), increment and decrement actions, `accessibilityLabel`; the buttons hidden (screen readers step the field itself); disabled read as dimmed |

This library adds the look (the field look on the root, the steppers' squares and icons, the affixes' muted text),
`size`, `invalid`, joining a [Field](field.md) and a `Label`'s press. Formatting is `nsh/base`'s: the field shows the
number with the decimals it was typed or stepped with; `nsh/base` has no format prop (no grouping, no currency
pattern), so neither does this component: a currency sign or a unit is a `prefix` or `suffix`.

### Props and parts compared with `nsh/base`'s

| `nsh/base` | Here |
|---|---|
| `value`, `defaultValue`, `min`, `max`, `step`, `disabled`, `readonly`, `placeholder`, `accessibilityLabel`, `controlsRight`, `prefix`, `suffix` | Taken as they are |
| `inputClass` / `inputStyle`, `decrementButtonClass` / `decrementButtonStyle`, `incrementButtonClass` / `incrementButtonStyle`, `controlsClass` / `controlsStyle` | Taken as they are, after the library's look (a class over the generated one, a style merged last) |
| `onChange`, `onSubmit`, `onFocus`, `onBlur`; the ref's `focus()` | Forwarded as they are |
| `accessibilityDescribedBy` | Not exposed: a [Field](field.md) around it gives its error or description, as for every field of this library (`Input` takes none either) |
| `decrementButton` / `incrementButton` (the buttons' content) | Not exposed: the library draws a minus and a plus (a chevron down and up with `controlsRight`) in `number-input-icon-foreground`; their look changes through the parts' classes and the token |
| — | Added: `size`, `invalid` |

### Implementation

- `#[component] fn NumberInput` whose root is `nsh_base::number_input()` itself: `class` / `style` land on its row,
  which draws the field look (`field_rest`, and `field_focus` while the field inside has the focus, as
  `Combobox`'s), the arrow cursor and `opacity-disabled` while disabled.
- Its parts' looks are bindings on `nsh/base`'s part props (which take a style built once from Rust): the field's
  size, padding and text as its style (the app's `inputStyle` merged after it), the buttons' frame as their style;
  what an app may override with a class (the field's text alignment, the buttons' hover and press, their disabled
  dimming) is a class generated from the resolved tokens, before the app's `<part>Class`.
- It joins an enclosing [Field](field.md) (`field::join`): `invalid` and `disabled` from it, and its `FieldError`
  while that shows, else its `FieldDescription`, as `nsh/base`'s `accessibilityDescribedBy`. A label's press
  focuses the field through `nsh/base`'s ref (`focus()`), so `Label`'s `htmlFor` takes a `NumberInputRef`.

## API

### Props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `number \| null` / `Prop<Option<f64>>` | Uncontrolled | The value (controlled): a number, `null` for an empty field. The app sets the one `onChange` reports. The input is controlled from the first number given; until then it keeps its own value |
| `defaultValue` | `default_value` | `number \| null` / `Prop<Option<f64>>` | — (empty) | The first value while uncontrolled |
| `min` | `min` | `number \| null` / `Prop<Option<f64>>` | — | The smallest value: steps stop at it, a typed value below it is held to it when the field is left or Return pressed |
| `max` | `max` | `number \| null` / `Prop<Option<f64>>` | — | The largest value (one below `min` is `min`); as `min`, from above |
| `step` | `step` | `number` / `f64` | `1` | How far a button, Up / Down and a screen reader's increment go; Page Up / Down go ten steps |
| `size` | `size` | `Size` | `"md"` | The field's height, text, padding, buttons and icons, together: Input's sizes |
| `disabled` | `disabled` | `boolean` | `false` | No typing, steps or focus; dimmed. Or'ed with an enclosing `Field`'s or `FieldSet`'s |
| `readonly` | `readonly` | `boolean` | `false` | The number can be focused, selected and copied, not changed; the buttons are disabled |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks reject the value: the field look's red edge, and its red ring while focused. Or'ed with an enclosing `Field`'s |
| `placeholder` | `placeholder` | `string` | — | Shown while the field is empty (the app's words) |
| `controlsRight` | `controls_right` | `boolean` | `number-input-controls` (0: `false`) | Both buttons in a column after the field, a chevron up over a chevron down, instead of a minus before it and a plus after it. Left out, the host's convention; given, it wins (Decisions 7). Read when made; a boolean as `nsh/base`'s (Decisions 5) |
| `prefix` | `prefix` | element (slot) | — | Before the number, inside the buttons: a currency sign, an icon. Muted, at the field's text and icon size |
| `suffix` | `suffix` | element (slot) | — | After the number, inside the buttons: a unit (`kg`, `%`, `px`). As `prefix` |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the field. Set it even beside a visible label ([Input's G1](input.md#nsh-gaps)) |
| `class` / `style` | `class` / `style` | | | The root (the field's row): its width (`w-32`) and layout, merged last |
| `inputClass` / `inputStyle` | `input_class` / `input_style` | | | The text field: its alignment (`text-right`), its text; `inputStyle` takes `placeholderColor` |
| `decrementButtonClass` / `decrementButtonStyle` | `decrement_button_class` / `decrement_button_style` | | | The decrement button (`hover:`, `active:`, `disabled:` at `min`) |
| `incrementButtonClass` / `incrementButtonStyle` | `increment_button_class` / `increment_button_style` | | | The increment button (`disabled:` at `max`) |
| `controlsClass` / `controlsStyle` | `controls_class` / `controls_style` | | | The column of both buttons, with `controlsRight` |

### Events

| TSX | Rust (`NumberInputEvent`) | Payload | When |
|---|---|---|---|
| `onChange` | `Change(Option<f64>)` / `.on_change(move \|value: &Option<f64>\| ..)` | `{ value }` | The number changed: typing, a button, a key, a screen reader's step, a typed value held to `min` / `max` as the field is left. `null` while the field reads as no number (empty, `-`). While the user types it may be outside the range |
| `onSubmit` | `Submit(Option<f64>)` | `{ value }` | Return in the field: its value, held to `min` and `max` |
| `onFocus` | `Focus` | — | The field took the keyboard focus |
| `onBlur` | `Blur` | — | The field lost it (its value held to the range first) |

`nsh/base`'s events, forwarded with their names, payloads and timing.

### Ref

TSX: `ref={quantity}` gives a `NumberInputRef`; Rust: a `ComponentRef<NumberInput>`, whose `api::<NumberInputApi>()`
has the method. A [Label](label.md)'s `htmlFor` takes it (a signal, when the label comes first: Label's API).

| Method | Notes |
|---|---|
| `focus()` | Takes the keyboard focus into the field (showing the software keyboard): a form moving to a field it found invalid. Nothing while disabled |

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The field: `nsh/base`'s row, with the field look | `class` / `style` |
| input | The text field | `inputClass` / `inputStyle` |
| decrementButton | The minus (the chevron down with `controlsRight`) | `decrementButtonClass` / `decrementButtonStyle` |
| incrementButton | The plus (the chevron up with `controlsRight`) | `incrementButtonClass` / `incrementButtonStyle` |
| controls | The column of both buttons (`controlsRight` only) | `controlsClass` / `controlsStyle` |

The prefix and suffix are the app's content, styled by the app; the library sets their text's color and size.

## Variants and sizes

No variants. Two layouts:

| Layout | Look | For |
|---|---|---|
| default | `[ − ]   12   [ + ]`: a square button at each end, the number centered between them | A quantity, a count, a number changed a step at a time; touch screens (two large targets) |
| `controlsRight` | `[ 12        ⌃⌄ ]`: the number at the start, as an `Input`'s text, and a column of two half-height buttons at the end | A number mostly typed, in a form of `Input`s whose text starts at the same place; desktops (each button is half the height) |

All four sizes, Input's:

| `size` | Field height (pointer / touch) | Text (pointer / touch) | Padding (`controlsRight`'s start) | Button (default layout) | Icon | Column (`controlsRight`) |
|---|---|---|---|---|---|---|
| `xs` | 24 / 32 | 12 / 14 | 8 | 16 / 24 square | 12 | 16 / 24 tall, 12 / 18 wide |
| `sm` | 28 / 36 | 14 / 14 | 10 | 20 / 28 | 14 | 20 / 28, 15 / 21 |
| `md` | 32 / 40 | 14 / 16 | 12 | 24 / 32 | 16 | 24 / 32, 18 / 24 |
| `lg` | 36 / 48 | 16 / 16 | 12 | 28 / 40 | 16 | 28 / 40, 21 / 30 |

- Height, text and padding are Input's tokens (`input-height-*`, `input-font-size-*`, `input-padding-x-*`), so an
  Input, a Select and a NumberInput of one `size` line up.
- **The buttons** (default layout) are squares of the field's height − 8, inset 4 from the field's outer edge on
  every side, as `Combobox`'s and `InputGroup`'s buttons; their corners concentric with the field's (`input-radius −
  4`). The icon is a minus or a plus at the `size`'s icon size, in `number-input-icon-foreground`
  (`muted-foreground`). Hover fills them with `button-ghost-hover`; pressed, the fill stays and they sink to
  `scale-active-sm` (none with reduced motion).
- **The column** (`controlsRight`): as tall as a button (the field's height − 8), three quarters of that wide, inset
  4 from the end; two buttons of half its height each, the same corners, hover and press, a chevron up over a
  chevron down at the `xs` icon size (12).
- **The number** (default layout) is centered between the buttons, `input-group-gap` (8; 6 at `xs` / `sm`) from
  each; with `controlsRight` it starts at the field's padding, as an Input's, and ends `input-group-gap` from the
  column. A prefix or a suffix sits `input-group-gap` from the number and from what is beside it (with
  `controlsRight`, the prefix at the field's padding).
- **Width**: as wide as its parent (`w-full min-w-0`, Input's); beside a label in a horizontal `Field`, an equal share
  of the row. A quantity stepper sets one in `class` (`w-32`).

## States

The field look draws the states, as for [Input](input.md#states):

| State | Root | Buttons |
|---|---|---|
| Rest | The field look at rest | The icon in `number-input-icon-foreground`, no fill |
| hover | Unchanged (fields have no hover) | Under the pointer: `button-ghost-hover` |
| active (a button pressed) | Unchanged: the focus stays where it was | The hover's fill, sunk to `scale-active-sm` |
| focus-visible (the field focused) | The edge `input-border-focus` and the ring (`input-ring`, outside the box; inside with `ring-inset` in `class`); touch: the edge only | Unchanged |
| invalid | `input-border-invalid`, and `input-ring-invalid` while focused | Unchanged |
| a button where a step does nothing (at `min` / `max`) | Unchanged | `opacity-disabled`, no hover or press |
| readonly | As at rest; focusable, its text selectable | Both as at a bound |
| disabled | `opacity-disabled` over the whole field, the arrow cursor | Not dimmed again |

Transitions: the edge, the fill and the ring over `duration`, none with reduced motion.

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| Height | `control-height-*` | `control-height-touch-*`; the buttons grow with it (32 at `md`) |
| Focus | The edge and the ring | The edge only |
| Buttons | Never take the focus; the arrow cursor | Never bring up the software keyboard: only a press in the field does |
| Cursor | The I-beam over the field (native), the arrow over the buttons and while disabled | — |

On touch screens prefer the default layout: its buttons are full squares, where `controlsRight`'s are half their
height.

## Accessibility

All `nsh/base`'s: the field a `spinbutton` with its value, `min`, `max` and its text; increment and decrement actions
(VoiceOver's swipe up and down, TalkBack's volume keys) step it; the buttons are hidden from screen readers, which
step the field itself; Up / Down and Page Up / Page Down while it has the focus; disabled read as dimmed. The library
passes `accessibilityLabel`, and the enclosing `Field`'s error or description as what describes the field. `invalid`
does not reach screen readers yet (NSH gaps 1): a `FieldError` describing the field says it.

## Tokens

The field reads the `input-*` tokens ([Input](input.md#tokens)), the affixes `input-group-addon-foreground` and
`input-group-gap` ([InputGroup](input-group.md#tokens)), the buttons' hover `button-ghost-hover`. Its own token is
below. Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it
current.

<!-- tokens:number-input -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `number-input-icon-foreground` | color | `muted-foreground` |  |
| `number-input-controls` | number | `0` | 0 |
<!-- /tokens -->

- `number-input-icon-foreground` is `muted-foreground`, as `combobox-icon-foreground`: the steppers are buttons of
  their own in the field, quieter than the number. It is the buttons' text color, set by their generated class, and
  the icons take their button's: `incrementButtonClass="text-primary"` colors the plus.
- Other tokens it reads: `icon-size-*`, `opacity-disabled`, `scale-active-sm`, `shadow`, `duration`, `spacing`.

## Examples

TSX:

```tsx
import { signal, Text } from "nsh";
import { Field, FieldDescription, FieldLabel, NumberInput } from "nsh-longbridge";

function Quantity() {
  const quantity = signal<number | null>(1);
  return (
    <NumberInput
      class="w-32"
      value={quantity()}
      onChange={({ value }) => quantity.set(value)}
      min={1}
      max={99}
      accessibilityLabel="Quantity"
    />
  );
}

// A price with its currency, a field of a form
<Field>
  <FieldLabel>Price</FieldLabel>
  <NumberInput
    controlsRight
    defaultValue={9.99}
    step={0.01}
    min={0}
    prefix={<Text>$</Text>}
    accessibilityLabel="Price"
  />
  <FieldDescription>Charged per month.</FieldDescription>
</Field>

// A percentage, small; read-only; disabled
<NumberInput size="sm" defaultValue={50} min={0} max={100} step={5} suffix={<Text>%</Text>} />
<NumberInput readonly value={12} accessibilityLabel="Seats" />
<NumberInput disabled value={3} accessibilityLabel="Copies" />
```

A slot's content is an element.

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::number_input;

fn quantity() -> impl IntoElement {
    let quantity = signal(Some(1.0));
    number_input()
        .app_class(Some("w-32".into()))
        .value(move || quantity.get())
        .on_change(move |value: &Option<f64>| quantity.set(*value))
        .min(1.0)
        .max(99.0)
        .accessibility_label("Quantity")
}

// A price, with the controls at the end
number_input()
    .controls_right(true)
    .default_value(9.99)
    .step(0.01)
    .min(0.0)
    .prefix(text("$"))
    .accessibility_label("Price")
```

`nsh/base` exports a `NumberInput` too; an app using both renames one
(`import { NumberInput as BaseNumberInput } from "nsh/base"`; in Rust, do not glob-import both `number_input`s).

## NSH gaps

1. **`invalid` is not announced.** `nsh/base`'s `NumberInput` sets its field's accessibility state itself and takes
   none from the app, so the field cannot say it is invalid as an `Input` does (`accessibilityState.invalid`). The
   look shows it; a `FieldError` in a `Field` around it describes the field. With an `invalid` (or an
   `accessibilityState`) on `nsh/base`'s `NumberInput`, the library passes its own.
2. **No hit slop on `nsh/base`'s buttons.** Below `touch-target` (44) a button keeps its own box: its part takes a
   style, and a style has no `hitSlop`. The touch sizes make the default layout's buttons 32 at `md`. A `hitSlop` on
   the parts would let them take 44.
3. **No handle on the field.** A label's press reaches the field through `nsh/base`'s ref (`focus()`), so a
   `FieldLabel` and a `Label`'s `htmlFor` focus it; there is no `blur()`, `setSelection()` or `inputTestID` until
   `nsh/base` offers them (a UI test finds the field by its `accessibilityLabel`, `role:spinbutton`).

## Decisions

1. **The look is the field look**, the root's (a row), not the text field's: the buttons sit inside the edge, and the
   ring goes around them all while the field has the focus.
2. **The steppers are drawn by the library** (a minus and a plus; chevrons with `controlsRight`), not slots: the
   common uses need no other icon, and one token colors them. `nsh/base`'s `decrementButton` / `incrementButton`
   slots can be added later without a change of look (V2).
3. **The number is centered in the default layout and starts at the padding with `controlsRight`**: between two
   buttons the field reads as a stepper (− 1 +); beside one column it reads as an `Input` with spin buttons, and its
   text lines up with the form's other fields. `inputClass` changes either (`text-right` for a column of amounts).
4. **Not inside an `InputGroup`**: the group draws one frame around one text field it knows (`Input`, `Textarea`);
   `prefix` and `suffix` give a number field its sign and unit, as `nsh/base`'s. A number field in a group is
   revisited when one is asked for.
5. **`controlsRight` is a boolean**, though which layout the buttons take is a mode, which U1 makes a union
   (`controls: "sides" | "right"`): `nsh/base` names and types it so, and A1 takes `nsh/base`'s name and type for the
   same thing over U1 (A4: recorded here). A third layout would come as a union beside it, the boolean kept and
   deprecated (U2, V3).
6. **One token** (`number-input-icon-foreground`): the field is the `input-*` family's, the affixes take
   `InputGroup`'s addon color and gap, and the buttons' hover and press are the shared field buttons' (Combobox's,
   InputGroup's), so a theme changing those changes the number field too.
7. **Left out, `controlsRight` is a host's convention** (`number-input-controls`, [tokens.md](../tokens.md), "Host
    conventions"). A desktop's number field steps with a small column of up and down buttons at its end: a browser's
    `<input type="number">`, Windows' `NumberBox` (its inline spin buttons), and macOS's stepper beside a field. A
    minus and a plus with the field between them, each a full button, is the shape a touch screen presses. The token
    is read when the input is made, as the prop is. The Rust field is `Prop<Option<bool>>`; `docs/api-design.md`
    "Exceptions" records the change.
