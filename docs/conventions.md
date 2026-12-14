# Component conventions

Every component follows these conventions. Change this document before changing a convention.

## What decides what

| Aspect | Decided by |
|---|---|
| The look (colors, radii, type, shadows, spacing) | A quiet, neutral look, its values as tokens ([tokens.md](tokens.md)) |
| Behavior, keys, focus, accessibility | `nsh/base`: a component wraps its `nsh/base` counterpart where there is one, never rewriting its behavior |
| The form of an interaction | The platform's conventions (a popup on a desktop, a sheet on a touch screen); what `nsh/base` already does per platform is used as is |
| Desktop conventions | gpui-kit's Design Guides: the arrow cursor on buttons, the pointing hand on links only; medium density by default; concentric radii; every state visible |

Web habits not to copy: critical actions that appear only under the pointer, a pointing hand everywhere, a
mobile-first single column.

## API

The rules of the public API (names, events and payloads, controlled values, defaults, parts, slots, refs,
accessibility props, tokens, versions) are [api-design.md](api-design.md); `tests/api.rs` checks what it can. In
short:

- **One component per file**, `src/components/<name>.rs`, registered in the root's `#[native_module]`. The JS export
  is the type's name; Rust re-exports the component, its element, builder, props, events and ref API from the root.
- **Props are a struct**, events an enum, choices a `PropEnum`; the TypeScript declarations are generated from them,
  so every field and variant has an English doc comment.
- **NSH's names**: `nsh/base`'s name for the same thing first, then NSH's `docs/dev/api-naming.md`. Controlled values
  report with one payload object named as the prop: `onChange({ checked })`, `onChange({ value })`,
  `onOpenChange({ open, reason })`, `onPress(e)`. Exports named like NSH's (`Input`, `Button`) keep their names; an
  app using both renames one (`import { Input as BaseInput } from "nsh/base"`).
- **`variant` and `size`**: variants have the usual names (`default`, `secondary`, `outline`, `ghost`, `destructive`,
  `link`; only those a component needs). `size` is `foundation`'s `Size` (`xs`, `sm`, `md`, `lg`; `md` by default),
  which changes the height, type, icon and padding together; there is no separate height prop.
- **Styled parts**: the root takes `class` and `style` (merged last, over the component's own); each part
  `<part>Class` and `<part>Style`, named in the spec. A string child (or a `Text`) is wrapped in a text part named
  `label`, which gives it its text style; an element child (an icon, a badge) is placed as it is, beside it, never in
  a text (`Child::is_text` tells them apart; `foundation::typography::label_or_as_is`). A component whose content is
  only words (a tooltip, a key cap, a table cell) wraps every child, as its spec says.
- **Composition over switches**, content as slots and children; a state is a boolean, a mode a string union.
- **Within `0.1.x` the API only grows**; api-design.md "Versions" lists what is breaking.
- **A new component, or a new or changed public API, is reviewed**: its spec is written before its code, and the
  pull request lists the API changes against api-design.md.

Building them:

- **Group names** a component uses inside start with `nlb-` (`group/nlb-checkbox`), leaving other names to the app
  and to `nsh/base`.
- **Context instead of ancestor selectors**: a part that looks different inside a container (a `Kbd` inside a
  `Tooltip`) asks the container's context (`in_tooltip()`), which the container provides; NSH has no ancestor or
  `:has()` selectors.
- **A component's own text** (accessibility labels, "Loading") is English by default; an app translates it with
  `labels::set_translator` in Rust or `setTranslator` in TSX. A multi-word key is kebab-case (`no-items`,
  `pick-a-date`).
- **Examples** write a string child as a string (`<Button>Save</Button>`). NSH places a string child of a Rust
  component since 0.7.2 ([Button's G0](components/button.md#nsh-gaps)); a `<Text>` around it, as older examples
  and the gallery write it, is not needed.
- **In TSX examples**, an element that refers to an element after it keeps the ref in a signal (JSX reads a plain
  variable once, before the later element sets it), and text is cut with `class="truncate"` (the `numberOfLines`
  prop is not read on a Rust component).

## Drawing

- Colors, radii and sizes are read from the `theme()` handle. A component declares its tokens with `tokens!` in its
  file, their defaults derived from semantic tokens. A color literal in `src/components/` fails a test.
- States: a component has the states its role or the platform gives it, and no others (fields and checkboxes have no
  hover: a field's edge already says where it is). The states are: hover; active (pressed); focus-visible (a ring in
  `ring` at `ring-width` and `ring-opacity`, the edge turning `ring`, drawn outside the control); disabled
  (`opacity-disabled`, no hover or press, the arrow cursor kept); read-only (focusable and selectable, drawn as at
  rest); invalid (a `destructive` edge, and the `ring-invalid` ring only while focused); loading (not pressable, not
  dimmed).
- On a touch screen focus changes only the edge color, without a ring (as iOS's and Android's own controls).
- A control flush with the edge of an ancestor that clips what overflows it (a scroll area, a dialog's scrolling body,
  a side panel) loses the part of its ring past that edge. The app draws the ring inside the control's edge with
  `ring-inset` in the class of the part that draws it: the root's `class` (`Input`, `Textarea`, `Combobox`,
  `InputGroup`, `Button`), `triggerClass` (`Select`, `DatePicker`). The ring keeps its width and colors, and nothing
  is drawn outside the bounds (Tailwind's `ring-inset`; WCAG 2.4.7, 2.4.11). Each of these controls' tests checks it.
- A press goes through `foundation`'s `press_by(token)`: `scale-active` (0.97) for buttons, `scale-active-sm` (0.9) for
  small controls such as checkboxes and radios, so a theme can change or turn off the sink (tokens.md, "States"); no
  scale with reduced motion. Color transitions take `duration`.
- An endless loop (a skeleton's pulse, a spinner's turn, an indeterminate bar's segment, a shimmer's sweep) runs only
  while something can show it: it stops while `foundation`'s `motion::loops_paused()` holds, which is while the app is
  out of sight (`lifecycle()` is `background`: every window minimized, covered or hidden, a hidden browser tab) or while
  the app says so with `motion::set_loops_paused(..)` (what only it knows: one hidden window of several, a pane behind
  another, a power-saving mode). Each loop also has a number token, `<component>-animate` (0 stops it), so a
  `ThemeScope` stills the loops of one part of a screen. A stopped loop costs no frames and no timers.
- Fields (`Input`, `Textarea`, `Select`'s trigger, `Combobox`, `DatePicker`'s trigger, `NumberInput`) share
  `foundation`'s field look (edge, fill, shadow, focus, invalid, disabled) on the `input-*` tokens, rather than each
  drawing its own.
- Icons: sized by `icon-size-*` with the control's `size`, from the context when not given; colored as their text,
  `foreground` outside the library's parts (below).
- A part that colors its own text provides that color to what is inside it (`provide_text_color()`, as it provides
  the icon size): icons and spinners follow it, and outside the library's parts fall back to `foreground` (NSH gives
  a plain view black text in both appearances).
- "As wide as its content" is `w-fit` (an internal `app_class`), never `align-self`, which would override the row's
  alignment around it.
- In a horizontal field a control reads `Joined::in_row()` from its `field::join`: one that fills its parent's width
  (`Input`, `Textarea`, `Combobox`, `Slider`) takes `flex: 1 1 0` and `min-width: 0` there, an equal share of the row
  with the label side, so a group's rows line up in columns; one that fits its content (`DatePicker`) adds
  `flex-shrink: 1` and `min-width: 0`. NSH's layout shrinks nothing unless told to, so without it the control keeps
  its width and pushes the row past its field.
- Styles NSH cannot bind (font weight, underline, cursor) are read once when the component is made; the spec's NSH
  gaps section names them.
- Shadows come from `foundation`'s `shadow()` as the root's inline style; the app's `style` is merged after it.
- Line heights come from `foundation`'s `line_height(size)`; components do not set their own.
- Touch screens: controls take `control-height-touch-*`; one smaller than `touch-target` gets a hit slop, not a larger
  look. A checkbox-like control with a label is hit through its label and gets none. A field's `md` and `lg` text is
  16 on a touch screen (iOS Safari zooms the page into a field with smaller text).
- A part of an `nsh/base` component whose Rust style is built once (`popupStyle`, `itemStyle`, a part's
  `*_style`) gets the library's look as a class generated from the resolved tokens, placed before the app's class;
  the app's `style` is merged last. So a token change or a `ThemeScope` reaches it, and the app still overrides it.
- Any look the app must be able to override with a class is such a generated class, never a typed style: a typed
  style beats every class, the app's included. `foundation::class::Classes` builds them from the resolved tokens (a
  color in the appearance shown, rebuilt when it changes, never with a `dark:` value: NSH ranks a `dark:` rule after
  the app's plain class; a state as a variant: `hover:`, `selected:`), the app's class appended last.
- A rule about a child's place uses NSH's `first:` / `last:` variants on the child (`last:border-b-0`, `first:ml-0`),
  not a count the parent keeps of its children: the variants follow children as they are added and removed.
- Slot content (`trigger`, `overflow`, `fallback`) is made where the app writes it; a Rust app's sees the context a
  component provides in its body only with the nsh release after 0.7.2 ([DropdownMenu](components/dropdown-menu.md)'s
  NSH gaps 12). What depends on that context (a group's size) is drawn on the slot's box, which the component places,
  not by the content, unless the slot must hold the app's element as it is (a submenu's trigger, which `nsh/base`
  makes the item: [DropdownMenu](components/dropdown-menu.md)'s NSH gaps 11).
- A part of an `nsh/base` component that the app must be able to restyle (`<part>Style` from Rust takes only fixed
  styles there) is drawn by the library, on `nsh/base`'s behavior, rather than styled through `nsh/base`'s part.
- Decorative components (`Separator`, `Skeleton`) are hidden from accessibility: `accessible(false)` and
  `accessibility_elements_hidden(true)`.
- Both appearances must look right; dark has its own treatment, not an inverted light (an outline button in dark:
  an `input` edge on `input` at 30%).

## Overlays

Every overlay follows these rules; [dialog.md](components/dialog.md) has the full version.

- **Two kinds of layers.** A modal layer (`Dialog`, `AlertDialog`, `Sheet`, later `Drawer`) is `nsh/base`'s
  `Dialog` with the library's own motion and closing: it dims and blocks the page, traps the focus and gives it back.
  A popup layer (`Popover`, `HoverCard`, `Tooltip`, `DropdownMenu`, `Select`'s and `Combobox`'s lists, `ContextMenu`) is the
  `nsh/base` component's overlay: it does not trap the focus, and on the desktops a press outside closes it and goes
  on.
- **The trigger is a `trigger` slot** of the component, not a `…Trigger` part (an NSH child component cannot fill
  its parent's slot). A trigger shows that its layer is open (`Button`'s `expanded:` look, a field's focus edge).
- **Stacking**: the page and its popups; each modal, the newest on top; the popups opened inside a modal; toasts,
  drawn in the topmost modal of this library.
- **Dismissal**: Escape and back go to the topmost layer (one Escape from a library text field in a modal closes it
  too, dialog.md Decisions 14); a popup closes on a press outside, a modal on its overlay
  (never an `AlertDialog`). Every request is reported once as `onOpenChange({ open, reason })` with `nsh/base`'s
  reasons, before the state changes; a controlled layer waits for the app's `open`.
- **Context**: an overlay's content is not part of what it was opened from. At the root of its content it ends its
  trigger (`trigger::clear`) and any `Field`, `FieldSet` and `InputGroup` around it (`field::clear`), so a control in
  it takes none of their state.
- **The theme scope** of an overlay's content is where the app put the component: a `ThemeScope` (or a scope a
  component provides, `provide_theme_scope`) around a `Dialog`, `Popover` or trigger reaches its layer.
- **Text styles**: each surface resets the inherited ones (as `Tooltip`'s bubble does) and sets its own.
- **Surfaces**: modal panels take `radius-lg` and shadow tier 4 (a `Sheet`'s, at the window's edges, no corners); popup surfaces take `foundation::popup::surface`
  (`popover` fill, the `popover-*` tokens: `radius-md`, shadow tier 3), which every popup shares; menu-like lists
  (`DropdownMenu`, `ContextMenu`, `Select`, `Combobox`, `Command`) share `foundation::menu` and the `menu-*`
  tokens for their rows. A list of options is drawn by `menu::list_look!`, its group headings by the `menu-label-*`
  tokens; a list adds no `<component>-label-*` tokens of its own. A surface is built when it opens, so a theme change
  while it is open shows at the next open.
- **Motion**: popups fade and zoom from 95% and slide 8 from the trigger's side over `duration` (a `Tooltip`, whose
  final side `nsh/base` does not report, fades and zooms from its center without a slide: its spec's "Motion"); only
  their look moves: their place, which the core sets as they follow the trigger (a scroll, a resize), is no style and
  changes at once; modals fade (and
  zoom their panel) over `dialog-duration`, a `Sheet`'s panel slides in from its edge over `sheet-duration`; nothing moves with reduced motion; `<component>-animate` 0 turns it off.
  A bottom sheet moves with `nsh/base`'s motion alone (a slide, the backdrop fading with it): its look carries no
  transition, which would restart on each frame of that motion and drag the panel behind it.
- **Touch screens**: a layer keeps its form unless the platform's habit differs and `nsh/base` already does it
  (menus and `Select`'s list become bottom sheets; dialogs stay centered panels; toasts span a narrow window).

## What each component delivers

1. `docs/components/<name>.md`, starting with a Status line, with these sections as needed, in this order: Usage, When not to use, Built on, API
   (props, events, parts), Variants and sizes, States, Pointer and touch, Accessibility, Tokens, Examples (TSX and
   Rust), NSH gaps, Decisions.
2. `src/components/<name>.rs`: the component and its `tokens!`.
3. A gallery page: variants × sizes × states, in light and dark, with the component's tokens editable on the page.
4. Tests, in `tests/<component>.rs`: headless tests of behavior (press, disabled, controlled values, keys, accessibility roles and states, pointer and touch sizes, a scoped token
   reaching the look); the
   token table and `themes/default.json` agree with the code.
5. Screenshots for review: web and macOS, light and dark, in the pull request.
6. A row in the component index (`docs/components/README.md`).

## Out of scope

- Domain components (quotes, trading, accounts) are not part of this library.
- No wrapper that only renames a component; no variant for one screen (use `class` or scoped tokens).
- No component checks for a particular product or brand.
