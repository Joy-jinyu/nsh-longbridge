# TimeField

Status: implemented (P3). A time of day typed or stepped a segment at a time: the hour, the minute, with
`precision="second"` the second, on a 12-hour clock AM / PM. Drawn by foundation's **field look** (the `input-*`
tokens, as [Input](input.md) and [Select](select.md)'s trigger); the edited segment's highlight is the menu's row
highlight. [DatePicker](date-picker.md)'s time row is the same field: the two share their look, and the picker's
segment tokens follow this one's.

## Usage

A time without a date, in a form or a settings row: an alarm, opening hours, a daily report's hour, a reminder, a
meeting's start on a day already chosen elsewhere.

## When not to use

| Need | Use instead |
|---|---|
| A date, or a date and its time | [DatePicker](date-picker.md) (`timePrecision` adds the time row) |
| A duration (1 h 30 min), a countdown | `nsh/base`'s `NumberInput`, or an [Input](input.md) with the app's own checks |
| A time from a short fixed list (every half hour) | [Select](select.md) |
| The system's own wheel or clock face | `nsh/mobile`'s `DateTimePicker` |

## Built on

`nsh/base`'s `TimeField` (`crates/nsh-base/src/time_field.rs`), which has no look of its own and does everything but
the look:

- **The segments and their keys**: one segment is selected; Up / Down step it and wrap within it (no carry into the
  next unit); Left / Right and Tab / Shift+Tab move between segments (Tab leaves the field from the last one); digits
  are typed with a two-digit buffer that moves on once no further digit could fit; `a` / `p` set AM / PM; Backspace
  and Delete reset the segment.
- **One native text field**, transparent, under the segments, owns the keyboard: the platforms' typing, the numeric
  keypad on phones, the field screen readers know, its text the time as it shows.
- **A press** on a segment selects it and focuses the field; on the selected AM / PM it switches them.
- **The value**, controlled or the field's own, `"HH:MM"` or `"HH:MM:SS"` (24-hour, whatever the field shows), and
  `min` / `max`.

The library's `TimeField` is `nsh/base`'s with the field look on its root: the edge, fill, shadow and corners, the
size (height, padding, text), the focus edge and ring while the native field inside has the focus (`focus-within:`),
the invalid edge and ring, the disabled opacity, and the segments' look. It joins a [Field](field.md) (its `invalid`,
`disabled` and description) as every field does. `DatePicker`'s time row is drawn by the same functions
(`time_field.rs`), so the two cannot drift apart.

`nsh/base`'s props, events and parts:

| `nsh/base` | Here | Why |
|---|---|---|
| `value`, `defaultValue`, `onChange({ value })` | taken as they are | |
| `min`, `max` | taken as they are | |
| `precision` | taken as it is | |
| `hourCycle` (`HourCycle`, `"h23"` by default) | `HourCycle \| null`, the user's when left out | As [DatePicker](date-picker.md)'s `hourCycle` (its Decisions 5): a time shows as the user reads times. Decisions 1. An app moving from `nsh/base`'s field without an `hourCycle` gets AM / PM under a 12-hour locale (`en-US`); it sets `"h23"` to keep 24 hours |
| `disabled` | taken, or'ed with a `Field`'s or `FieldSet`'s | |
| `accessibilityLabel` | taken; "Time" when left out | The library's `time` label, as DatePicker's time row |
| `accessibilityDescribedBy` | taken, on the native field, over a `Field`'s description or error | Declared to route it to the native field (api-design.md R1): as a host prop it would land on the root view, which screen readers do not read |
| `segmentClass` / `segmentStyle` | taken, over the library's look | |
| `separatorClass` / `separatorStyle` | taken, over the library's look | |
| `renderSegment` | not exposed | A segment is two digits or AM / PM; the look's states are classes (`focus:`, `disabled:`). Added when an app needs other content |

Added by this library: `size`, `invalid`.

### Implementation

- The root is `nsh/base`'s `TimeField` element itself (a row with the native field and the segments), with the field
  look on it, so a press anywhere in the field, its padding included, lands on the native field under the segments and
  focuses it. There is no view around it: `class` and `style` land on the field.
- Every look is a generated class (`foundation::class`), built from the resolved tokens and placed before the app's
  classes ([conventions.md](../conventions.md), "Drawing"): the root's height, padding, corners, edge and its color,
  fill, text color and size, line height, focus edge and ring (`focus-within:`), disabled opacity and transition; each
  segment's padding, corners, tabular figures and highlight (`focus:`, which `nsh/base` projects on the selected
  segment while the field has the focus); each `:`'s color. The shadow alone is the root's inline style, as every
  component's (conventions.md, "Drawing").

## API

### Props

| TSX | Rust (field / setter) | Type | Default | Notes |
|---|---|---|---|---|
| `value` | `value` | `string \| null` / `Prop<Option<TimeOfDay>>` | — | The time (controlled), `"HH:MM"` or `"HH:MM:SS"`, 24-hour: the app owns it and sets it in `onChange`. Left out, the field keeps its own. `nsh/base`'s |
| `defaultValue` | `default_value` | `string` / `TimeOfDay` | `"00:00"` | The time at first, while `value` is not set. `nsh/base`'s |
| `min` | `min` | `string \| null` / `Option<TimeOfDay>` | — | The earliest time: a step that would go before it lands on it, a typed time before it is held to it. Ignored with a `max` earlier than it. `nsh/base`'s |
| `max` | `max` | `string \| null` / `Option<TimeOfDay>` | — | The latest time, as `min` from above. `nsh/base`'s |
| `precision` | `precision` | `"minute" \| "second"` / `TimePrecision` | `"minute"` | The smallest unit it edits: `09:30` or `09:30:15`. `nsh/base`'s |
| `hourCycle` | `hour_cycle` | `"h23" \| "h12" \| null` / `Option<HourCycle>` | the user's | How it counts the hours: `"h23"` 00 to 23, `"h12"` 12 to 11 with an AM / PM segment; left out, `localeSettings()`'s (12-hour where the user's is), as DatePicker's |
| `size` | `size` | `"xs" \| "sm" \| "md" \| "lg"` / `Size` | `"md"` | Height, text and padding, as Input's: [Variants and sizes](#variants-and-sizes) |
| `disabled` | `disabled` | `boolean` | `false` | No focus and no editing, at `opacity-disabled`; or'ed with an enclosing `Field`'s or `FieldSet`'s |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks reject the time: a destructive edge, and the `input-ring-invalid` ring while focused; or'ed with an enclosing `Field`'s |
| `accessibilityLabel` | `accessibility_label` | `string \| null` | "Time" | What screen readers call the field, on the native field inside; the library's `time` label (translatable) when left out |
| `accessibilityDescribedBy` | `accessibility_described_by` | `ViewRef \| null` / `Option<ElementTarget>` | — | The element whose text describes the field (its help or error line), on the native field inside, not the root; over an enclosing `Field`'s description or error. `nsh/base`'s |
| `segmentClass` / `segmentStyle` | `segment_class` / `segment_style` | | | Each segment (hours, minutes, seconds, AM / PM), over the library's classes: `focus:` on the edited one while the field has the focus, `disabled:` with the field |
| `separatorClass` / `separatorStyle` | `separator_class` / `separator_style` | | | Each `:` between the numbers, over the library's classes |
| `class` | `class` | `string` | — | The field's Tailwind classes (the root), merged last, over the field look's: a width, a height, a fill, `ring-inset` |
| `style` | `style` | `Style` | — | The field's inline style, over the field look and its shadow |

`TimeOfDay`, `TimePrecision` and `HourCycle` are `nsh/base`'s, the types [DatePicker](date-picker.md) already exports
(one type per value, api-design.md X4).

### Events

| TSX | Rust (`TimeFieldEvent` variant / setter) | Data | Notes |
|---|---|---|---|
| `onChange` | `Change(TimeOfDay)` / `.on_change(move \|value: &TimeOfDay\| ..)` | `{ value }` | The user changed the time (a digit, a step, AM / PM, a reset, a typed time held to `min` / `max` as the field is left): `"HH:MM"`, or `"HH:MM:SS"` with seconds, 24-hour. A `value` the app sets is never reported. `nsh/base`'s |

No `onFocus` / `onBlur`: `nsh/base`'s field does not report them.

### Ref

None: `nsh/base`'s `TimeField` has no methods, and the native field inside cannot be reached from outside it (NSH
gaps 1). A `Label`'s or `FieldLabel`'s press does not focus it; a press on the field itself does.

### Parts

| Part | Class / Style | What it is |
|---|---|---|
| root | `class` / `style` | The field: the edge, fill, padding and text, a row of the segments |
| `segment` | `segmentClass` / `segmentStyle` | Each of the hours, minutes, seconds and AM / PM |
| `separator` | `separatorClass` / `separatorStyle` | Each `:` between the numbers |

What the app overrides, and with what:

| Look | `class` / `<part>Class` | `style` / `<part>Style` |
|---|---|---|
| The root's height, padding, corners, edge (width, color, and the focus, invalid and disabled states), fill, text color and size, line height, ring, transition | yes | yes |
| The root's shadow | no: an inline style (conventions.md, "Drawing") | yes (`boxShadow`) |
| A segment's padding, corners, tabular figures, the edited one's highlight | yes (`segmentClass`; `focus:` for the highlight) | yes, but a state's look only through the class |
| A segment's text color and size | yes, on the root (`class`, which the segments inherit) or `segmentClass` | yes |
| The `:`'s color | yes (`separatorClass`) | yes |
| The native field under the segments (transparent, no caret) | no | no: `nsh/base`'s, with no class or style of its own (NSH gaps 5) |

## Variants and sizes

No variants.

| `size` | Height (pointer / touch) | Text (pointer / touch) | Padding |
|---|---|---|---|
| `xs` | 24 / 32 | 12 / 14 | 8 |
| `sm` | 28 / 36 | 14 / 14 | 10 |
| `md` | 32 / 40 | 14 / 16 | 12 |
| `lg` | 36 / 48 | 16 / 16 | 12 |

- Height, text and padding are Input's (`input-height-<size>`, `input-font-size-<size>`, `input-padding-x-<size>`), so
  a TimeField, a DatePicker and an Input of a `size` line up in a row.
- The field look: edge `input-border` (`input-border-width`), fill `input-background`, corners `input-radius`, shadow
  tier `input-shadow`, text `input-foreground`, regular weight, one line.
- Segments: padding 2 at the sides, corners `radius-xs`, tabular figures, so the field keeps its width as the time
  changes; the edited one (`focus:`) `time-field-segment-focus` / `-foreground`. The `:` between them is
  `input-placeholder-foreground`; AM / PM follows the last number, without a `:`.
- Width: as wide as its segments plus the padding (`w-fit`, as DatePicker's field); beside a label in a horizontal
  `Field` it may shrink with the row (`Joined::in_row`). An app widens it with `class` (`w-full`, `w-[120px]`): the
  segments stay at the start.

## States

| State | Look |
|---|---|
| Rest | The field look |
| Focused (the native field has the keyboard focus) | Edge `input-border-focus`; with a pointer a ring of `input-ring` at `input-ring-width` outside it; the edited segment highlighted |
| Invalid | Edge `input-border-invalid`; focused, the edge stays red and the ring is `input-ring-invalid` |
| Disabled | `opacity-disabled` on the whole field; no focus, no press, no keys; the arrow cursor |

No hover (a field's edge already says where it is), no read-only (`nsh/base`'s field has none). The edge and ring
change with `duration`, as the other fields'.

## Pointer and touch

- With a pointer: the arrow cursor over the field (the segments are not text to select). A press on a segment selects
  it; anywhere else in the field, the first.
- On a touch screen: the touch heights and text sizes above (16 at `md` and `lg`, so iOS Safari does not zoom in);
  focus changes only the edge, without a ring; the numeric keypad opens, and a press on the selected AM / PM switches
  them (the keypad has no `a` / `p`).

## Accessibility

- The native field inside is what screen readers know: named by `accessibilityLabel` ("Time" by default), its text the
  time as it shows (`09:30 PM`). The segments and separators are hidden from them.
- `accessibilityDescribedBy` describes it; inside a `Field` without one, the field's description, or its error while
  shown, does.
- `disabled` is announced (the native field is disabled).
- `invalid` is drawn but not announced: `nsh/base`'s field takes no accessibility state (NSH gaps 2); in a `Field`,
  its `FieldError` is read with it.

## Tokens

The field reads the `input-*` tokens ([Input](input.md#tokens)). Its own tokens are the edited segment's
highlight. This table is generated (`<!-- tokens:time-field -->`).

<!-- tokens:time-field -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `time-field-segment-focus` | color | `menu-item-focus` |  |
| `time-field-segment-focus-foreground` | color | `menu-item-focus-foreground` |  |
<!-- /tokens -->

- The highlight is the menu's row highlight (`accent`), the "the keys act here" color across the library.
- [DatePicker](date-picker.md)'s `date-picker-segment-focus` and `-foreground` derive from these: a theme that changes
  a time field's highlight changes the picker's time row too, and the picker's own tokens still win there.
- No `time-field-radius`, `-height-*` or `-border`: the field is a field; a different time field uses `class`, `style`
  or a scope.

## Examples

TSX:

```tsx
import { signal } from "nsh";
import { Field, FieldDescription, FieldError, FieldLabel, TimeField } from "nsh-longbridge";

const alarm = signal("07:30");

<TimeField value={alarm()} onChange={({ value }) => alarm.set(value)} accessibilityLabel="Alarm" />

// Seconds, 24-hour whatever the user's settings, small.
<TimeField size="sm" precision="second" hourCycle="h23" defaultValue="00:05:00" accessibilityLabel="Interval" />

// Opening hours within the day, in a Field: its error describes it and makes it invalid.
const opens = signal("09:00");
<Field invalid={opens() < "08:00"}>
  <FieldLabel>Opens at</FieldLabel>
  <TimeField
    value={opens()}
    min="06:00"
    max="12:00"
    onChange={({ value }) => opens.set(value)}
    accessibilityLabel="Opens at"
  />
  <FieldDescription>Between 6 and 12 in the morning.</FieldDescription>
  <FieldError>Not before 8.</FieldError>
</Field>
```

Rust:

```rust
use nsh_longbridge::{HourCycle, Size, TimeOfDay, TimePrecision, chrono::NaiveTime, time_field};

let alarm = signal(TimeOfDay(NaiveTime::from_hms_opt(7, 30, 0).unwrap()));

time_field()
    .value(move || Some(alarm.get()))
    .on_change(move |value: &TimeOfDay| alarm.set(*value))
    .accessibility_label("Alarm");

time_field()
    .size(Size::Sm)
    .precision(TimePrecision::Second)
    .hour_cycle(Some(HourCycle::H23))
    .accessibility_label("Interval");
```

The gallery wraps string children in `<Text>` until NSH's fix for string children of Rust components is released
([conventions.md](../conventions.md)); a `TimeField` has none.

## NSH gaps

1. **A label's press cannot focus it, and it has no `focus()`.** `nsh/base`'s `TimeField` keeps its native field's ref
   to itself and has no methods, so neither a `Label`'s `htmlFor`, a `FieldLabel`'s press nor a ref of the library's
   can move the focus into it. It joins a `Field` as a control a label does not reach (`Kind::Inert`, as a `Slider`).
   If `nsh/base` gave it a `focus` method (or took an element ref for its field), the library would add `TimeFieldApi`
   with `focus` and make it a `FieldRef` control.
2. **`invalid` is not announced.** `nsh/base`'s field takes no `accessibilityState` for its native field, so the
   library cannot set `invalid` on it as `Input` does on its own. A `Field`'s error still describes it.
3. **Escape in a dialog leaves the field first.** The library's text fields bind Escape to close a dialog around them
   while they have the focus ([Dialog](dialog.md)'s Decisions 14); `nsh/base`'s field does not report its focus, so
   a `TimeField` in a dialog takes one Escape to leave the field (on the desktops and the web) and the next closes the
   dialog.
4. **No hit slop on touch screens.** A field 40 tall at `md` takes presses only within its bounds: the slop `Input`
   gives its native field cannot reach the one inside `nsh/base`'s.
5. **The native field takes no class or style.** `nsh/base` draws it transparent, without a caret, under the segments,
   and offers no hook for it. Nothing of it shows, so there is nothing to restyle; a hook would be needed only for its
   hit area (gap 4).

## Decisions

1. **`hourCycle` defaults to the user's**, where `nsh/base`'s `TimeField` defaults to `"h23"`: a time in a form shows as
   the user reads times, and a `TimeField` beside a `DatePicker` with a time (whose `hourCycle` already defaults to the
   user's, its Decisions 5) counts the hours the same way. So it is `HourCycle | null` (api-design.md D4: left out
   means automatic), not `nsh/base`'s non-null `HourCycle`. An app that wants 24 hours everywhere sets `"h23"`.
2. **Named `TimeField`**, `nsh/base`'s name (api-design.md A1, X1); an app using both renames one on import.
3. **No `readonly`, `placeholder` or `renderSegment`**: `nsh/base`'s field has no read-only state and always shows a
   time; `renderSegment` waits for an app that needs other content in a segment.
4. **The root is `nsh/base`'s element, not a frame around it** (as `DatePicker`'s time row is): a press in the field's
   padding lands on the native field, and `class` / `style` reach the field without a part of their own.
5. **Shared with DatePicker's time row**: the field's classes and shadow, the segments' and separators' classes and the
   hour cycle are the same functions in `time_field.rs`; DatePicker passes its own segment tokens, which derive from
   this field's (the value unchanged).
