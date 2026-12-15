# Input

Status: implemented (P1). Drawn by foundation's **field look** (edge, fill, shadow, focus, invalid, readonly,
disabled), which reads the `input-*` tokens under [Tokens](#tokens). [Textarea](textarea.md), Select's
trigger, [NumberInput](number-input.md) and Combobox share it.

## Usage

Single-line text entry: a name, an email, a password, a search term, short text other than amounts.

## When not to use

| Need | Use instead |
|---|---|
| Several lines, notes, text with line breaks | [Textarea](textarea.md) |
| A number with steps, arrow-key nudges, a minimum and a maximum | [NumberInput](number-input.md), not `Input` + `keyboardType="numeric"` with checks of the app's own |
| A choice from a fixed list | `Select` / `Combobox` |
| Icons, units or buttons before or after the field, a password's eye | [InputGroup](input-group.md) around it; `Input` has no prefix / suffix of its own |
| A verification code, one character per cell | `nsh/base`'s `OtpInput` |
| A field's label, description, error line | [Field](field.md) around it (or a [Label](label.md) alone) |
| Picking a file (HTML's `type="file"`) | Not supported: NSH has no file input; use the system's file dialog |

## Built on

NSH's host element `Input` (TSX imports it from `nsh/base`; Rust's is nsh-core's `element::input()`; natively AppKit,
UIKit, EditText, Win32, GTK or the browser's `<input>`). `nsh/base` has no styled text field component, and its
`NumberInput` uses this element directly; this library wraps it the same way. The component's root is the `input()`
element itself, with no view around it, so `class` / `style` land on the field, one element. A field with a clear
button is the exception ([Clear button](#clear-button)): a frame that draws the look is its root, around the input.

What the host element already does, and this library does **not** reimplement:

- Editing: the caret, the selection, input method composition (a `value` set during one is held natively and applied when
  it ends), undo, copy and paste, drag selection, the platform's edit menu, spell checking, autofill.
- Control: each native edit carries an edit count, and a `value` from the app applies only when based on the latest edit,
  so fast typing never jumps back.
- Keyboard, focus and screen readers: see [Accessibility](#accessibility).
- Software keyboards: `keyboardType`, `returnKeyType`, `autoCapitalize`, `autoCorrect`; a field in a scroll view moves
  clear of the keyboard natively.

This library adds only the look (tokens), `size`, `invalid`'s look and accessibility state, and `disabled` as a whole
(as `NumberInput` does: `readonly` and `disabled` set together, so the field neither edits nor takes focus, and
`disabled:` applies).

## API

### Props

| TSX | Rust (field / setter) | Type | Default | Notes |
|---|---|---|---|---|
| `value` | `value` | `string` / `Prop<Option<SharedString>>` | — | The controlled value: when set, the app owns it, `onChange` reports edits and the app sets them back. Unset, the field is uncontrolled and starts from `defaultValue`. Which of the two a field is is read when made (as `nsh/base`'s `NumberInput`): one made without `value` ignores a `value` given later, one made with it shows an empty field once it is taken away, and debug builds warn of either. Data that comes later starts as `""`, not unset |
| `defaultValue` | `default_value` | `string` / `SharedString` | `""` | The first value of an uncontrolled field |
| `placeholder` | `placeholder` | `string` | — | Shown while empty (the app's words) |
| `size` | `size` | `"xs" \| "sm" \| "md" \| "lg"` / `Size` | `"md"` | [Variants and sizes](#variants-and-sizes) |
| `variant` | `variant` | `"default" \| "unstyled"` / `InputVariant` | `"default"` | `"unstyled"` leaves the frame to what is around the field: [Variants and sizes](#variants-and-sizes). Read when made: who draws the frame stays so for the field's life (the whole field look, its states included, is bound or left out once) |
| `disabled` | `disabled` | `boolean` | `false` | No editing, no focus, out of the Tab order; look under [States](#states) |
| `readonly` | `readonly` | `boolean` | `false` | Focusable, selectable and copyable, not editable; looks as at rest |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks reject the value: a red edge, a red ring while focused; screen readers say invalid (`accessibilityState.invalid`, so `aria-invalid:` classes apply) |
| `masked` | `masked` | `boolean` | `false` | A password field (HTML's `type="password"`) |
| `keyboardType` | `keyboard_type` | NSH's `KeyboardType` | `"default"` | The software keyboard (`email-address`, `url`, `phone-pad`, ...), passed through |
| `returnKeyType` | `return_key_type` | NSH's `ReturnKeyType` | the platform's (`"default"`) | Passed through |
| `submitBehavior` | `submit_behavior` | NSH's `SubmitBehavior`: `"blurAndSubmit"` \| `"submit"` | `"blurAndSubmit"` | What Return does, passed through: `onSubmit` and the field gives up the focus, or `"submit"`: `onSubmit` and it keeps the focus (a field that takes one entry after another: tags, a chat line). Named and typed as `nsh/base`'s and [Textarea](textarea.md)'s (`"newline"` is for a field of several lines: a single line submits) |
| `autoCapitalize` | `auto_capitalize` | NSH's `AutoCapitalize` (Rust: `Option<AutoCapitalize>`) | the platform's | Passed through; set only when given when the field is made |
| `autoCorrect` | `auto_correct` | `boolean` (Rust: `Option<bool>`) | the platform's | Passed through; set only when given when the field is made |
| `autoComplete` | `auto_complete` | NSH's `AutoComplete` names (Rust: `AutoComplete`, wrapping NSH's `AutoFill`; `.auto_complete(AutoFill::Email)`) | the platform's | What autofill offers (a user name, a password, an email, ...), passed through as the host's `auto_fill` |
| `maxLength` | `max_length` | `number` (Rust: `Option<u32>`) | — | Passed through; set only when given when the field is made |
| `autoFocus` | `auto_focus` | `boolean` | `false` | Passed through; ignored while `disabled` |
| `selectTextOnFocus` | `select_text_on_focus` | `boolean` | `false` | Passed through. Without it a focus selects no text: a `Label`'s or an addon's press and `focus()` put the caret at the end on macOS (AppKit's own select-all undone) and leave it where it was elsewhere |
| `pasteBehavior` | `paste_behavior` | NSH's `PasteBehavior`: `"insert"` \| `"report"` | `"insert"` | Whether a paste inserts its text, passed through. With `"report"` nothing is inserted: the app does what it wants with `onPaste`'s content (`insertText` on the ref puts text in) |
| `pasteMaxSize` | `paste_max_size` | `number` (Rust: `Option<u64>`) | — (every file is read) | Pasted files larger than this many bytes are not read: `onPaste` lists them in `tooLarge`. Passed through; set only when given when the field is made |
| `accessibilityLabel` | `accessibility_label` | `string` | — | The name screen readers say. **Set it even with a visible label**: NSH has no labelledby between elements (G1 under [NSH gaps](#nsh-gaps)) |
| `role` | `role` | `AccessibilityRole?` | the text field's | What it is for screen readers when it is more than a text field: `"combobox"` for a field that drives a list of results ([A field that drives a list](#a-field-that-drives-a-list)), `"search"` for a search field. Read when the field is made |
| `expanded` | `expanded` | `boolean?` | — | Whether the list it drives is shown (`aria-expanded`); when set, the field is announced as one that opens a popup. It is the field's `accessibilityState.expanded` (see [A field that drives a list](#a-field-that-drives-a-list)). It draws nothing |
| `cleanable` | `cleanable` | `boolean` (Rust: `Option<bool>`) | `input-clear-button-visible` (no button) | A button at the field's end that clears its text: [Clear button](#clear-button). Left out, the host's convention decides. Read when the field is made; not drawn in an `InputGroup` or with `variant="unstyled"` |
| `class` | `class` | `string` | — | The root's (the field's) Tailwind classes, merged last, over the component's. With a clear button, the root is the frame |
| `style` | `style` | `StyleProp<InputStyle>` / `InputPartStyle` | — | The root's inline style, over `class`; takes `placeholderColor`, `caretColor`, `selectionColor`. With a clear button, the root is the frame: those go in `inputStyle` |
| `inputTestID` | `input_test_id` | `string` | — | With a clear button, the id UI tests find the text input by (`testID` is the frame's); unused without one. Read when the field is made |
| `inputClass` / `inputStyle` | `input_class` / `input_style` | `string` / `InputPartStyle` | — | With a clear button, the text input inside the frame, after the library's look; `inputStyle` takes `placeholderColor`, `caretColor`, `selectionColor`. Unused without one (the root is the input) |
| `clearButtonClass` / `clearButtonStyle` | `clear_button_class` / `clear_button_style` | `string` / `Style` | — | The clear button, after its own look |

No `type` prop: what HTML tells apart with `type` is separate props in NSH (`masked`, `keyboardType`,
`autoComplete`), under NSH's names.

### Events

| TSX | Rust (`InputEvent` variant / setter) | Data | Notes |
|---|---|---|---|
| `onChange` | `Change(String)` / `.on_change(move \|value: &String\| ..)` | `{ value }` | Every edit |
| `onSubmit` | `Submit(String)` / `.on_submit(..)` | `{ value }` | Return (per `returnKeyType`); a Return that commits an input method's composition does not count |
| `onFocus` | `Focus` / `.on_focus(..)` | — | The field took the keyboard focus |
| `onBlur` | `Blur` / `.on_blur(..)` | — | The field lost the keyboard focus |

| `onKeyPress` | `KeyPress(String)` / `.on_key_press(move \|key: &String\| ..)` | `{ key }` | Before the text changes: the typed text, `Backspace`, `Enter` (and `Escape`, `ArrowUp`, `ArrowDown` where the platform's field reports them). The host's notification; it prevents nothing (see [Keys](#keys)) |
| `onPaste` | `Paste(InputPasteEvent)` / `.on_paste(move \|e: &InputPasteEvent\| ..)` | `{ text, html, files, tooLarge, uris }` | The user pasted, before the `onChange` of the text it inserts: the text (and its HTML), files with their bytes (a screenshot: `{ name, type, size, data }`), the files over `pasteMaxSize` (`{ name, type, size }`), local files' `file:` URLs |
| `onSelectionChange` | `SelectionChange { start, end }` / `.on_selection_change(..)` | `{ start, end }` | The selection or the caret moved (UTF-16 units; a caret when equal) |
| `onCompositionChange` | `CompositionChange { composing, text }` / `.on_composition_change(..)` | `{ composing, text }` | An input method's composition started, changed or ended: `text` is what is being composed, empty once it ends. The committed text reaches `onChange` first |
| `onContentSizeChange` | `ContentSizeChange(Size<Points>)` / `.on_content_size_change(..)` | `{ size }` | The size of the text changed (`{ width, height }`) |
| `onCaretMove` | `CaretMove(InputCaretEvent)` / `.on_caret_move(move \|e: &InputCaretEvent\| ..)` | `{ bounds, pageBounds }` | The caret moved, with the selection or as the text scrolled or wrapped again: where it is, in the field (`bounds`) and in the root view it is in (`pageBounds`), to place what opens at it (an `@` mention's suggestions). NSH's `CaretEvent` |

These are the host element's events under its names and with its payloads, passed through as they come: a chat
field sends on Return unless a composition is going on, a search field empties on Escape, a field takes a pasted
image. In Rust a variant with named fields hands the listener the event (`InputEvent::SelectionChange { start, end }`).
`onSelectionChange`'s payload is the host field's exactly, `{ start: number; end: number }` (a test compares the
declarations), so a controlled selection added later can pair with it without changing its shape. `InputPasteEvent`,
`InputPastedFile`, `InputUnreadFile` and `InputCaretEvent` are `#[non_exhaustive]` (api-design.md X5): read their
fields in Rust, do not build them, so a field NSH's `PasteEvent` or `CaretEvent` gains can be added.
Not passed through yet: the controlled `selectedRange` (the ref's `setSelection` sets one).

### Keys

A listener cannot stop a key in NSH: the platform decides what a key does before the app hears of it, and a focused
text field owns its keys (a view's `captureKeys` and `onKeyDown` do not reach it, so the field has neither).

- `onKeyPress` tells the app what was typed, after the fact: enough to note a key, not to replace what it does.
- What Return does is declared: `submitBehavior` (whether the field keeps the focus after `onSubmit`), as on a
  [Textarea](textarea.md).
- A key the app takes over while the field has the focus (Escape emptying a search field, the arrows moving
  through a list of suggestions) is a binding of `nsh/keymap` (`keymap.bind`, Rust `on_key`) set to fire while a
  text field has the focus (its `when` option). The platforms ask the app's bindings before the field, so it runs
  instead of the field's default.
- Escape in a field inside a `Dialog`, `Sheet` or `AlertDialog` is the dialog's: one Escape closes it (or reports
  `onCancel` with `closeOnEscape={false}`) instead of only leaving the field, NSH's order elsewhere
  ([Dialog](dialog.md)'s Decisions 14). The field binds it while it has the focus there, before an app's own
  binding of Escape; a composition keeps it, and a popup open above the dialog closes first.

### Ref

TSX: `ref={email}` (NSH's ref form) gives an `InputRef`, into a variable (`let email: InputRef | undefined`) or a
signal (`const email = signal<InputRef>()`); Rust: a `ComponentRef<Input>` (`component_ref::<Input>()`), whose
`api::<InputApi>()` has the methods. A [Label](label.md) placed before its field reads the ref before the field sets
it, so it takes a signal (`htmlFor={email()}`): see Label's API.

| Method | Notes |
|---|---|
| `focus()` | Takes the focus (showing the software keyboard); does nothing while `disabled` |
| `blur()` | Gives up the focus |
| `setSelection(start, end)` | The selection in UTF-16 indices, as the host's |
| `insertText(text)` | Inserts at the caret, as the host's |

### A field that drives a list

A field whose text filters a list the app draws under it (a command palette, a list of suggestions while typing)
keeps the keyboard focus while the arrow keys move a highlight in the list. For screen readers that is WAI-ARIA's
combobox, and the field takes its four parts, as `nsh/base`'s own `Combobox` and `Command` set them on the host field:

- `role="combobox"`;
- `expanded`: whether the list is shown;
- `accessibilityControls`: the list (a view with the `listbox` role);
- `accessibilityActiveDescendant`: the highlighted row (a view with the `option` role), or none. It may be rendered
  after the field (a virtualized list's row).

`role` and `expanded` are the component's props. `accessibilityControls` and `accessibilityActiveDescendant` are the
host field's own props (`ViewRef | null`), which reach it as they are, as every host prop reaches the root (the root
is the field): the component does not declare them, so they keep the host's names and types. In Rust a component's
element takes no host accessibility props, so a Rust app cannot give these two yet (G8).

`expanded` is the field's `accessibilityState.expanded`, and `hasPopup` while it is set. The field sets its
`accessibilityState` itself, with `invalid`, so one state is set in one place: give `expanded`, not an
`accessibilityState` of the app's (whose `expanded` the library's would not see).

The list, its rows, the highlight and the keys are the app's: the field draws nothing for them. An app that only
needs a list of choices uses [Combobox](combobox.md) or [Select](select.md), which do all of it.

The names are NSH's, as its elements and `nsh/base`'s components have them: `role`, the state word `expanded` (a
component's state is a prop of its own, not an `accessibilityState` object), `accessibilityControls` and
`accessibilityActiveDescendant`.

### Inside a `Field`

A [Field](field.md) around it hands it its `invalid` and `disabled` (or'ed with its own: a field cannot enable an
input the app disabled), and its `FieldError` while that shows, else its `FieldDescription`, as what describes it for
screen readers. Its `FieldLabel` focuses it. Outside a `Field` nothing changes.

### Inside an `InputGroup`

An [InputGroup](input-group.md) around it draws the frame (edge, fill, shadow, ring) and sets the size: the field then
draws none of its own, is transparent, takes the group's `size` (its own is not read), fills the room the addons
leave, and keeps `input-group-gap` toward an addon beside it (the field's padding toward the frame's edge). Its focus,
`invalid` and `disabled` draw the frame and reach the group's buttons; an `InputGroupPasswordToggle` in the group shows a
`masked` field while pressed. Outside a group nothing changes.

### Masked

A field made with `masked` keeps the last selection it saw and sets it again on the next frame when `masked` changes
while it has the focus: a platform may rebuild its field to show or hide the text (AppKit's secure and plain fields are
separate classes), which would put the caret at the end ([InputGroup's G3](input-group.md#nsh-gaps)).

### Clear button

With `cleanable` (or, left out, `input-clear-button-visible` set to 1 by the host: iOS's and Windows' text fields have
one, macOS's and the web's do not), a square button with a cross sits at the field's end, as `Combobox`'s and
`Select`'s clear buttons do (`field-button-*`, the ghost button's hover, the cross in
`input-clear-button-foreground`). It shows while the field holds text and takes edits: not while it is empty,
`disabled` or `readonly`.

- A press reports `onChange` with `""`. A controlled field empties when the app sets that back; an uncontrolled one at
  once.
- The button takes no focus, so the keyboard stays in the field; screen readers name it "Clear" (`labels`).
- The field is then a frame (the root, with the field look and its focus ring while the input inside has the focus)
  around a transparent input and the button. `class` / `style` / `testID` land on the frame; the input's text styles
  go in `inputClass` / `inputStyle`, its test id in `inputTestID`. Without the button, nothing changes: the root is the input.
- A host that sets `input-clear-button-visible` to 1 gives the button, and so the frame, to every field that leaves
  `cleanable` out: its `testID`, `class` and `style` then land on the frame. A field whose UI tests type into what
  `testID` finds, or whose classes style the text, says `cleanable={false}` or gives `inputTestID` / `inputClass` /
  `inputStyle` as well. The ref (`focus()`, `blur()`), the focus and the text field's role and label stay on the
  input either way.
- Not drawn inside an `InputGroup` (whose addons are the place for buttons) or with `variant="unstyled"` (whose frame
  is drawn around it by something else).

### Parts

Without a clear button, the root alone, no `<part>Class` / `<part>Style`. The placeholder, caret and selection colors
are the field's style keys (`placeholderColor` / `caretColor` / `selectionColor`, or the classes `placeholder:text-*` /
`caret-*` / `selection:bg-*`), set in the root's `class` / `style`.

| Part | What | Class / style |
|---|---|---|
| root | The field; with a clear button, the frame around the input and the button | `class` / `style` |
| input | With a clear button, the text input | `inputClass` / `inputStyle` |
| clear button | The clear button | `clearButtonClass` / `clearButtonStyle` |

## Variants and sizes

Two variants:

| `variant` | Look |
|---|---|
| `default` | The field look: edge, fill, shadow, corners, focus ring, the invalid and disabled looks |
| `unstyled` | No frame of its own: no edge, fill, shadow, corners, padding or focus ring, and no invalid or disabled look. It keeps the behavior, the height, the text size and color of its `size`, the placeholder's color, and `w-full` |

`unstyled` is for a field whose frame something else draws: a search bar, a command palette's first row, a message
box with buttons under the text. That frame shows the states the field no longer does: the focus
(`focus-within:` classes on it), invalid and disabled. Screen readers get the field's states as before. Inside an
`InputGroup` the group draws the frame either way and `variant` changes nothing; reach for the group first when its
addons fit (it brings the focus ring and the states), and for `unstyled` when the frame is the app's own.

All four sizes; height, text size and horizontal padding change together:

| `size` | Height (pointer / touch) | Text (pointer / touch) | Horizontal padding | For |
|---|---|---|---|---|
| `xs` | 24 / 32 (`control-height-xs` / `-touch-xs`) | 12 / 14 | 8 (spacing × 2) | Editing in a table cell, a filter in a toolbar |
| `sm` | 28 / 36 | 14 / 14 | 10 (spacing × 2.5) | Compact forms, sidebars |
| `md` | 32 / 40 | 14 / 16 | 12 (spacing × 3) | The default |
| `lg` | 36 / 48 | 16 / 16 | 12 (spacing × 3) | Roomier forms; with a pointer, `h-9 px-3 text-base` |

The default `md` is 32, as tall as Button's `md` (medium desktop density,
gpui-kit's Design Guides). For 36 use `size="lg"`, or `control-height: 36` in the theme. An Input and a
Button of the same `size` line up in a row. Text of 16 on touch screens at `md` / `lg` is conventions.md's rule (iOS
Safari zooms the page into fields with smaller text).

Width: `w-full min-w-0` (fills its parent, shrinks in a flex row); a fixed width goes in `class`. Every size
uses `input-radius` (Button's step; if P0's Button gives `xs` a smaller radius, Input follows the same rule). One line of
text is centered vertically in the fixed height, with no line height set.

## States

Foundation's **field look** draws the states (built in P0, conventions.md "Appearance"); this component hands it `size`,
`invalid`, `readonly`, `disabled` and the focus. The table is the result with the default tokens, and what the gallery
and the screenshots are checked against:

| State | Edge | Fill | Shadow / ring | Other | Classes |
|---|---|---|---|---|---|
| Rest | `input-border-width` (1) in `input-border` | `input-background` (light: transparent; dark: `input` at 30%) | `input-shadow` = 1 (`xs`) | Text `input-foreground`, placeholder `input-placeholder-foreground` | `border border-input bg-transparent shadow-xs dark:bg-input/30 placeholder:text-muted-foreground` |
| hover | Unchanged (no hover state: the edge already says where the field is) | Unchanged | Unchanged | The I-beam cursor (native) | none |
| focus-visible | `input-border-focus` (`ring`) | Unchanged | A ring of `input-ring-width` (3) in `input-ring` (`ring` at 50%), outside the box, over the `xs` shadow; inside the edge with `ring-inset` in `class`, for a field flush with a clipping edge (conventions.md "Drawing") | Touch: the edge color only, no ring | `focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50` |
| invalid | `input-border-invalid` (`destructive`) | Unchanged | No ring while unfocused | Screen readers say invalid | `aria-invalid:border-destructive` |
| invalid + focus-visible | `input-border-invalid` (the red edge wins over `ring`'s) | Unchanged | A ring of 3 in `input-ring-invalid` (= `ring-invalid`: `destructive` at 20%, 40% in dark); none on touch | — | `aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40` |
| readonly | As at rest | As at rest | As focus-visible while focused | Focusable, its text selectable and copyable, not editable | none |
| disabled | As at rest | As at rest | No ring (no focus) | `opacity-disabled` (0.5) over all, the arrow cursor | `disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50` |

Notes for this component:

- Precedence, later wins: rest < focus-visible < invalid < disabled. Invalid changes only the colors of the edge and the
  ring; the ring still shows only while focused.
- An NSH field is `focus-visible` whenever it is focused (a click included), so clicking into a field with a pointer shows
  the ring, as in a browser.
- The ring is drawn outside the box and takes no layout. A field against the edge of a scroll view, a dialog's body or an
  `overflow-hidden` container gets its ring clipped (seen in real apps): the container leaves `ring-width` of padding,
  and the gallery has an edge case to check it.
- Transitions: the edge color, the fill and the shadow / ring transition over `duration`, none with reduced motion.
  NSH groups transitions by colors and shadows, which cannot be split, so the edge and the ring transition together.
- Selection: a `selection:bg-primary selection:text-primary-foreground` look is not possible. NSH sets only the
  selection's fill, not the selected text's color, and each platform adds its own alpha (Android 55%, Linux 30%, iOS a
  tint), so copying it would put dark text on a dark fill in light mode. **`selectionColor` is left unset: the
  platform's selection** (G4 under [NSH gaps](#nsh-gaps)). Textarea sets none either.
- Caret: the platform's; this library sets none.
- Loading: a field has no loading state; an asynchronous check's spinner belongs in an
  [InputGroup](input-group.md)'s addon.

## Pointer and touch

| | Pointer (desktops, the desktop web) | Touch |
|---|---|---|
| Height | `control-height-*`: 24 / 28 / 32 / 36 | `control-height-touch-*`: 32 / 36 / 40 / 48 |
| Text | 12 / 14 / 14 / 16 | 14 / 14 / 16 / 16 |
| Hit area | The field's box | Below `touch-target` (44) the field gets a vertical hit slop (`hitSlop` = (44 − height) / 2 above and below, none at the sides, so fields side by side keep their own presses); the look is unchanged |
| Focus | The edge in `ring` and a 3pt ring | The edge color only, no ring (as iOS's and Android's system fields; an iPad with a hardware keyboard too) |
| Cursor | The I-beam (native); the arrow while disabled | — |

The pointer / touch values come from foundation's `pointer_touch` derivation. The software keyboard, moving clear of it
and the edit menu are native; this library does not touch them.

## Accessibility

All from the host element; this library adds only the `invalid` state and the `disabled` handling.

- Keyboard: an editable field is always a Tab stop; Return raises `onSubmit` per `submitBehavior`; editing keys belong to
  the field, and an ancestor's shortcuts never take them. A disabled field is no Tab stop.
- Focus: `focus-visible:` **always matches a focused editable field** (NSH's rule: a field shows its focus whether it was
  clicked or tabbed into), so the focus ring hangs on `focus-visible:`, with no keyboard / pointer split.
- Screen readers: the text field role, the value, `accessibilityLabel`; `invalid` maps on every platform (macOS
  `AXInvalid`, Windows `IsDataValidForForm`, AT-SPI's invalid entry, Android `setContentInvalid`, the web's
  `aria-invalid`, iOS in the value); `disabled` reads as dimmed.
- A field that drives a list: `role`, `expanded`, `accessibilityControls` and
  `accessibilityActiveDescendant` reach the host field ([A field that drives a
  list](#a-field-that-drives-a-list)); without them nothing changes.
- Name: `accessibilityLabel`, which the app sets even when a visible [Label](label.md) names the field (G1).

## Tokens

Named per tokens.md. These are every knob of the field look; Textarea reads the same ones (no `textarea-border` and the
like), so changing `input-border` in a theme changes both; to change one, use a `ThemeScope` or `class`. For a token
whose pointer and touch values differ, an app changes the touch value alone with `<name>-touch`.

Generated from the code's declarations (`foundation::field`; `NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a
test keeps it current. Values are those of `nsh/base`'s default theme.

<!-- tokens:input -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `input-radius` | length | `radius-md` | 8 |
| `input-height-xs` | length | `pointer_touch(control-height-xs, control-height-touch-xs)` | 24 (touch 32) |
| `input-height-sm` | length | `pointer_touch(control-height-sm, control-height-touch-sm)` | 28 (touch 36) |
| `input-height-md` | length | `pointer_touch(control-height-md, control-height-touch-md)` | 32 (touch 40) |
| `input-height-lg` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `input-padding-x-xs` | length | `spacing × 2` | 8 |
| `input-padding-x-sm` | length | `spacing × 2.5` | 10 |
| `input-padding-x-md` | length | `spacing × 3` | 12 |
| `input-padding-x-lg` | length | `spacing × 3` | 12 |
| `input-font-size-xs` | length | `pointer_touch(text-control-xs, 14)` | 12 (touch 14) |
| `input-font-size-sm` | length | `pointer_touch(text-control-sm, 14)` | 14 |
| `input-font-size-md` | length | `pointer_touch(text-control-md, 16)` | 14 (touch 16) |
| `input-font-size-lg` | length | `pointer_touch(text-control-lg, 16)` | 16 |
| `input-border-width` | length | `border-width` | 1 |
| `input-border` | color | `input` |  |
| `input-border-focus` | color | `ring` |  |
| `input-border-invalid` | color | `destructive` |  |
| `input-background` | color | `light_dark(transparent, input × 30%)` |  |
| `input-foreground` | color | `foreground` |  |
| `input-placeholder-foreground` | color | `muted-foreground` |  |
| `input-clear-button-visible` | number | `0` | 0 |
| `input-clear-button-foreground` | color | `input-placeholder-foreground` |  |
| `input-ring` | color | `ring × ring-opacity` |  |
| `input-ring-invalid` | color | `ring-invalid` |  |
| `input-ring-width` | length | `ring-width` | 3 |
| `input-shadow` | number | `1` | 1 |
<!-- /tokens -->

The touch text sizes 14 / 16 are fixed values outside the `text-control` seed: tokens.md has no semantic token for
touch text sizes, so they live in these derivations; a theme changes them as `input-font-size-md-touch` and so on.
Disabled uses the semantic `opacity-disabled` directly, with no component token (as Button). `input-background` is
transparent in light and `input` at 30% in dark; `input-ring` is `ring` at `ring-opacity` (50%); `input-ring-invalid` is
`ring-invalid` (`destructive` at 20%, 40% in dark).

Other tokens it reads: `touch-target` (the hit slop) and `shadow`.

## Examples

TSX:

```tsx
import { signal, View } from "nsh";
import { Input, type InputRef, Label } from "nsh-longbridge";

function EmailField() {
  const email = signal("");
  const invalid = () => email().length > 0 && !email().includes("@");
  const field = signal<InputRef>();
  return (
    <View class="gap-2">
      <Label htmlFor={field()}>Email</Label>
      <Input
        ref={field}
        value={email()}
        onChange={({ value }) => email.set(value)}
        placeholder="name@example.com"
        keyboardType="email-address"
        autoComplete="email"
        autoCapitalize="none"
        invalid={invalid()}
        accessibilityLabel="Email"
      />
    </View>
  );
}

// Sizes, a password, read-only, disabled
<Input size="sm" placeholder="Filter" />
<Input masked autoComplete="password" accessibilityLabel="Password" />
<Input readonly value={accountId()} accessibilityLabel="Account ID" />
<Input disabled value="Read from server" />
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{Input, Size, input, label};

fn email_field() -> impl IntoElement {
    let email = signal(String::new());
    let invalid = move || email.with(|e| !e.is_empty() && !e.contains('@'));
    let field = component_ref::<Input>();
    view()
        .gap_2()
        .child(label().html_for(field).child("Email"))
        .child(
            input()
                .component_ref(&field)
                .value(move || Some(email.get().into()))
                .on_change(move |value: &String| email.set(value.clone()))
                .placeholder("name@example.com")
                .keyboard_type(KeyboardType::EmailAddress)
                .invalid(invalid)
                .accessibility_label("Email"),
        )
}

// A size
input().size(Size::Sm).placeholder("Filter")
```

An app that needs the rest of the host element (`selectedRange`, `onCaretMove`, ...) uses `nsh/base`'s `Input`
with styles of its own for now; whether TSX exports the field look (`fieldLook`) is decided after P1 is built.

This library's `Input` and `nsh/base`'s `Input` share a name; an app using both aliases one, per conventions.md
(`import { Input as BaseInput } from "nsh/base"`). Likewise in Rust, `nsh_longbridge::input` and nsh-core's
`element::input` share a name: do not glob-import both.

## NSH gaps

- **G1 No labelledby between elements.** NSH has no relation by which one element names another for screen readers (its
  own API naming doc says so). Workaround: the app sets the Input's `accessibilityLabel` to the visible Label's text;
  the docs and the gallery examples all do. How Label handles it: [label.md](label.md).
- **G2 A ref reaches a component's methods only through JS.** A TSX ref is `{ node, focus, … }`; Rust reaches the
  methods of a `ComponentRef` (`api::<InputApi>()`), but not those of a component from its host node, which a TSX ref
  passed as a prop gives. So each field registers itself under its host while mounted (`foundation::field_ref`, keyed
  by `Scope::__host()`, which NSH marks hidden), and `Label`'s `htmlFor` finds the field there. If NSH let Rust reach a
  component's API from its node, the registry could go.
- **G4 The selection takes only a fill.** The selected text's color cannot be set, the selection's alpha differs per
  platform, and iOS tints the selection and the caret with one color. Workaround: `selectionColor` is left unset (the
  platform's); an app that wants its brand color sets it in `style`.
- **G5 A Rust component cannot hand JS a `File`.** The host element's `onPaste` gives TSX its files as `File`s; a
  component's event carries plain values. So `onPaste`'s `files` are `{ name, type, size, data }` with `data` a
  `Uint8Array` (`new File([f.data], f.name, { type: f.type })` makes one). If NSH let a component's event carry a
  `File`, they would be `File`s as the host's.
- **G6 A component cannot tell whether an event is listened to.** The field listens to all of its host element's
  events to pass them on, so a paste reads the clipboard's files (up to `pasteMaxSize`) whether or not the app has
  an `onPaste`.
- **G7 A key's default cannot be prevented per field.** NSH has no veto in a key listener, and its capture rule
  (`captureKeys`) leaves a focused text field its keys. Workaround: `nsh/keymap` bindings that fire while a text
  field has the focus ([Keys](#keys)). A capture rule a text field honors would let the field take a `captureKeys`
  of its own.
- **G8 A Rust app cannot name the list and its row.** `accessibilityControls` and `accessibilityActiveDescendant` are
  host props (`ViewRef | null`, an `ElementTarget` in Rust). TSX gives them to `Input` and they reach the field, but in
  Rust a component's element takes no host accessibility props, and a host element takes these two from an
  `ElementRef` only, with no form for the `ElementTarget` a component's prop holds (as `accessibilityDescribedBy`
  has). So `Input` cannot declare them with the host's type and pass them on, and does not declare a type of its
  own (api-design.md R1). Workaround: a Rust app that needs them builds the field on `nsh/base`'s `Input` with this
  library's field classes. With such a form in NSH, `Input` declares both as `Option<ElementTarget>` (an addition).

## Decisions

Settled in the 2026-11-26 review:

- Text on touch screens: 16 at `md` / `lg`, 14 at `xs` / `sm`.
- The focus ring is drawn outside the box; on touch screens only the edge color changes, with no ring.
- Textarea shares the `input-*` tokens.
- Fields have no hover state.
- The field look is built in foundation (P0); this spec refers to it and keeps the token table.
- `readonly` is a state. TSX's `fieldLook` is not exported yet.
- The clear button is `nsh/base`'s `cleanable` (as `Combobox`'s and `DatePicker`'s), optional so a host's convention
  (`input-clear-button-visible`) decides when it is left out and a screen that needs one (a search or filter field)
  turns it on whatever the host's convention (api-design.md D6, a screen's choice); off by default, so a field looks
  as it did. It empties
  the field through its value (`onChange("")`), not an empty `insertText`, which NSH does not define. With it the root
  is a frame, as `NumberInput`'s, so `class` / `style` still land on what draws the look.
