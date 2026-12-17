# Button

Status: implemented (P0). The look is this library's; the behavior is `nsh/base`'s `Button`.
This is the library's reference component: the others are written the same way.

## Usage

A button runs one action when pressed: submit, save, confirm, cancel, delete, open a menu or a dialog.

Search terms: button, primary button, secondary button, outline button, ghost button, destructive button, link button,
icon button, loading button.

## When not to use

| Need | Use instead |
|---|---|
| Open a URL or an external page | `nsh/base`'s `Link` (the system's link handling; screen readers say "link"). Not a `variant="link"` button |
| Turn a state on or off (bold, mute) | `Toggle` or `Switch` |
| Pick one of a set | `ToggleGroup` or `RadioGroup` |
| A row of icon buttons in a toolbar | Still Button (`variant="ghost" iconOnly`), inside `nsh/base`'s `Toolbar` for arrow-key navigation |
| Say why an action is unavailable | A disabled button takes no focus, so the keyboard never reaches what explains it. A `Tooltip` on it shows under the pointer only ([Tooltip](tooltip.md), "States": no wrapper needed); say it in text beside the button too, or keep it enabled and explain on press |

## Built on

The root is `nsh/base`'s `Button` (`nsh_base::button()`); the library does not reimplement its behavior. It gives:

- Presses from the pointer, touch and the keyboard (Enter or Space while focused), as `onPress` (without the
  press's data: see G4). Inside a `Toolbar` it
  is one of the toolbar's items (arrow-key navigation, disabled with the toolbar).
- `disabled` (no presses, announced as dimmed, `disabled:` styles apply) and `busy` (announced as busy).
- The `button` role (or the `role` given), `selected` for screen readers, `accessibilityLabel` and
  `accessibilityHint`.
- `expanded` and `hasPopup` for screen readers. `hasPopup` is taken as is. `expanded` is `boolean | null` there (left
  out: it opens nothing) and a `boolean` here, which was first the look alone; it is announced while `hasPopup` or
  `expandable` is set, so a button that opens nothing is not announced as collapsed. `expandable` stands for
  `nsh/base`'s `expanded` given without `hasPopup` (a disclosure that shows its content in place).
- `hitSlop`: a larger press area without changing layout or look.
- A Tab stop; `focus-visible:` holds only for keyboard focus.

The library adds the look (tokens), `variant`, `size`, icons, the icon-only form, `loading`, `invalid`, the press
sink, the look of `selected` and `expanded`, and what `nsh/base`'s `Button` does not report: each press's data
(`onPress(e)`'s `PressEvent`) and the focus coming and going (`onFocus`, `onBlur`), heard on its root (see NSH gaps,
G4).

## API

### Props

| TSX | Rust (field / setter) | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"secondary"` \| `"outline"` \| `"ghost"` \| `"destructive"` \| `"link"` (`ButtonVariant`) | `"default"` | The look; see Variants |
| `size` | `size` | `"xs"` \| `"sm"` \| `"md"` \| `"lg"` (`Size`) | `"md"` | Height, type, icon and padding together; see Sizes |
| `iconOnly` | `icon_only` | `boolean` | `false` | A square showing only its icon (`icon`, or the spinner while loading); string children are not shown. Without `icon`, its element children are the icon (one of the app's own set), until a spinner takes their place while loading. Its side is the height of its `size`. Needs an `accessibilityLabel` |
| `icon` | `icon` | `IconName` | — | An icon before the content (the library's names: `"plus"`, `"arrow-right"`, …) |
| `iconEnd` | `icon_end` | `IconName` | — | An icon after the content (a menu's `chevron-down`, a next step's `arrow-right`) |
| `loading` | `loading` | `boolean` | `false` | The action is running: a spinner replaces `icon` (or comes first without one), no presses, no hover or press feedback, **not dimmed**, announced as busy |
| `disabled` | `disabled` | `boolean` | `false` | No presses, no hover or press feedback, at `button-opacity-disabled` (`opacity-disabled`); the cursor stays an arrow |
| `invalid` | `invalid` | `boolean` | `false` | The app's checks fail (a form's submit with errors): the outline variant's edge turns `destructive`; the focus ring uses `button-ring-invalid` |
| `accessibilityLabel` | `accessibility_label` | `string` | — | What screen readers say when the content is not enough (always for icon-only). Icon-only and loading without one: "Loading" (`labels`) |
| `accessibilityHint` | `accessibility_hint` | `string` | — | What pressing it does, for screen readers |
| `selected` | `selected` | `boolean` | `false` | The chosen one of a set, or one that stays on (the current view's button in a toolbar): drawn as under the pointer, announced as selected. The app owns the value |
| `expanded` | `expanded` | `boolean` | `false` | What it opens is open (a menu or a panel the app shows itself): drawn as under the pointer until it closes; with `hasPopup`, announced as expanded or collapsed. Not needed in a `trigger` slot, whose popup lights its button and announces it |
| `hasPopup` | `has_popup` | `boolean` | `false` | It opens a popup the app shows itself (a menu, a popover): announced as opening one, with `expanded` as whether it is open (`nsh/base`'s `hasPopup`). Not needed in a `trigger` slot, whose popup says both |
| `expandable` | `expandable` | `boolean` | `false` | It shows and hides content in place (a collapsible section's trigger, a "Show more"): announced as expanded or collapsed by `expanded`, without a popup (Radix's `CollapsibleTrigger`). Drawn as at rest either way: its content (a chevron, its words) shows the state |
| `role` | `role` | `AccessibilityRole` | `"button"` | What it is for screen readers when not a button: `"link"` for one that opens a page, `"menuitem"`, `"tab"` |
| `hitSlop` | `hit_slop` | `number` \| `Partial<Edges>` \| `null` (`Option<EdgeInsets>`) | `null`: automatic (Pointer and touch) | How far outside its bounds presses count. Given: used as is |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | `string` / `StyleProp<TextStyle>` | — | The `label` part; see Parts |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | `string` / `StyleProp<ViewStyle>` | — | The `icon` part: `icon`, `iconEnd` and the spinner |
| `class` / `style` | `class` / `style` | | — | The root, merged last, over the component's own |
| `children` | `.child(..)` | string, elements | — | The content: usually its label (a string), or any element (the library's `Icon`, a badge) |

### Events

| TSX | Rust (`ButtonEvent` variant / setter) | Data | Description |
|---|---|---|---|
| `onPress` | `Press(PressEvent)` / `.on_press(move \|e: &PressEvent\| ..)` | `PressEvent` | Pressed (never while `disabled` or `loading`) |
| `onFocus` | `Focus` / `.on_focus(move \|\| ..)` | — | It took the keyboard focus (Tab, or `focus()`) |
| `onBlur` | `Blur` / `.on_blur(move \|\| ..)` | — | It lost the keyboard focus |

`PressEvent` (`foundation::press`, exported at the root; `#[non_exhaustive]`): the fields of NSH's `PressEvent`,
which NSH's elements pass to their `onPress`, and the pointer type, which NSH's does not carry yet (G6). Every press
event of the library passes it (api-design.md, E4).

| Field (TSX / Rust) | Type | |
|---|---|---|
| `position` | `Point` | Where, in the button (its transforms undone); 0, 0 when no pointer made it |
| `pagePosition` / `page_position` | `Point` | Where, in the root view the button is in (the surface or its modal) |
| `modifiers` | `Modifiers` | The modifier keys held when the press began |
| `clickCount` / `click_count` | number (`u32`) | Consecutive clicks at the same place: 1 for a click, 2 for a double click; 0 when no pointer made it (Enter or Space while focused, an assistive technology's activation), as the DOM's `detail` |
| `pointerType` / `pointer_type` | `"mouse"` \| `"pen"` \| `"touch"` \| `null` (`Option<PointerType>`) | The pointer that made it; `null` when none did (`clickCount` 0). See G6 |

A menu the app opens from `onPress` puts the keyboard focus on its first item when `pointerType` is `null` and leaves
it alone otherwise; `clickCount` tells a double click from a click, `modifiers` a Shift-click from a click.
`DialogClose`, `AlertDialogCancel` and `AlertDialogAction` report the same events.

In Rust the listener takes the event: `.on_press(move |e: &PressEvent| ..)`, or `.on_press(move |_: &_| ..)` when it
does not read it (`move |_| ..` does not compile: the closure's argument must be a reference to be general over its
lifetime). An app that glob-imports NSH's prelude as well, which has a `PressEvent` of its own, names this one by
its path or renames it on import (G7).

No `onPressDown` / `onPressUp`: the library draws the press feedback itself. They can be added later under
`nsh/base`'s names.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | `nsh/base`'s `Button`: a row, centered, `gap` by `size` | `class` / `style` |
| `label` | A text wrapping each string child: its text inherits the label's type, weight and color | `labelClass` / `labelStyle` |
| `icon` | `icon` and `iconEnd` (lucide) and the spinner ([Spinner](spinner.md)'s arc), in `currentColor`: the button's text color | `iconClass` / `iconStyle` |

Each string child (or `Text`) gets its own `label`: its text takes the label's text styles
(`labelClass="text-base underline"` works). An element child (the library's `Icon`, a badge) is placed as it is, beside
the labels, `gap` apart and centered on the button, never in a label: a text's line height is its line's on every
platform, so an element in it would sit on that line (see NSH gaps, G1). An icon-only button shows no string children,
and its element children only without `icon`: then they are its icon, centered in the square (an icon of the app's own
set; the library's `Icon` takes the button's icon size and color by itself, another one is sized by the app).

## Variants and sizes

### Variants

| `variant` | At rest | Hover / pressed | Dark | Classes |
|---|---|---|---|---|
| `default` | `button-default` (`primary`) fill, `button-default-foreground` text | fill at 90% | same | `bg-primary text-primary-foreground hover:bg-primary/90` |
| `secondary` | `secondary` fill | fill at 80% | same | `bg-secondary text-secondary-foreground hover:bg-secondary/80` |
| `outline` | `background` fill, 1pt `border` edge, `xs` shadow | `accent` fill, `accent-foreground` text | fill `input` at 30%, edge `input`, hover fill `input` at 50% | `border bg-background shadow-xs hover:bg-accent … dark:border-input dark:bg-input/30 dark:hover:bg-input/50` |
| `ghost` | no fill | `accent` fill, `accent-foreground` text | hover fill `accent` at 50% | `hover:bg-accent hover:text-accent-foreground dark:hover:bg-accent/50` |
| `destructive` | `destructive` fill, white text | fill at 90% | fill at 60% (hover 90%), ring at 40% | `bg-destructive text-white hover:bg-destructive/90 … dark:bg-destructive/60` |
| `link` | no fill, `primary` text | underlined (none while `link-hover-underline` is 0) | same | `text-primary underline-offset-4 hover:underline` |

A press shows the hover fill (touch screens have no hover, so this is where the change shows), plus the sink (see
States).

### Sizes

| `size` | Height (pointer / touch) | Horizontal padding (with an icon) | Gap | Type | Icon | Classes |
|---|---|---|---|---|---|---|
| `xs` | 24 / 32 | 8 (6) | 4 | 12 | 12 | `h-6 px-2 has-[>svg]:px-1.5 gap-1 text-xs` |
| `sm` | 28 / 36 | 12 (10) | 4 | 14 | 14 | `h-7 px-3 has-[>svg]:px-2.5 gap-1 text-sm` |
| `md` | 32 / 40 | 16 (12) | 8 | 14 | 16 | `h-8 px-4 has-[>svg]:px-3 gap-2 text-sm` |
| `lg` | 36 / 48 | 24 (16) | 8 | 16 | 16 | `h-9 px-6 has-[>svg]:px-4 gap-2 text-base` |

- Heights are `control-height-*` (pointer) and `control-height-touch-*` (touch), 32 at `md`: a medium desktop
  density. For roomier controls, set `control-height: 36`.
- Paddings and gaps are multiples of `spacing`. The gap between the icon and the label is 4 at `xs` and `sm`, 8 at
  `md` and `lg` (gpui-kit's Design Guides), shared with Toggle, a tab and Pagination's Previous and Next. With an icon (`icon`, `iconEnd` or loading) both sides shrink
  (`has-[>svg]`), so the icon and the text sit balanced.
- Type is `font-size-*`, its line height from foundation's `line_height`; weight `button-font-weight`
  (`font-weight-medium`, 500).
- Icons are `icon-size-*` (12 / 14 / 16 / 16), paired with the type. The button puts its `size` in context, so an
  `Icon` among its children without a size follows it. `sm` uses 14, not 16, next to 13pt type, so the icon does not
  outweigh the label.
- The radius is `button-radius` (`radius-md`, 8) at every size.

## States

| State | Look | Behavior |
|---|---|---|
| hover (pointer) | See Variants | Cursor: a hand for `link` (an arrow while `link-cursor` is 0: [tokens.md](../tokens.md), "Host conventions"), an arrow for the others (desktop convention) |
| active (pressed) | The hover fill, and a sink to `scale-active` (0.97; foundation's `press_by`; no scaling with reduced motion) | — |
| focus-visible | A `ring-width` (3) ring of `button-ring` (`ring` at 50%) outside the button, taking no layout; the outline variant's edge turns `button-border-focus`. `destructive` uses `button-destructive-ring`. On touch screens only the edge changes | Keyboard focus only |
| invalid | The outline variant's edge is `button-border-invalid`; the focus ring `button-ring-invalid` | Not announced (a button holds no form value) |
| disabled | Its variant's colors at `button-opacity-disabled` (`opacity-disabled`, 0.5), no hover, no sink. With `button-presentation-disabled` 1, the `button-disabled` fill, `button-border-disabled` edge and `button-foreground-disabled` text in every variant (see "Disabled look" below). The same when a disabled `Toolbar` disables it: NSH matches no `hover:` or `active:` style on a disabled view, whoever disabled it | No presses, no focus; a tooltip still shows under the pointer |
| loading | The spinner replaces the leading icon, **not dimmed**, no hover, no sink | No `onPress`, from the keyboard either: Return or Space on the focused button gives no feedback (no sink, no fill), the spinner and the busy state already saying it is at work; announced as busy; still focusable, so the focus is not lost while it works |
| expanded | The hover fill (and text color) of its variant, held while the popup it opens is open (a `Dialog`, `AlertDialog`, `Popover` or menu trigger); no sink | Set by the popup on its trigger (`accessibilityState.expanded`); drawn with NSH's `expanded` styles (Rust `.expanded_style(..)`, Tailwind `aria-expanded:`); announced as expanded. When the trigger slot's view holds that state instead (a TSX trigger), the overlay's open state reaches the button through `foundation::trigger` (popover.md, NSH gaps 7). The `expanded` prop gives the same look to a button whose popup the app shows itself; with `hasPopup` it is announced too (`nsh/base`'s `expanded` and `hasPopup`). With `expandable` it is announced and not drawn: the button keeps its rest look, and its hover look under the pointer |
| selected | The same hover fill and text color, held while `selected` | Announced as selected (`nsh/base`'s `selected`); presses still reach `onPress`, and the app changes the value |

### Disabled look

By default a disabled button keeps its variant's colors and the whole button is drawn at `button-opacity-disabled`
(`opacity-disabled`, 0.5), as shadcn/ui's `disabled:opacity-50`. A design system whose disabled buttons have colors of
their own, the same in every variant (a flat grey fill with muted text, as on many phones), sets:

| Token | Set to | Draws |
|---|---|---|
| `button-presentation-disabled` | `1` | The three colors below instead of the variant's, lit, selected or expanded alike |
| `button-disabled` | a color (default `muted`) | The fill of `default`, `secondary`, `outline` and `destructive`; `ghost` and `link`, which have no fill at rest, keep none |
| `button-border-disabled` | a color (default `button-disabled`) | The edge, where the variant draws one (`outline`) |
| `button-foreground-disabled` | a color (default `muted-foreground`) | The text, icons and spinner |
| `button-opacity-disabled` | `1` | No dimming on top of those colors |

```json
{ "button-presentation-disabled": "1", "button-opacity-disabled": "1", "button-disabled": "var(--border)",
  "button-border-disabled": "var(--border)",
  "button-foreground-disabled": "color-mix(in oklab, var(--muted-foreground) 60%, transparent)" }
```

A button a disabled `Toolbar` disables takes the same colors.

Colors, shadow and the sink transition over `duration` (150ms, `cubic-bezier(0.4, 0, 0.2, 1)`, Tailwind's
`transition-all`); with reduced motion they take no time. The spinner stops while the app is out of sight or
pauses the library's loops, and with `spinner-animate` 0 ([Spinner](spinner.md), "States"). It keeps turning with reduced motion: it says that
something is happening.

## Pointer and touch

| | Pointer (desktop, desktop web) | Touch |
|---|---|---|
| Height | `control-height-*`: 24 / 28 / 32 / 36 | `control-height-touch-*`: 32 / 36 / 40 / 48 |
| Press area | The visible bounds | Below `touch-target` (44), a `hitSlop` of (44 − height) / 2 on each side; the look is unchanged |
| `hitSlop` given | Used as is | Used as is, instead of the automatic one (buttons side by side whose areas must not overlap) |
| `onPress`'s `pointerType` | `"mouse"`, or `null` | `"touch"`, or `null` |
| Focus | The ring | The edge color only |
| Hover | Yes | No (the fill changes on press) |

A theme sets a touch-only value with `<name>-touch` (for example `button-height-md-touch`).

## Accessibility

- Role `button` (from `nsh/base`), or the `role` given (`"link"` for a button that opens a page: `nsh/base`'s
  `Link` is still the component for a URL); the name is the content's text, or `accessibilityLabel`.
- `selected` is announced as selected. In an overlay's `trigger` slot (`DropdownMenu`, `Popover`, `Dialog`,
  `DatePicker`) the button is announced as opening a popup, expanded while it is open, with no props: the slot gives
  its element the same state, so a button that is the slot's element is one node saying it, and one the app wraps in a
  view (a badge over it) still says it, while the wrapping view has no role and is not read. A button whose popup the
  app shows itself gives `hasPopup` and `expanded`: announced as opening a popup, expanded or collapsed. A button that
  shows content in place gives `expandable` and `expanded`: announced as expanded or collapsed, with no popup.
  `expanded` without either is the look alone, since `false` would announce every button as collapsed.
- `loading` sets the busy state; an icon-only button that is loading and has no `accessibilityLabel` is named
  "Loading" (`labels`: `setTranslator` in TSX, `labels::set_translator` in Rust).
- `disabled` is announced as dimmed and leaves the Tab order; `loading` keeps the button focusable.
- Icons are hidden from screen readers.
- `invalid` is not announced: the field that failed carries the error.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:button -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `button-radius` | length | `radius-md` | 8 |
| `button-height-xs` | length | `pointer_touch(control-height-xs, control-height-touch-xs)` | 24 (touch 32) |
| `button-height-sm` | length | `pointer_touch(control-height-sm, control-height-touch-sm)` | 28 (touch 36) |
| `button-height-md` | length | `pointer_touch(control-height-md, control-height-touch-md)` | 32 (touch 40) |
| `button-height-lg` | length | `pointer_touch(control-height-lg, control-height-touch-lg)` | 36 (touch 48) |
| `button-padding-x-xs` | length | `spacing × 2` | 8 |
| `button-padding-x-sm` | length | `spacing × 3` | 12 |
| `button-padding-x-md` | length | `spacing × 4` | 16 |
| `button-padding-x-lg` | length | `spacing × 6` | 24 |
| `button-default` | color | `primary` |  |
| `button-default-foreground` | color | `primary-foreground` |  |
| `button-default-hover` | color | `button-default × 90%` |  |
| `button-secondary` | color | `secondary` |  |
| `button-secondary-foreground` | color | `secondary-foreground` |  |
| `button-secondary-hover` | color | `button-secondary × 80%` |  |
| `button-outline` | color | `light_dark(background, input × 30%)` |  |
| `button-outline-foreground` | color | `foreground` |  |
| `button-outline-border` | color | `light_dark(border, input)` |  |
| `button-outline-hover` | color | `light_dark(accent, input × 50%)` |  |
| `button-outline-hover-foreground` | color | `accent-foreground` |  |
| `button-outline-shadow` | number | `1` | 1 |
| `button-ghost-foreground` | color | `foreground` |  |
| `button-ghost-hover` | color | `light_dark(accent, accent × 50%)` |  |
| `button-ghost-hover-foreground` | color | `accent-foreground` |  |
| `button-destructive` | color | `light_dark(destructive, destructive × 60%)` |  |
| `button-destructive-foreground` | color | `destructive-foreground` |  |
| `button-destructive-hover` | color | `destructive × 90%` |  |
| `button-destructive-ring` | color | `light_dark(destructive × 20%, destructive × 40%)` |  |
| `button-link-foreground` | color | `primary` |  |
| `button-border-focus` | color | `ring` |  |
| `button-border-invalid` | color | `destructive` |  |
| `button-ring` | color | `ring × ring-opacity` |  |
| `button-ring-invalid` | color | `ring-invalid` |  |
| `button-font-weight` | number | `font-weight-medium` | 500 |
| `button-opacity-disabled` | number | `opacity-disabled` | 0.5 |
| `button-presentation-disabled` | number | `0` | 0 |
| `button-disabled` | color | `muted` |  |
| `button-border-disabled` | color | `button-disabled` |  |
| `button-foreground-disabled` | color | `muted-foreground` |  |
<!-- /tokens -->

Other tokens it reads: `spacing` (gaps, and the padding taken off beside an icon), `font-size-*`, `icon-size-*`,
`border-width`, `ring-width`, `touch-target`, `shadow`, and for `link`
`link-cursor` and `link-hover-underline`.

## Examples

TSX:

```tsx
import { Button } from "nsh-longbridge";

<Button onPress={save}>Save</Button>
<Button variant="outline" icon="plus">New file</Button>
<Button variant="secondary" size="sm" iconEnd="chevron-down">Options</Button>
<Button variant="destructive" icon="trash-2" onPress={remove}>Delete</Button>
<Button variant="ghost" iconOnly icon="plus" accessibilityLabel="Add" />
// An icon of the app's own set (`CheckCheck`, one of its components): the element child is the square's icon.
<Button variant="ghost" iconOnly accessibilityLabel="Mark all as read"><CheckCheck size={14} /></Button>
<Button loading={saving()} onPress={save}>Saving…</Button>
<Button variant="link" onPress={showTerms}>Terms of use</Button>

// The current view's button stays lit; the app's own menu takes the focus when the keyboard opened it.
<Button variant="ghost" iconOnly icon="plus" selected={view() === "grid"} accessibilityLabel="Grid" onPress={showGrid} />
<Button variant="outline" iconEnd="chevron-down" hasPopup expanded={open()}
  onPress={(e) => openMenu({ focusFirst: e.pointerType === null })}>Sort</Button>

// Parts: a semibold label, a blue icon.
<Button variant="outline" labelClass="font-semibold" iconClass="text-primary" icon="arrow-right">Next</Button>
```

Rust:

```rust
use nsh_core::prelude::*;
use nsh_longbridge::{ButtonVariant, IconName, PressEvent, Size, button};

button()
    .variant(ButtonVariant::Outline)
    .size(Size::Sm)
    .icon(IconName::Plus)
    .on_press(move |_: &_| add())
    .child("New file")

button().variant(ButtonVariant::Ghost).icon_only(true).icon(IconName::Plus).accessibility_label("Add")

// A button that opens the app's own menu: lit and announced as expanded while it is open, the focus on the first item
// from the keyboard.
button()
    .variant(ButtonVariant::Outline)
    .icon_end(IconName::ChevronDown)
    .has_popup(true)
    .expanded(move || open.get())
    .on_press(move |e: &PressEvent| open_menu(e.pointer_type.is_none()))
    .child("Sort")
```

## NSH gaps

- **G0: string children failed in NSH 0.7.0 and 0.7.1 (fixed in 0.7.2).** A TSX string child of any Rust component
  (`nsh/base`'s `Button` included) failed with `invalid op: UnknownNode` and showed nothing, so the gallery and the
  specs wrapped it in `<Text>`. NSH 0.7.2 places it (longbridge/nsh#3324); this library requires 0.10, where
  `<Button>Save</Button>` shows its words and a text selector finds them.
- **G1: telling a string child from an element (fixed in NSH 0.8.0).** Through NSH 0.7.2 each
  `Child` of `children_each` was a bare node handle, so every child got a `label` text, an element child too: an
  icon in a text was an attachment on its line, its width not counted in the text's (the label after it overlapped
  it), off the button's middle, and a `labelStyle` shorter than the words cut them on the platforms.
  `Child::is_text` (longbridge/nsh#3769) tells them apart; this repository builds against it through the
  `[patch.crates-io]` in `Cargo.toml`, and the minimum `nsh-core` goes up to the release that has it.
- **G2: font weight is not bindable.** `font_weight` takes a static value, so `button-font-weight` is read when the
  button is built; a `setTheme` that changes it applies once the button is built again. Every other token is a
  binding and applies at once. The underline and the cursor take no binding either (`underline()`, `cursor()`): each
  is a layer the `variant` and `link-cursor` / `link-hover-underline` switch (`style_when`), so a `variant` changed to
  or from `link`, or a theme that changes either token, changes them at once.
- **G3: the shadow is an inline style.** A `BoxShadow`'s color is fixed and `.shadow()` is not bindable. The library
  computes the layers in a binding, from the current appearance and the `shadow` token, and sets them as the root's
  inline `Style`. The app's `style` still merges after it.
- **G4: `nsh/base`'s `Button` reports a press without its data, and no focus events.** Its `onPress` drops the
  host's `PressEvent`, and it has no `onFocus` / `onBlur`. The library hears them on the button's root through
  `ComponentBuilder::__listen`, the `#[doc(hidden)]` hook NSH's own component listeners (`on_mouse_enter`, ..) are
  made of. If `nsh/base`'s `Button` (and `Toggle`, `Tab`) passed the `PressEvent` on and reported focus and blur,
  the library would use those.
- **G5: a component's root takes no accessibility attributes or `focusable` from outside.** `nsh/base`'s `Button`
  has `selected`, `busy`, `expanded`, `hasPopup`, `role` and `hitSlop` props, passed through here (`expanded` and
  `hasPopup` since NSH 0.8.0: longbridge/nsh#3768); it has none for `accessibilityValue`,
  `accessibilityActions` or `focusable`, and a component element is not `Accessible` or `Interactive` in Rust. So
  there is no `accessibilityValue` or `focusable` prop. For now: one that must not be a Tab stop is a `View` with
  `focusable={false}` drawn by the app. With those props on `nsh/base`'s `Button`, they would be passed through like
  `selected`.
- **G6: a press does not say which pointer made it.** NSH's `PressEvent` has the click count (0 without a pointer)
  and no pointer type, and has no conversion to TSX a component's event could use. So the library declares its own
  `PressEvent` and `PointerType` with NSH's names, fields and values (api-design.md, E4): `pointerType` is `null`
  by the count, and `"touch"` or `"mouse"` by the device (the one rule the library's touch sizes follow), not by the
  press: a mouse on a touch-first device reads `"touch"`, and `"pen"` is not reported yet. Once NSH's `PressEvent`
  carries its pointer type, the library takes NSH's. The TypeScript declaration marks `pointerType` optional (`?`),
  as it does every Rust `Option` field of a payload; the object always has it, `null` without a pointer.
- **G7: an event with data cannot keep `move || ..` in Rust.** A listener without arguments is implemented by NSH
  for an event without data and for its own `PressEvent`; a library cannot add one for its own type. So a Rust
  listener of `onPress` takes the event (`move |_: &_| ..`), and NSH's prelude and this library both export a
  `PressEvent`.
- **G8: a component's element takes no tooltip in Rust** (tooltip.md, NSH gaps 6): `button().tooltip(..)` does not
  exist, and a tooltip goes on a `View` around the button, which adds a layout node (`flex-1` and widths go on that
  view). An element-level `tooltip` for components needs NSH; nothing is added here.
- **G9: Space presses as the key goes down** (nsh's decision). nsh-core presses the control with the keyboard focus on
  a key down of Return or Space (`presses_focused_control`), as AppKit's and GTK's buttons act; the web host presses
  on Space as it comes up. A Windows button acts on Space as it comes up, showing its pressed look while the key is
  held and letting Tab or Escape take the press back. nsh keeps the key down there too: a small difference with little
  effect, as a held key does not repeat the press. It is every pressable's (`Button`, `Toggle`, `Switch`, `Checkbox`,
  a `RadioGroupItem`, a menu's trigger), not the library's. [Checkbox](checkbox.md)'s NSH gaps 5 is about Return on a
  checkbox or a radio.
- **G10: a view cannot read whether a container disabled it.** NSH gives a style for the disabled state
  (`disabled_style`) but no signal of it. The button's own fill, edge and text follow a disabled `Toolbar` through that
  style; a `Kbd` inside takes its colors from a value the button computes, which sees only the button's own
  `disabled`. So with `button-presentation-disabled` 1, a `Kbd` in a button a disabled `Toolbar` disables keeps the
  variant's text color (dimmed by `button-opacity-disabled`, as by default).

## Decisions

- **`iconOnly`, not `size="icon"`.** Some libraries put the square shape into `size` (`icon`, `icon-sm`, …). Here
  `size` is foundation's four-step `Size` in every component; putting a shape into it would make its values differ
  by component. `iconOnly` is orthogonal: `<Button iconOnly size="sm">` is a small square, with the same height,
  icon and press area as a text button of that size, so they line up in a row.
- **An icon-only button's icon may be the app's own.** `icon` names the library's few icons; an app with its own icon
  set (or a design's own glyph) gives the icon as an element child, and the square is the same as with `icon`. Only
  without `icon`: with both, `icon` is the icon and the children stay hidden, as before. String children stay hidden
  either way: an icon-only button's name is its `accessibilityLabel`, not a label drawn beside the icon.
- **The disabled colors are switched on by a number token, `button-presentation-disabled`.** The default look (each
  variant's own colors, dimmed) cannot be one color token's default: the fill differs by variant, and a token has no
  "unset" value. A switch keeps every existing theme's look and lets a design system give all variants one disabled
  look with three color tokens, instead of three tokens per variant. Its name is the property, then the state
  ([tokens.md](../tokens.md), "Component tokens"), and the property is `presentation`, as `menu-presentation`'s: it
  picks between two whole looks rather than naming a color, so it does not read as one.
- **The disabled look, the label's weight and the dimming are plain tokens, not host conventions**, as a toast's
  padding and title weight are ([Toast](toast.md), Decisions 23): `button-presentation-disabled`, the disabled
  colors, `button-opacity-disabled` and `button-font-weight` neither draw nor leave out a part, nor change how a
  button behaves.
- **`loading` replaces the leading icon and does not dim.** With an `icon` the width stays the same; dimming would read
  as disabled.
- **The cursor is an arrow** except for `link`, as desktop apps do.
- **`onPress(e)` carries the press**, as NSH's elements' `onPress` does, rather than a second event for its data
  (api-design.md, E4 and E5). Rust's `.on_press(move || ..)` became `.on_press(move |_: &_| ..)` within `0.1.x`, for
  every press event of the library at once: the first recorded exception to "the API only grows" (api-design.md,
  "Exceptions").
- **`hasPopup` keeps its `has…` prefix**, which N2 keeps for read-only payload fields: it is `nsh/base`'s `Button`
  name for the same thing (ARIA's `aria-haspopup`), taken as it is (api-design.md, A1), as `DataTable`'s `hasMore`.
  `tests/api.rs` lists it, and `AlertDialogAction`'s, under `NAMES`.
- **`expandable`, not `expanded: boolean | null`.** `nsh/base` says "it shows content in place" by giving `expanded`
  without `hasPopup`. Here `expanded` is a `boolean` that already means the look alone without `hasPopup`; making it
  nullable would retype a released prop (api-design.md, V1). `expandable` names the state the button has, as
  `resizable` and `selectable` do (N2). A disclosure is not lit while expanded, unlike a popup's trigger: Radix's
  `CollapsibleTrigger` has no open look, and a held hover fill on a "Show more" reads as stuck. Its hover look comes
  from the pointer (`aria-expanded:` is ranked after `hover:`, so the expanded look draws it).
