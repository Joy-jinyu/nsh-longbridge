# ToggleGroup

Status: implemented (P3).

A row of toggles that holds one value or several: an alignment (left, center, right), a view switcher, a set of
formatting options, a segmented control. Its items take [Toggle](toggle.md)'s look; the behavior is `nsh/base`'s
`ToggleGroup` and `Toggle`.

## Usage

- One of a few options shown as buttons, applied at once: text alignment, list or grid view, light / dark / system,
  a density, a chart's period. `multiple`: several independent options in one row (bold, italic, underline).
- Search terms: toggle group, segmented control, segmented buttons, button group, radio buttons as buttons, view
  switcher, alignment buttons.

## When not to use

| Need | Use instead |
|---|---|
| Switching between views of a page, each with its content | [Tabs](tabs.md) |
| One of a set in a form, with labels and descriptions | [RadioGroup](radio-group.md) |
| Many options | [Select](select.md) |
| Buttons that act, not options | Buttons in `nsh/base`'s `Toolbar` |
| One option on or off | [Toggle](toggle.md) |
| The system's segmented control on phones | `nsh/mobile`'s `SegmentedControl` |

## Built on

`nsh/base`'s `ToggleGroup` and `Toggle` (`crates/nsh-base/src/toggle.rs`, keys in `roving.rs`). `nsh/base`'s group
holds no value: each toggle is told whether it is pressed and reports its press. This library adds around them: the
value (one or several, controlled or not), the variant and size handed to the items,
the gap or the joined look, and the items' look (Toggle's).

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Keyboard | Where pressables take the focus (macOS, the web): the group is one Tab stop, at the first pressed toggle (else the first enabled); Left / Right and Up / Down move the focus around the ends, Home / End to the ends, past disabled toggles, **without pressing** (WAI-ARIA's toolbar pattern); Space and Return press the focused toggle |
| Presses | Each toggle's press, from the pointer, touch, the keyboard and screen readers |
| Disabled | The group's `disabled` disables every toggle |
| Accessibility | The group a `toolbar` (a `group` inside a `Toolbar`, whose stop it then shares); each toggle a `button` with its pressed state |
| Toolbars | Inside `nsh/base`'s `Toolbar`, its toggles join the toolbar's items and arrows |

### Implementation

- **`ToggleGroup`** is a `#[component]` whose root is a view around `nsh_base::toggle_group()`: `nsh/base`'s group
  takes no `accessibilityLabel`, and a name or a description set on the component does not reach its toolbar (NSH
  gaps 5), so the root is a `group` named by `accessibilityLabel` (no role without one, unless `invalid`) and described by an enclosing
  [Field](field.md). The root is as wide as its content (`w-fit`) and carries the shape: a joined outline row's
  corners and shadow. Inside it, the toolbar fills it, with `disabled` passed through: a row, centered, the gap. The
  group holds the value (the app's `value`, else its own signal from `defaultValue`) and provides a context to its
  items: the value, the setter that reports `onChange`, `multiple`, `variant`, `size`, `disabled` (or'ed with a
  field's) and the item look (joined, the gap).
- **`ToggleGroupItem`** is the library's [Toggle](toggle.md) drawing (`toggle::draw`: the same root,
  `nsh_base::toggle()`, and the same look), with `pressed` = the value holds its `value`, and a press setting the
  value: without `multiple`, `[value]`, or `[]` when it was pressed (a single group lets its pressed item go); with
  `multiple`, its `value` added or removed. `onChange` is reported only when the value changes. Its `variant` and
  `size` are the group's. An item outside a `ToggleGroup` renders unpressed and logs a warning in development builds
  (as `TabsTrigger`).
- **The joined look** (`spacing` 0): the items' corners and edges depend on their place, from NSH's `first:` / `last:`
  variants on the item's root, as a class made from the tokens (`toggle-radius`, `border-width`) so a scope's values
  reach it (an item wrapped in a view of the app's loses its place: see NSH gaps 1).

## API

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `ToggleGroup` | `<ToggleGroup>` | `toggle_group()` | The row and its value |
| `ToggleGroupItem` | `<ToggleGroupItem>` | `toggle_group_item()` | One option |

`nsh/base` exports a `ToggleGroup` too; an app using both renames one.

### `ToggleGroup`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `multiple` | `multiple` | `boolean` | `false` | Several values; without it one value at most. Read when made: with `role`, it decides whether the row is built on `nsh/base`'s toolbar or its radio group |
| `value` | `value` | `string[]` / `Prop<Option<Vec<SharedString>>>` | Uncontrolled | The pressed items' values (controlled): one at most without `multiple`. The app sets it in `onChange` |
| `defaultValue` | `default_value` | `string[]` | `[]` | The first value while uncontrolled |
| `variant` | `variant` | `"default"` \| `"outline"` (`ToggleVariant`) | `"default"` | The items' look ([Toggle](toggle.md)'s variants) |
| `size` | `size` | `Size` | `"md"` | The items' height, type and icon |
| `spacing` | `spacing` | `number` | `0` | The gap between items in `spacing` units (`2` is 8); `0` joins them into one shape |
| `disabled` | `disabled` | `boolean` | `false` | Every item disabled; or'ed with an enclosing `Field`'s or `FieldSet`'s |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks reject the value (a required choice left empty): the items' edges and rings (States), and announced; or'ed with an enclosing `Field`'s |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the set ("Text alignment") |
| `role` | `role` | `AccessibilityRole \| null` | `null` (a `group` when named) | The root's role. `"radiogroup"`, for a group without `multiple` that always has one value (a filter, a view mode): a radio group and its items radios; see Accessibility. Ignored with `multiple`. Another role is the root's, as on a view. Read when made |
| `children` | `.child(..)` | `ToggleGroupItem`s | — | The items, direct children for the joined look |
| `class` / `style` | `class` / `style` | | | The root (the group around the row), merged last |

Event: `onChange({ value })` (`ToggleGroupEvent::Change(Vec<SharedString>)`, `#[args(value)]`), when the user presses
an item and the value changes (NSH's event name, as the conventions ask). A group that must always have one
value (a segmented control) ignores `[]` (see Examples).

### `ToggleGroupItem`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `string` | — | Its value, unique in its group |
| `disabled` | `disabled` | `boolean` | `false` | This item disabled |
| `accessibilityLabel` | `accessibility_label` | `string` | — | Its name when its content is an icon alone: required then |
| `children` | `.child(..)` | string, elements | — | An icon (the app's), a word, or both, each in a `label` part |
| `class` / `style`, `labelClass` / `labelStyle` | | | | As Toggle's |

No events of its own: the group reports `onChange`. No `variant` or `size` of its own: the group always sets them, so
the items of a row always match.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | A group around `nsh/base`'s toggle group (the row): its name and shape | `ToggleGroup`'s `class` / `style` |
| item | `nsh/base`'s toggle | `ToggleGroupItem`'s `class` / `style` |
| `label` | A text wrapping each of an item's children | `labelClass` / `labelStyle` |

## Variants and sizes

| | |
|---|---|
| Group | A row, items centered, as wide as its items (`w-fit`); gap `spacing × spacing-prop` |
| Item | Toggle's look for the group's `variant` and `size` (heights, type, icons, colors, focus ring, press sink, padding `toggle-padding-x-<size>`); it does not shrink. An icon alone sits in a square: an item apart is one, as a lone Toggle; a joined item keeps the space between its dividers as wide as it is tall (an outline item draws its edges outside it), so every segment of an icon row is the same (gpui-kit's Design Guides: icon-only controls are square) |
| Joined (`spacing` 0) | Items touch. Corners: none, but the first item's start corners and the last item's end corners (`toggle-radius`, 8): the group reads as one shape (gpui-kit's Design Guides: a segmented control's end segments follow the container's corners, its middle segments are square). Outline: no edge at an item's start but the first's, so each boundary has one line; the group carries the `xs` shadow (`toggle-outline-shadow`), the items none |
| Apart (`spacing` > 0) | Each item is a whole Toggle: its own corners, edge and shadow |
| Focus | A focused item is raised above its neighbors, so its ring is not covered |

Corners and edges follow the layout direction (start and end): in a right-to-left layout the first item is on the
right.

Sizes: Toggle's (24 / 28 / 32 / 36, touch 32 / 36 / 40 / 48), Button's heights.

## States

The items take Toggle's states (rest, hover, pressed down, on, focus-visible, disabled), with the group's variant. On
a joined outline group, a focused item turns the edges it draws `toggle-border-focus` (not the start line, which is
its neighbor's), and its ring, raised above the neighbors, goes around all of it. A pressed item turns the edges it
draws `toggle-pressed-border` the same way: its start line stays its neighbor's color, which shows only when a theme
sets `toggle-pressed-border` apart from `toggle-outline-border`. The group itself has
no state but `disabled`, which disables its items (each at `opacity-disabled`), and `invalid`.

While the group is `invalid` (its own, or its [Field](field.md)'s), the edges of `outline` items are
`toggle-border-invalid` (`destructive`), focused or not, and every item's focus ring is `toggle-ring-invalid`
(`ring-invalid`), as a field's. A `default` item has no edge, so it changes only its ring: the error line of the
`Field` says what is wrong. The pressed look stays.

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| Item height | `toggle-height-<size>` | The touch heights |
| Hit area | The item | Below `touch-target` (44): a vertical hit slop only, as Toggle's in a joined group (horizontal slop would take the neighbor's presses); with `spacing` the slop reaches sideways at most half the gap |
| Hover | Yes | No |
| Focus | The ring | The edge only |

## Accessibility

The root is a `group` named by `accessibilityLabel`, around `nsh/base`'s `toolbar` (a `group` inside a `Toolbar`);
items are `button`s with their pressed state; the arrow keys move between them without pressing; Space and Return
press. A single group's items stay toggle buttons by default, not radios, which screen readers announce as pressed
or not (Decisions 2). An app whose set is a form's choice uses `RadioGroup`, which has the radio roles.

With `role="radiogroup"` a single group is drawn the same on `nsh/base`'s `RadioGroup` and `Radio`: the row is a
`radiogroup` named by `accessibilityLabel`, each item a `radio` whose checked state is whether it is the value
("selected, 2 of 3" rather than "pressed"). The keyboard is the radio group's: one Tab stop at the chosen item, the
arrows move to the next item and choose it, Space chooses the focused one. A chosen item cannot be released, so
`onChange` never reports `[]`; the group shows no value only until the first choice. With `multiple` `role="radiogroup"`
is ignored (a set of several values is no radio group) and a debug build warns. Use it for a row that filters or sets
what the page shows and always has one value; a row of independent or releasable options keeps the toolbar. Inside a
[Field](field.md) the group joins it: `disabled`, and its description read with the group (on the root, as the
toolbar takes none: NSH gaps 5). `invalid` is reported on the root (`aria-invalid`), so it is announced with the
group's name; an invalid root is a `group` even without a name.

## Tokens

The group has no tokens of its own: the items read Toggle's ([toggle.md](toggle.md#tokens)), their padding included.

- The joined group's shadow is `toggle-outline-shadow`, its corners `toggle-radius`.
- While `invalid`: `toggle-border-invalid` and `toggle-ring-invalid`.
- Other tokens it reads: `spacing` (the gap), `border-width`, `touch-target`, `shadow`.

## Examples

TSX:

```tsx
import { signal } from "nsh";
import { Icon } from "nsh-icon";
import { AlignCenter, AlignLeft, AlignRight, Bold, Italic, Monitor, Moon, Sun, Underline } from "nsh-icon-lucide";
import { ToggleGroup, ToggleGroupItem } from "nsh-longbridge";

// One value, always one: a press on the pressed item asks for [], which the app ignores.
const appearance = signal("system");

<ToggleGroup
  variant="outline"
  size="sm"
  value={[appearance()]}
  onChange={({ value }) => value[0] && appearance.set(value[0])}
  accessibilityLabel="Appearance"
>
  <ToggleGroupItem value="light" accessibilityLabel="Light"><Icon icon={Sun} size={14} /></ToggleGroupItem>
  <ToggleGroupItem value="dark" accessibilityLabel="Dark"><Icon icon={Moon} size={14} /></ToggleGroupItem>
  <ToggleGroupItem value="system" accessibilityLabel="System"><Icon icon={Monitor} size={14} /></ToggleGroupItem>
</ToggleGroup>

// Several values, uncontrolled, items apart.
<ToggleGroup multiple spacing={2} defaultValue={["bold"]} accessibilityLabel="Text style">
  <ToggleGroupItem value="bold" accessibilityLabel="Bold"><Icon icon={Bold} size={16} /></ToggleGroupItem>
  <ToggleGroupItem value="italic" accessibilityLabel="Italic"><Icon icon={Italic} size={16} /></ToggleGroupItem>
  <ToggleGroupItem value="underline" accessibilityLabel="Underline"><Icon icon={Underline} size={16} /></ToggleGroupItem>
</ToggleGroup>

// Words
<ToggleGroup variant="outline" value={[density()]} onChange={({ value }) => value[0] && density.set(value[0])} accessibilityLabel="Density">
  <ToggleGroupItem value="compact">Compact</ToggleGroupItem>
  <ToggleGroupItem value="default">Default</ToggleGroupItem>
  <ToggleGroupItem value="comfortable">Comfortable</ToggleGroupItem>
</ToggleGroup>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{Size, ToggleVariant, toggle_group, toggle_group_item};

let align = signal(SharedString::from("left"));

toggle_group()
    .variant(ToggleVariant::Outline)
    .size(Size::Sm)
    .value(move || Some(vec![align.get()]))
    .on_change(move |value: &Vec<SharedString>| {
        if let Some(v) = value.first() {
            align.set(v.clone());
        }
    })
    .accessibility_label("Text alignment")
    .child(toggle_group_item().value("left").accessibility_label("Align left").child(align_left_icon()))
    .child(toggle_group_item().value("center").accessibility_label("Align center").child(align_center_icon()))
    .child(toggle_group_item().value("right").accessibility_label("Align right").child(align_right_icon()))
```

### The gallery's `Segmented`

The gallery's local `Segmented` (`gallery/ui/controls.tsx`: Density and Appearance in the shell and the Customize
page) is `nsh/base`'s `ToggleGroup` drawn as a tab list (a muted track, the chosen option raised). It maps to
`ToggleGroup` with one value: `options` become `ToggleGroupItem`s (`label` as children; `icon` as an icon child with
`name` as `accessibilityLabel`), `value` / `onChange` as above, `class` passes through, and its height
(`control-height-sm`) is `size="sm"`. Its look becomes the toggle group's (`variant="outline"`, joined), not the tab
list's: the tab-list look belongs to [Tabs](tabs.md), whose `tablist` role would be wrong for a setting (Decisions 3).

## NSH gaps

1. **The joined look reads the items' places** (`first:` / `last:`). An item the app wraps in a view of its own is
   the first and last child of that view; NSH's `Each` and `If` hand their place on, other wrappers do not. Keep the
   items direct children (or in `Each`). If NSH gave a component its children's count, the group could tell each item
   its place through context instead.
2. **Font weight and cursor are read once** (Button's G2).
3. **String children** (Button's G0).
4. **A shadow on a view without a fill.** The joined outline group carries the `xs` shadow while its items carry
   the fills; a platform that draws a view's shadow from its fill (a layer with no background) may draw none. The
   headless test passes (the group's shadow, with its corners, reaches the drawn tree); the native platforms are to be
   checked by eye. Fallback, if one draws none: the shadow on each item (a faint line of shadow at each boundary).
5. **A component's name and description do not reach `nsh/base`'s toolbar**, and its `ToggleGroup` has no
   `accessibilityLabel`: the root is a named `group` around it, so screen readers meet a group, then the toolbar.
   If `nsh/base`'s group took `accessibilityLabel` (and a described-by), the wrapper would go.
6. **No Home or End with `role="radiogroup"`.** The group is then `nsh/base`'s `RadioGroup`, whose keys are the
   arrows only ([RadioGroup](radio-group.md)'s NSH gaps 7), so the Home and End the toolbar form has go with the role.

## Decisions

Settled in the P3 review:

1. **The value is a list in both forms** (`value: string[]`, `multiple`), as `nsh/base`'s `Combobox` holds its
   value, rather than a `type` switching between a string and a list: one TypeScript type that the Rust props can
   generate, and one name with `Combobox`. A single group's app writes `[x]` and reads `value[0]`.
2. **Items stay toggle buttons for screen readers** (`nsh/base`'s), not radios, even in a single group: the row is a
   set of options applied at once, and a form's choice has `RadioGroup`, which has the radio roles. A single group
   that is a choice all the same (a segmented filter over a list) asks for the radio roles with `role="radiogroup"`:
   the roles differ in behavior too (a radio cannot be released, the arrows choose), so it is the app's to say, not
   something the group infers from `multiple`. It is NSH's `role` prop (`AccessibilityRole | null`), not an enum of
   the library's (api-design.md R2): the items' role follows from the group's (`radio` in a radio group, `button`
   otherwise), and `multiple` keeps the toolbar, as a set of several values is no radio group.
3. **The gallery's Segmented becomes a `ToggleGroup`** (`variant="outline"`, `size="sm"`, joined): no "segmented"
   variant is added: the outline joined row already reads as a segmented control, and a second look would need its
   own tokens.
4. **Logical corners** (start / end), so the joined group mirrors in a right-to-left layout.
5. **`invalid` is on the group, not on a `Toggle`.** A lone toggle holds no form value; a group in a form does (a
   required choice), and reports it as a field does: the look on its items, the state on its root. The tokens are
   Toggle's (`toggle-border-invalid`, `toggle-ring-invalid`), as every other part of an item's look.
