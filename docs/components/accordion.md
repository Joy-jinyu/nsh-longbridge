# Accordion

Status: implemented (P3). Stacked sections that each expand and collapse under a title: one open at a time or
several, divided by lines, each title's chevron turning as its section opens and the section's height growing to its
content.

## Usage

- The questions of an FAQ, the groups of a long settings page, the details of an order under a summary, a filter
  panel's groups.
- `multiple`: sections the user compares or keeps open together (a filter panel); without it, opening one closes the
  one that was open (an FAQ), and an open one closes again when its title is pressed.
- Search terms: accordion, collapsible sections, expandable sections, expander, disclosure, FAQ, show / hide details,
  expand / collapse.

## When not to use

| Need | Use instead |
|---|---|
| Switching between views of one page, one shown at a time and none hidden away | [Tabs](tabs.md) |
| One region the app shows and hides under its own trigger ("Show more") | `nsh/base`'s `Collapsible` |
| A tree of nested items (files, folders) | A tree view |
| Content that must be seen to act (a required field, a warning) | Keep it on the page |

## Built on

`nsh/base`'s `Accordion`, `AccordionItem`, `AccordionHeader`, `AccordionTrigger` and `AccordionPanel`
(`crates/nsh-base/src/accordion.rs`; the panel's reveal is `Collapsible`'s, `collapsible.rs`). `nsh/base` holds the
behavior and draws nothing; this library adds the look: the dividers, the title row with its chevron, the content's
padding and text, and the reveal's timing as tokens.

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Value | The open items' values, the app's; a press reports the next ones (an open item's value leaves, a closed one's joins, or replaces the one open without `multiple`) |
| Keyboard | Each trigger a stop of Tab where pressables take the focus (macOS, the web), in the tree's order; Space and Return press it. No arrow keys between triggers (`nsh/base` binds none) |
| Accessibility | The root a `group`; each title a `heading` (level 3) around a `button` with its `expanded` state, `disabled` while its item or the accordion is; each panel a `region`, hidden from screen readers while closed |
| Reveal | The panel clips its content and its height springs from zero to the content's and back, natively, the items after it moving with it; none with reduced motion; the content leaves the tree once closed |
| Terminal | `▸` / `▾` before each title; this library's look does not apply there |

### Implementation

- **`Accordion`** is `nsh_base::accordion()`, its props passed through and its `onChange` passed on. It provides the
  value to its items, sets the text color (`foreground`) and provides it to the icons inside.
- **`AccordionItem`** is `nsh_base::accordion_item()` with a bottom edge (`border-width` in `accordion-border`) and
  `last:border-b-0`, NSH's `last:` variant, so the last item has none whatever the count. It tells its trigger and
  panel whether it is open (the accordion's value holds its `value`).
- **`AccordionTrigger`** is `nsh_base::accordion_header()` around `nsh_base::accordion_trigger()`: the trigger fills
  the header, a row of the title (each string child in a `label` text, elements beside it) and the chevron at its
  end. The chevron is
  rotated 180° while the item is open, the rotation a transition of `accordion-duration`.
- **`AccordionPanel`** is `nsh_base::accordion_panel()` with `reveal` while `accordion-animate` is not 0, on a spring
  whose response is `accordion-duration` (critically damped: a height does not overshoot), and a view inside it that
  carries the padding and the text style, as `nsh/base` asks (the panel is zero high while closed). `nsh/base`'s
  region clips while it reveals; once an opening has settled (the spring's settle time after the press, at once
  without a reveal) the panel adds `overflow-visible` to it, and drops it the moment the item closes, so the region
  clips only while its height moves (NSH gaps 5).
- An item outside an `Accordion`, or a trigger or panel outside an item, stays closed (`nsh/base`'s behavior).

### Compared with `nsh/base`

| `nsh/base` | Here | Why |
|---|---|---|
| `Accordion` `value`, `multiple`, `disabled`, `onChange({ value })` | Taken as they are | A1. `nsh/base`'s accordion is controlled only, so this one is too: no `defaultValue` (C1) |
| `AccordionItem` `value`, `disabled` | Taken as they are | A1; `value` is required (D2) |
| `AccordionHeader` (and its `level`) | Not a component here: `AccordionTrigger` makes it, level 3 | The common use needs no heading of another level, and one part fewer to write; a `level` can be added later (V2) |
| `AccordionTrigger` `expandedStyle` | Not exposed | The open look is the chevron's turn; an app's own open look goes in `class` with `aria-expanded:` |
| `AccordionTrigger` `accessibilityLabel` | Taken as it is, with `testID` | Both declared so they reach the pressable row inside the heading (R1) |
| `AccordionTrigger` children | `children`, each string in a `label` part, before the chevron | The library draws the chevron (conventions, "Styled parts") |
| `AccordionPanel` | `AccordionPanel` | A1: `nsh/base`'s name (shadcn/ui's `AccordionContent`) |
| `AccordionPanel` `reveal`, `revealSpring` | Not exposed: on, with the spring from `accordion-duration`; `accordion-animate: 0` turns it off | Motion is a token here (conventions, "Motion") |
| `AccordionPanel` `keepMounted`, `accessibilityLabel` | Not exposed | Not needed by the common uses; each can be added later (V2) |

## API

### Components

| Component | TSX | Rust | What it is |
|---|---|---|---|
| `Accordion` | `<Accordion>` | `accordion()` | The stack and its value |
| `AccordionItem` | `<AccordionItem>` | `accordion_item()` | One section: a trigger and a panel |
| `AccordionTrigger` | `<AccordionTrigger>` | `accordion_trigger()` | The section's title row, which opens and closes it |
| `AccordionPanel` | `<AccordionPanel>` | `accordion_panel()` | The section's content, shown while it is open |

`nsh/base` exports components of the same names; an app using both renames one
(`import { Accordion as BaseAccordion } from "nsh/base"`).

### `Accordion`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `string[]` / `Prop<Vec<SharedString>>` | `[]` | The open items' values. The app owns them (`nsh/base`'s accordion is controlled only): it sets them in `onChange` |
| `multiple` | `multiple` | `boolean` | `false` | Several items open at once; without it opening one closes the one open |
| `disabled` | `disabled` | `boolean` | `false` | Every item disabled |
| `children` | `.child(..)` | `AccordionItem`s | — | The items, direct children (the last one has no divider) |
| `class` / `style` | | | | The root, a column, merged last |

Event: `onChange({ value })` (`AccordionEvent::Change(Vec<SharedString>)`, `#[args(value)]`), `nsh/base`'s, when a
trigger is pressed: the open items' values as they would be, before anything changes.

### `AccordionItem`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `value` | `value` | `string` | required | What identifies it in the accordion's `value`: the app's, not its title |
| `disabled` | `disabled` | `boolean` | `false` | Its trigger takes no presses; it stays open or closed as `value` says |
| `children` | `.child(..)` | an `AccordionTrigger` and an `AccordionPanel` | — | |
| `class` / `style` | | | | The item, merged last (`border-b-0` removes its divider) |

### `AccordionTrigger`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `class` | `class` | `string` | — | Tailwind classes of the trigger (the pressable row inside the heading), after its own look |
| `style` | `style` | `Style` | — | The inline style of the trigger, after its own look and classes |
| `testID` | `test_id` | `string` | — | The id UI tests find the trigger by: declared to go to the pressable row, not the heading (R1). Read when made |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers call the trigger when its title has no text that says it: declared to go to the pressable row, not the heading (R1) |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | `string` / `TextPartStyle` | — | The `label` part: the text around each string child |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | `string` / `Style` | — | The chevron (`hidden` hides it) |
| `children` | `.child(..)` | string, elements | — | The title; an element (an icon, a badge) is placed as it is, beside it |

No events: the accordion reports `onChange`. The other host props go to the heading around the trigger.

### `AccordionPanel`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `class` | `class` | `string` | — | Tailwind classes of the content's box (inside the region that clips it), after its own look: `gap-4`, `pb-6` |
| `style` | `style` | `Style` | — | The inline style of the content's box |
| `children` | `.child(..)` | elements, string | — | The content: made as the item opens, released once it has closed. A string child is set in a text, in the content's text style |

### Parts

| Part | What | Customize with |
|---|---|---|
| root | `nsh/base`'s accordion: a column | `Accordion`'s `class` / `style` |
| item | `nsh/base`'s item, with its divider | `AccordionItem`'s `class` / `style` |
| heading | `nsh/base`'s header around the trigger | Host props of `AccordionTrigger` but `class`, `style`, `testID` and `accessibilityLabel` |
| trigger | `nsh/base`'s trigger: the title row | `AccordionTrigger`'s `class` / `style` |
| `label` | A text around each string child of the trigger | `labelClass` / `labelStyle` |
| `icon` | The chevron at the trigger's end | `iconClass` / `iconStyle` |
| region | `nsh/base`'s panel: clips the content while its height moves, not once open | Not exposed |
| content | The content's box, its padding and text | `AccordionPanel`'s `class` / `style` |

## Variants and sizes

One look, no `variant` or `size`: a card around each item, or a denser list, is the app's `class` or scoped tokens.

| Part | Look |
|---|---|
| Item | A bottom edge: `border-width` in `accordion-border`; none on the last item |
| Trigger | A row filling the item: the title (and what the app puts beside it, `spacing × 2` apart) at its start and the chevron at its end, `spacing × 4` apart, aligned to the title's first line; `accordion-trigger-padding-y` above and below; text `accordion-trigger-font-size` (line height from the foundation), `font-weight-medium`, left-aligned and wrapping; corners `accordion-trigger-radius` (the focus ring's) |
| Chevron | `chevron-down`, `icon-size-md` (16), `accordion-trigger-icon-foreground`; turned 180° while open |
| Content | Text `accordion-panel-font-size`, no top padding, `accordion-panel-padding-bottom` below |

## States

| State | Look |
|---|---|
| Open | The chevron turned up (over `accordion-duration`), the content shown, its height growing (a spring of that response) |
| Hover (trigger) | The title's words underlined (pointer only): the `label` parts, a `group-hover:` class on them, not the elements beside them (a badge); none while `accordion-trigger-hover-underline` is 0 |
| Focus-visible (trigger) | A ring of `accordion-trigger-ring`, `ring-width` wide, outside the row; on a touch screen none (the row has no edge) |
| Disabled | The trigger at `opacity-disabled`, no underline, no presses, the arrow cursor kept |

With reduced motion, and while `accordion-animate` is 0, the chevron turns and the content shows at once.

## Pointer and touch

| | Pointer | Touch |
|---|---|---|
| Trigger height | The title's line and `accordion-trigger-padding-y` twice (52 for one line) | The same, above `touch-target` |
| Hover | The underline | None |
| Focus | The ring | None |
| Cursor | The arrow | — |

## Accessibility

- The root is a `group`; each trigger a `button` in a `heading` of level 3, so screen readers move between the items by
  their headings, and say whether each is expanded; a disabled one is announced dimmed.
- Each panel is a `region`, hidden from screen readers while closed. The region has no name (NSH gaps 4): WAI-ARIA names
  it by its trigger with `aria-labelledby`, which NSH does not have.
- The keyboard: Tab moves between the triggers (and into an open panel's controls), Space and Return press.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:accordion -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `accordion-border` | color | `border` |  |
| `accordion-trigger-padding-y` | length | `spacing × 4` | 16 |
| `accordion-trigger-radius` | length | `radius-md` | 8 |
| `accordion-trigger-font-size` | length | `text-sm` | 14 |
| `accordion-trigger-ring` | color | `ring × ring-opacity` |  |
| `accordion-trigger-icon-foreground` | color | `muted-foreground` |  |
| `accordion-panel-font-size` | length | `text-sm` | 14 |
| `accordion-panel-padding-bottom` | length | `spacing × 4` | 16 |
| `accordion-duration` | number | `duration × 4 / 3` | 200 |
| `accordion-animate` | number | `1` | 1 |
| `accordion-trigger-hover-underline` | number | `1` | 1 |
| `accordion-trigger-icon-side` | number | `0` | 0 |
<!-- /tokens -->

- `accordion-duration` is the chevron's turn and the spring's response (a critically damped spring settles in about
  that time); `accordion-animate: 0` turns both off. Neither moves with reduced motion.
- `accordion-trigger-hover-underline` is a host's convention ([tokens.md](../tokens.md), "Host conventions"): the
  title underlines under the pointer as shadcn/ui's does (1, the default), and a host whose own disclosures do not
  underline sets 0. The trigger's hover then shows nothing but the cursor; its focus ring and the chevron are
  unchanged.
- Other tokens it reads: `border-width`, `spacing` (the gap), `icon-size-md`, `font-weight-medium`, `ring-width`,
  `opacity-disabled`, `foreground` (its text).

## Examples

TSX:

```tsx
import { signal } from "nsh";
import { Accordion, AccordionItem, AccordionPanel, AccordionTrigger } from "nsh-longbridge";

const open = signal<string[]>(["shipping"]);

<Accordion value={open()} onChange={({ value }) => open.set(value)} class="w-full max-w-md">
  <AccordionItem value="shipping">
    <AccordionTrigger>What are your shipping options?</AccordionTrigger>
    <AccordionPanel>Standard (5–7 days), express (2–3 days) and overnight.</AccordionPanel>
  </AccordionItem>
  <AccordionItem value="returns">
    <AccordionTrigger>What is your return policy?</AccordionTrigger>
    <AccordionPanel>Returns within 30 days, in the original packaging.</AccordionPanel>
  </AccordionItem>
  <AccordionItem value="support" disabled>
    <AccordionTrigger>How do I reach support?</AccordionTrigger>
    <AccordionPanel>Write to us from the Help menu.</AccordionPanel>
  </AccordionItem>
</Accordion>

// Several open at once.
<Accordion multiple value={filters()} onChange={({ value }) => filters.set(value)}>
  {/* items */}
</Accordion>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{accordion, accordion_item, accordion_panel, accordion_trigger};

let open = signal(vec![SharedString::from("shipping")]);

accordion()
    .value(move || open.get())
    .on_change(move |value: &Vec<SharedString>| open.set(value.clone()))
    .child(
        accordion_item()
            .value("shipping")
            .child(accordion_trigger().child("What are your shipping options?"))
            .child(accordion_panel().child("Standard (5–7 days), express (2–3 days) and overnight.")),
    )
```

## NSH gaps

1. **The last item's divider reads its place** (`last:`). An item the app wraps in a view of its own is the last
   child of that view and loses its divider; NSH's `Each` and `If` hand their place on. Keep the items direct
   children of the accordion (or in `Each`).
2. **Font weight and cursor are read once** (Button's G2).
3. **String children** (Button's G0).
4. **The panel's region has no name.** WAI-ARIA's accordion pattern labels each region by its trigger
   (`aria-labelledby`); NSH has `accessibilityDescribedBy` and `accessibilityControls` but no labelled-by, and the
   library cannot read the text of the app's title to name it. Screen readers announce an unnamed region. When NSH
   adds a labelled-by, the panel points its region at its item's trigger, with no new prop.
5. **A line can be drawn wider than it was measured.** On the web at a device scale above 1, NSH measures a line of
   text a few percent narrower than the browser draws it, so the end of a line that fills its width runs past the
   text's box. NSH's overflow clips both axes or neither (no `overflow-x` / `overflow-y`), and `nsh/base`'s panel
   clips for its reveal, so an open panel would cut the overflowing glyphs. The panel clips only while its height
   moves (Implementation): once open, such a line shows whole; while it opens or closes its end may be cut for that
   moment. Nothing changes when NSH measures text as the browser draws it.

## Decisions

1. **Controlled only** (`value`, no `defaultValue`), as `nsh/base`'s accordion and api-design.md C1: an app keeps the
   open items in a signal, as the examples do. An accordion keeping its own value would be a `defaultValue` and a
   `value: string[] | null`, added later if wanted (V2).
2. **`AccordionPanel`, not `AccordionContent`**: `nsh/base`'s name for the same part (A1).
3. **No `AccordionHeader`**: the trigger makes the heading (level 3). shadcn/ui's trigger does the same; an app that
   needs another level asks for a `level` prop later (V2).
4. **`class` and `style` of the trigger and the panel go to the part the app styles**, not to their host (P1): the
   trigger's to the pressable row inside the heading, the panel's to the content's box inside the clipping region,
   whose height `nsh/base` animates and which takes no padding.
5. **The reveal is a spring, its response a token** (`accordion-duration`, 200), not an eased duration: `nsh/base`
   runs it natively as a layout animation, which takes a spring.
7. **`accordion-duration` is `duration` × 4/3** (200 with the default 150): a height that grows over a section's
   content travels farther than a control's color or a press, so it takes a step longer than `duration`, as
   `dialog-duration` and `selection-bar-duration` (the same ratio) do for a panel that moves in; 200 ms is also
   shadcn/ui's accordion animation. Derived from the seed, it follows a theme's `duration`.
6. **No `Collapsible` in this library.** `nsh/base`'s `Collapsible` draws nothing and takes its content as a slot,
   with the trigger one of the app's children; a library version would only rename it (conventions, "Out of scope"),
   and trigger and content parts of its own would need `nsh/base`'s reveal, which only its own components can use.
7. **The chevron's side is a host's convention** (`accordion-trigger-icon-side`, [tokens.md](../tokens.md), "Host
    conventions"). At the end (0, the default), a chevron down turns up while the section is open: shadcn/ui's
    accordion and Windows' `Expander` draw it this way. At the start (1), a chevron right turns down: macOS's disclosure
    triangles, before the title, as in its outline views and disclosure groups. The row's gap separates the chevron
    from the title: 16 at the end, 8 at the start, and the app's `gap-*` on the trigger at either. Only the chevron
    of the side taken is made, again when a theme changes the side, so an app's `iconClass` (`flex`, `block`) cannot
    show the other one too.
