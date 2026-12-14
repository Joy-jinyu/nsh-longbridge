# Badge

Status: implemented (P1). A small mark: a status, a category, a count.

## Usage

- A status next to a list row or a card title ("Published", "Draft"), a category, a version, a count.
- Search terms: badge, status badge, pill, label, count.

## When not to use

- Tags that can be pressed, removed or selected (filters, entered keywords): a badge is not interactive, and in a
  pressable view it shows no hover, press or focus. A filter that is on or off is a [Toggle](toggle.md)
  (`variant="outline" size="xs"`), one or several of a row of filters a [ToggleGroup](toggle-group.md), a filter with a
  value to pick ("Status: Open") a [FilterChip](filter-chip.md); an entered
  keyword with an "×" is a `Button` with `size="xs"` and the icon at its end.
- Shortcut keys: use `Kbd`.
- A lone dot with no words (online, unread): a round `view`, not an empty badge. A dot before a status's words is
  `presentation="dot"`.
- Market colors such as gains and losses: business components, not in this library. Do not add badge variants for them
  (use scoped tokens or `class`).

## Built on

`nsh/base` has no counterpart; this library draws a `view` and a `text`. It has no behavior: not focusable, not
pressable.

A link badge (the badge rendered as an `<a>` through an `asChild`, which brings `[a&]:hover` colors and a focus ring) is
not done: NSH has no `asChild`-style mechanism that puts one element's look on another, and something pressable should
not be a badge. So link badges' hover and focus looks are absent, and so are the `ghost` and `link` variants, which
exist only for links (see "Variants and sizes").

### Implementation

- Icon edge: the badge sets the foundation's icon size context to `xs`, so the library's `Icon` without a size is 12
  (`[&>svg]:size-3`). No `badge-icon-size` token.
- Children: as `Button` does (its Parts and NSH gap G1), a string child is wrapped in a `label` text, which takes the
  label's styles; an element child (an icon) is placed as it is, beside it, `badge-gap` apart.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"secondary"` \| `"destructive"` \| `"outline"` \| `"success"` \| `"warning"` \| `"info"` (`BadgeVariant`) | `"default"` | Colors |
| `presentation` | `presentation` | `"default"` \| `"dot"` (`BadgePresentation`) | `"default"` | A pill or a colored dot before neutral text. The dot presentation removes the fill, visible edge and side padding |
| `dotClass` / `dotStyle` | `dot_class` / `dot_style` | string / Style | — | The decorative dot in the `dot` presentation (P2, P4) |
| `children` | `.child(..)` | Text, icons | | Content: strings, and the library's `Icon` before or after the text |
| `class` / `style` | `class` / `style` | | | The root |
| `labelClass` / `labelStyle` | `label_class` / `label_style` | | | The text made from string children |

No events.

Each string child is wrapped in a `text` (one line, no wrapping, truncated when too long): the `label` part, whose
text takes `labelClass` / `labelStyle`. An element child is placed as it is, its own classes alone.

With NSH 0.7.0, write a string child inside `<Text>` for now (`Button`'s G0).

## Variants and sizes

| `variant` | Fill | Text | Border | Classes |
|---|---|---|---|---|
| `default` | `badge-default` | `badge-default-foreground` | Transparent | `bg-primary text-primary-foreground` |
| `secondary` | `badge-secondary` | `badge-secondary-foreground` | Transparent | `bg-secondary text-secondary-foreground` |
| `destructive` | `badge-destructive` | `badge-destructive-foreground` | Transparent | `bg-destructive text-white dark:bg-destructive/60` |
| `outline` | Transparent | `badge-outline-foreground` | `badge-outline-border` | `border-border text-foreground` |
| `success` | `badge-success` | `badge-success-foreground` | Transparent | `bg-success/10 text-success` (shaded) |
| `warning` | `badge-warning` | `badge-warning-foreground` | Transparent | `bg-warning/10 text-warning` (shaded) |
| `info` | `badge-info` | `badge-info-foreground` | Transparent | `bg-info/10 text-info` (shaded) |

- No `ghost` or `link`: they differ from the others only in `[a&]:hover` (hovered as a link). Without interaction what is
  left is "transparent fill, foreground text" and "transparent fill, `primary` text", which `outline` with
  `class="border-transparent"` or a text color `class` gives. Not worth a variant each.
- **Status tints** (`success`, `warning`, `info`): `nsh/base`'s badge has none; added for the statuses a dense list or
  table shows by the dozen (approved, pending, in progress), where a solid fill each is too loud. A tint, not a fill:
  the status color at 10 % (20 % in the dark), its text the status color mixed 60 % with `foreground`, a shade of the
  same hue that reads on the tint (darker in the light appearance, lighter in the dark). An error stays `destructive`,
  a neutral status `secondary`. They reopen Decision 2; `Alert` takes the same three ([alert.md](alert.md)).
- **`presentation="dot"`** places a dot (`badge-dot-size`, 6) in the variant's color before neutral text
  (`badge-dot-foreground`). The transparent border keeps the height unchanged. The dot aligns to the start even
  when the app sets a wider column. The words convey the status to screen readers.
- **No `size`** (none of `xs` / `sm` / `md` / `lg`): one size. A badge marks content and does not line up with
  control heights.

### Look

In classes: `inline-flex w-fit min-w-[20px] shrink-0 items-center justify-center gap-1 overflow-hidden rounded-full border
border-transparent px-2 py-px text-xs font-medium whitespace-nowrap`, icons `size-3`.

| | Value |
|---|---|
| Layout | A row, centered both ways, as wide as its content (`w-fit`: a column that stretches its children does not widen it, and a row's `items-center` still centers it), `shrink-0`, at most as wide as its parent (`max-w-full`); a width `class` goes over `w-fit` |
| Border | `border-width` (1), colored per variant (transparent except `outline`: it keeps its room, so all variants are the same height) |
| Padding | `badge-padding-x` (8) horizontally, `badge-padding-y` (1) vertically: with the border, the text is 2 from the outer edge |
| Corners | `badge-radius` |
| Text | `badge-font-size` (12), `font-weight-medium`, line height from the foundation's font size → line height (12 → 16, Tailwind's `text-xs`), one line |
| Icons | 12 (the `xs` icon size the badge gives as context), colored as the text; `badge-gap` (4) between icon and text |
| Height | 16 line height + 2 × 1 padding + 2 × 1 border = 20: a line of `text-sm` (14 / 20), so a badge beside text (a table cell, a list row, a card's description) does not make the line taller (`py-0.5`'s 22 did, by 2) |
| Dot | With `presentation="dot"`: `badge-dot-size` (6) round, `shrink-0`, the variant's `badge-*-dot` color, `badge-gap` (4) before the text |
| Least width | For a pill, its height (20), as a class (`min-w-[20px]`, from the tokens) the app's `class` goes over: one character (a count) makes a circle, not a pill narrower than it is tall |

Long text is truncated with an ellipsis (one line, as Rust's `number_of_lines(1)`) at the parent's width, rather than
clipped (`overflow-hidden whitespace-nowrap`) with the badge overflowing a narrower parent. An ellipsis is the desktop
norm, and screen readers still read the full text. The cut text is not shown elsewhere: a badge whose words may not
fit gets the room (a badge is a word or two), or the app's tooltip (TSX's `tooltip` host prop,
`<Badge tooltip={<Tooltip>{name}</Tooltip>}>`; in Rust a `view().tooltip(..)` around it), for a pointer only.

## States

No hover / active / focus-visible / disabled: not interactive.

An invalid look (`aria-invalid:border-destructive aria-invalid:ring-destructive/20`) is for link badges in forms; not
done here.

## Pointer and touch

Same look; no hit slop (nothing to press).

## Accessibility

- No Tab stop.
- Read as its text (`text`). A badge with an icon and no text needs the app's `accessibilityLabel`.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:badge -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `badge-default` | color | `primary` |  |
| `badge-default-foreground` | color | `primary-foreground` |  |
| `badge-secondary` | color | `secondary` |  |
| `badge-secondary-foreground` | color | `secondary-foreground` |  |
| `badge-destructive` | color | `light_dark(destructive, destructive × 60%)` |  |
| `badge-destructive-foreground` | color | `destructive-foreground` |  |
| `badge-success` | color | `light_dark(success × 10%, success × 20%)` |  |
| `badge-success-foreground` | color | `color-mix(in oklab, var(--success) 60%, var(--foreground))` |  |
| `badge-warning` | color | `light_dark(warning × 10%, warning × 20%)` |  |
| `badge-warning-foreground` | color | `color-mix(in oklab, var(--warning) 60%, var(--foreground))` |  |
| `badge-info` | color | `light_dark(info × 10%, info × 20%)` |  |
| `badge-info-foreground` | color | `color-mix(in oklab, var(--info) 60%, var(--foreground))` |  |
| `badge-outline-border` | color | `border` |  |
| `badge-outline-foreground` | color | `foreground` |  |
| `badge-radius` | length | `9999` | 9999 |
| `badge-padding-x` | length | `spacing × 2` | 8 |
| `badge-padding-y` | length | `spacing × 0.25` | 1 |
| `badge-gap` | length | `spacing` | 4 |
| `badge-font-size` | length | `text-control-xs` | 12 |
| `badge-dot-size` | length | `spacing × 1.5` | 6 |
| `badge-dot-foreground` | color | `foreground` |  |
| `badge-default-dot` | color | `primary` |  |
| `badge-secondary-dot` | color | `muted-foreground` |  |
| `badge-destructive-dot` | color | `destructive` |  |
| `badge-outline-dot` | color | `foreground` |  |
| `badge-success-dot` | color | `success` |  |
| `badge-warning-dot` | color | `warning` |  |
| `badge-info-dot` | color | `info` |  |
<!-- /tokens -->

`badge-destructive` is `dark:bg-destructive/60`. `badge-destructive-foreground` follows the library's semantic
`destructive-foreground` (white by default) rather than a fixed `text-white`.

`badge-radius` does not refer to `radius-*`: a badge is a pill (`rounded-full`) and ignores the `radius` seed.
An app that wants squarer badges following the seed sets `"badge-radius": "var(--radius-sm)"` in its theme. With
`radius: 0` everything else turns square while badges stay pills.

## Examples

```tsx
import { Badge, Icon } from "nsh-longbridge";

<View class="flex-row gap-2">
  <Badge>Badge</Badge>
  <Badge variant="secondary">Secondary</Badge>
  <Badge variant="destructive">Destructive</Badge>
  <Badge variant="outline">Outline</Badge>
  <Badge variant="warning">Pending</Badge>
  <Badge variant="success" presentation="dot">Approved</Badge>
  <Badge variant="secondary">
    <Icon name="plus" />
    New
  </Badge>
  <Badge class="px-1 tabular-nums">8</Badge>
</View>
```

```rust
use nsh_longbridge::{badge, icon, BadgeVariant, IconName};

view().flex_row().gap_2()
    .child(badge().child("Badge"))
    .child(badge().variant(BadgeVariant::Secondary).child("Secondary"))
    .child(badge().variant(BadgeVariant::Destructive).child("Destructive"))
    .child(badge().variant(BadgeVariant::Outline).child("Outline"))
    .child(
        badge().variant(BadgeVariant::Secondary)
            .child(icon().name(IconName::Plus))
            .child("New"),
    )
```

The count badge (`px-1 tabular-nums`) is a `class`, not a variant; the least width already makes a single digit round.

## NSH gaps

- **No `asChild` and no selector by element type** (CSS's `[a&]:hover`). Workaround: the badge is not interactive;
  there are no link badges.

## Decisions

The `variant` chooses colors. The `presentation` changes the layout, fill, padding and text treatment together.
It is a mode (A2, U1, X4), with the existing pill as the default (D3, V2).

1. No `href` (link badges).
2. ~~No `success` / `warning` / `info` variants.~~ Reopened: added as tints with a `dot` form (see "Variants and
   sizes"), for dense lists of statuses; `Alert` takes the same three.
3. As wide as its content through `w-fit` (`width: fit-content`), not `align-self: flex-start`: an `align-self` of its
   own would override the cross-axis alignment of a row it sits in, so a badge beside a two-line name would sit at the
   top instead of the middle.
4. **Not pressable, and no pressable form.** A badge in a pressable view shows no hover, press or focus of its own: a
   mark that reacts reads as a control, which a badge is not. A filter on or off is a `Toggle` or a `ToggleGroup`'s
   item (pressed state, focus ring, keyboard), one with a value a `FilterChip`, an action a `Button` ("When not to
   use").
5. **No tooltip of its own on cut text** (as `Table`'s cut values): NSH does not tell a text that it was cut, and a
   badge's words are short by design; the app adds one where they may not fit.
