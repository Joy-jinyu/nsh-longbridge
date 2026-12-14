# Alert

Status: implemented (P2). A notice in the page: an optional icon, a title, a description and an optional action, on a
bordered surface. No behavior.

## Usage

- A lasting state of the page or of what it shows: offline, read-only, a trial ending, a plan's limit reached, a
  payment that failed and how to fix it.
- A note before a form or a step ("Changes apply to every member"), an error a page shows in place of its content.
- Search terms: alert, callout, notice, banner, inline message, admonition, info box, warning box, error box.

## When not to use

| Need | Use instead |
|---|---|
| A question that must be answered before going on | `AlertDialog` |
| A passing message after an action (saved, copied, deleted with Undo) | `toast()` |
| A field's validation message | `FieldError` |
| A status mark beside a row or a title | `Badge` |
| A whole section with its own content and actions | `Card` |

## Built on

`nsh/base` has no counterpart: its `AlertDialog` is a modal question (this library's `AlertDialog` and `Dialog`), its
`Toast` passes, and its `StatusLine` is a terminal's message row. So there are no `nsh/base` props, events, parts or
slots to compare (S3); the names come from the look's vocabulary (A3): `Alert`, `AlertTitle`, `AlertDescription` and
`AlertAction`, `variant` `default` / `destructive`, as shadcn/ui's. This library composes `view`s, `text`s and its
own icon.

```
Alert                 icon (`icon`, optional) │ grid: AlertTitle       │ AlertAction (optional)
                                              │       AlertDescription │
```

No behavior: not focusable, no presses; the controls inside (an `AlertAction`'s button, a link in the description)
work as usual.

### Implementation

- **A row of the icon and a grid.** The icon, when there is one, sits at the start, `alert-gap` before a grid that
  holds the children. The grid has the text's column (`minmax(0, 1fr)`) and, while there is an action, the action's
  (`auto`). CSS's `has-[>svg]:grid-cols-[…]` and `has-[>svg]:gap-x-3` are `:has()` selectors NSH does not have, so
  the alert knows its icon from its own `icon` prop and its action from context: `AlertAction` registers with its
  `Alert` on mount and clears on cleanup, as `CardAction` does with `CardHeader`. Without an icon or an action there
  is no empty column and no gap for it.
- **The icon is a prop** (`icon`, the library's `IconName`, as `Button`'s and `DropdownMenuItem`'s), not an `svg`
  child as in shadcn/ui: NSH cannot tell an icon child from a part child (Decisions 1). The alert draws it in a box
  as tall as the title's line and centers it there (shadcn/ui's `translate-y-0.5`, which a 16 icon on a 20 line
  is). It is outside the grid, so a child that is not a part, which the grid places in the first free cell, lands
  in the text's column under the title, never in a column of the icon's.
- **Rows**: `AlertTitle` is placed in the first row, `AlertDescription` in the rows after it, in their order; the
  action spans every row the title and description take (they register too), so it adds no row of its own. Its span
  and its start row are set in one binding, span first: in NSH a span sets the start line too, so a span bound on
  its own would undo the start each time it changes. The text's rows are `auto` but the last, `1fr`: an action
  taller than the text grows that row alone, so the extra room is under the text and the gap between the title and
  the description stays `alert-title-gap` (with `auto` rows only, the grid would share it among every row the action
  spans).
- `AlertTitle` is a `text` (one line, cut with an ellipsis: shadcn/ui's `line-clamp-1`). `AlertDescription` is a
  column of its children, `alert-description-gap` apart and as wide as their content (`justify-items-start`): a string
  child is wrapped in a `text`, which takes the description's text styles; an element child (a list, a link, a
  `Button`) is placed as it is.
- An `AlertTitle`, `AlertDescription` or `AlertAction` outside an `Alert` (no context to read) renders as usual and
  logs a warning in development builds; a title there takes `alert-foreground` itself, as no alert passes its text
  color down. A second `AlertTitle` in one alert logs a warning too: the grid has one title row, so it overlaps the
  first.

## API

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `Alert` | `<Alert>` | `alert()` | The props below, `children`, `class`, `style` | The root: the surface, the icon and the grid |
| `AlertTitle` | `<AlertTitle>` | `alert_title()` | `children`, `class`, `style` | The title, one line |
| `AlertDescription` | `<AlertDescription>` | `alert_description()` | Same | The description: text, paragraphs, a list, a link |
| `AlertAction` | `<AlertAction>` | `alert_action()` | Same | An action at the end (a `Button`, a close button); only inside `Alert` |

### `Alert`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"destructive"` \| `"success"` \| `"warning"` \| `"info"` (`AlertVariant`) | `"default"` | Its colors: `destructive` for an error or a failure, a status tint for the others (Variants) |
| `icon` | `icon` | `IconName \| null` | — | An icon at its start, beside the title (the library's names: `"info"`, `"circle-check"`, `"triangle-alert"`, `"octagon-x"`, …), in the variant's icon color; decorative (hidden from screen readers) |
| `role` | `role` | `AccessibilityRole \| null` | `"alert"` | What it is for screen readers, and so how they hear it as it shows (ARIA's implied live regions): `"alert"` at once (an assertive live region); `"summary"` (ARIA's `status`) once the user is idle (a polite one); any other role, `"none"` among them, not by itself (no live region), read where the reader reaches it. As `FieldError`'s (R2); declared because the component sets its own root's role, which a host `role` does not override |
| `iconClass` / `iconStyle` | `icon_class` / `icon_style` | `string` / `StyleProp<ViewStyle>` | — | The `icon` part: the icon's `svg` |
| `children` | `.child(..)` | `AlertTitle`, `AlertDescription`, `AlertAction` | | Its parts, in any order |
| `class` / `style` | `class` / `style` | | | The root |

No events, no controlled values, no ref. Every part is optional, `AlertTitle` at most once. The parts are the alert's
children; anything else (the app's own text, a list) goes inside `AlertDescription`; placed beside the parts, it goes
in the text's column, under them, in the alert's text styles but without the description's color. With NSH 0.7.0, write a string child inside `<Text>`
(`Button`'s G0).

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | The surface and grid | `class` / `style` |
| `icon` | The icon's `svg`, in its box at the start | `iconClass` / `iconStyle` |
| `AlertTitle`, `AlertDescription`, `AlertAction` | Components of their own | Their `class` / `style` |

## Variants and sizes

| `variant` | Fill | Edge | Title | Description | Classes |
|---|---|---|---|---|---|
| `default` | `alert` | `alert-border` | `alert-foreground` | `alert-description-foreground` | `bg-card text-card-foreground`, description `text-muted-foreground` |
| `destructive` | `alert` | `alert-border` | `alert-destructive-foreground` | `alert-destructive-description-foreground` | `bg-card text-destructive`, description `text-destructive/90` |
| `success` | `alert-success` | `alert-success-border` | `alert-success-foreground` | `alert-success-description-foreground` | `bg-success/10 border-success/30 text-success` (shaded) |
| `warning` | `alert-warning` | `alert-warning-border` | `alert-warning-foreground` | `alert-warning-description-foreground` | `bg-warning/10 border-warning/30 text-warning` (shaded) |
| `info` | `alert-info` | `alert-info-border` | `alert-info-foreground` | `alert-info-description-foreground` | `bg-info/10 border-info/30 text-info` (shaded) |

The icon takes its own token per variant (`alert-icon-foreground`, `alert-<variant>-icon-foreground`), each its
title's color by default, so a theme can color the icon alone (a status-colored icon over neutral text).

- **Status tints** (`success`, `warning`, `info`): `nsh/base`'s alert has none. The semantic `success`, `warning` and
  `info` colors are fills; as text on the `card` fill, as `destructive` is drawn, `warning` (amber) is 2.2:1 and
  `success` (green) 3.3:1 against white, below the 4.5:1 body text needs. So a status alert is tinted, as `Badge`'s
  status variants are. The fill uses 10 % of the status color in light and 20 % in dark, the edge 30 % in both.
  The title and icon mix 60 % of the status color with 40 % `foreground`. Descriptions use that mix at 90 %
  opacity, or 95 % for `warning` to maintain 4.5:1 on the default light tint. `destructive` keeps its look (V4).
- **No `size`**: one size, as `Card`. A denser alert changes `alert-padding-x` / `alert-padding-y` or the `spacing`
  seed.

### Look

| Part | Classes | Layout |
|---|---|---|
| `Alert` | `grid w-full grid-cols-[0_1fr] items-start gap-y-0.5 rounded-lg border px-4 py-3 text-sm`, `has-[>svg]:grid-cols-[calc(var(--spacing)*4)_1fr] has-[>svg]:gap-x-3` | A row of the icon and a grid, `items-start`, as wide as its parent (`w-full`, a class: the app's `class` goes over it); columns and rows as "Implementation" says, `alert-gap` (12) after the icon and between the columns, `alert-title-gap` (2) between rows; padding `alert-padding-x` (16) and `alert-padding-y` (12); corners `alert-radius`; edge `border-width` in the variant's border color; fill by variant; text `alert-description-font-size` (14) on its line height (20), colored by the variant, inherited by the app's text inside |
| `icon` | `[&>svg]:size-4 [&>svg]:translate-y-0.5 [&>svg]:text-current` | `icon-size-md` (16) square, centered in a box as wide as it and as tall as the title's line (20), at the start, level with the first row; the variant's icon color |
| `AlertTitle` | `col-start-2 line-clamp-1 min-h-4 font-medium tracking-tight` | The text column, first row; `alert-title-font-size` (14) on its line height (20), `font-weight-medium`; one line, cut with an ellipsis |
| `AlertDescription` | `col-start-2 grid justify-items-start gap-1 text-sm text-muted-foreground` | The text column, after the title; a column of its children, `alert-description-gap` (4) apart, each as wide as its content; `alert-description-font-size` (14) on its line height (20), `alert-description-foreground` (by variant) |
| `AlertAction` | (`absolute top-2.5 right-3` in shadcn/ui, Decisions 3) | The last column, from the first row across the title's and description's rows, at their top |

- shadcn/ui's `tracking-tight` on the title is not drawn: the library sets no letter spacing on its titles
  (`CardTitle`, `DialogTitle`), and at 14 it is 0.35 a letter.

## States

No hover / active / focus / disabled: the alert is not interactive. The controls inside have their own states.

## Pointer and touch

Same look. On touch screens a `Button` in `AlertAction` grows to `control-height-touch-*` by itself (the last text
row grows with it, under the text: "Rows"); the alert does nothing extra.

## Accessibility

- Not a Tab stop; Tab moves to the controls inside as usual.
- The root has the `alert` role and an assertive live region by default (shadcn/ui's `role="alert"`): an alert that
  appears is announced at once, title then description. A notice that is there from the start, or that changes
  while the user works, takes `role="summary"` (polite) or `role="none"`; the live region follows the role, as
  `FieldError`'s does.
- The icon is decorative: hidden from screen readers. The variant is not announced: what the alert says is in its
  title and description (or its `accessibilityLabel`, a host prop on the root, read in their place).
- `AlertTitle` has no role (it is not a heading of the page); the other parts have none either.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:alert -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `alert` | color | `card` |  |
| `alert-foreground` | color | `card-foreground` |  |
| `alert-border` | color | `border` |  |
| `alert-description-foreground` | color | `muted-foreground` |  |
| `alert-destructive-foreground` | color | `destructive` |  |
| `alert-destructive-description-foreground` | color | `alert-destructive-foreground × 90%` |  |
| `alert-icon-foreground` | color | `alert-foreground` |  |
| `alert-destructive-icon-foreground` | color | `alert-destructive-foreground` |  |
| `alert-success` | color | `light_dark(success × 10%, success × 20%)` |  |
| `alert-success-border` | color | `success × 30%` |  |
| `alert-success-foreground` | color | `color-mix(in oklab, var(--success) 60%, var(--foreground))` |  |
| `alert-success-description-foreground` | color | `alert-success-foreground × 90%` |  |
| `alert-success-icon-foreground` | color | `alert-success-foreground` |  |
| `alert-warning` | color | `light_dark(warning × 10%, warning × 20%)` |  |
| `alert-warning-border` | color | `warning × 30%` |  |
| `alert-warning-foreground` | color | `color-mix(in oklab, var(--warning) 60%, var(--foreground))` |  |
| `alert-warning-description-foreground` | color | `alert-warning-foreground × 95%` |  |
| `alert-warning-icon-foreground` | color | `alert-warning-foreground` |  |
| `alert-info` | color | `light_dark(info × 10%, info × 20%)` |  |
| `alert-info-border` | color | `info × 30%` |  |
| `alert-info-foreground` | color | `color-mix(in oklab, var(--info) 60%, var(--foreground))` |  |
| `alert-info-description-foreground` | color | `alert-info-foreground × 90%` |  |
| `alert-info-icon-foreground` | color | `alert-info-foreground` |  |
| `alert-radius` | length | `radius-lg` | 10 |
| `alert-padding-x` | length | `spacing × 4` | 16 |
| `alert-padding-y` | length | `spacing × 3` | 12 |
| `alert-gap` | length | `spacing × 3` | 12 |
| `alert-title-gap` | length | `spacing × 0.5` | 2 |
| `alert-description-gap` | length | `spacing` | 4 |
| `alert-title-font-size` | length | `text-sm` | 14 |
| `alert-description-font-size` | length | `text-sm` | 14 |
<!-- /tokens -->

- `alert` and `alert-foreground` are the alert's fill and text, `card` and `card-foreground` by default: an alert is a
  surface of the page, as a card is, and has its own tokens so a theme can tint alerts alone (as `toast` is
  `popover`).
- The icon takes `icon-size-md` and `alert-icon-foreground` or the variant's `alert-<variant>-icon-foreground`.
- `alert-*` tokens are this component's; `alert-dialog-*` are `AlertDialog`'s.

## Examples

```tsx
import { Alert, AlertAction, AlertDescription, AlertTitle, Button, ThemeScope } from "nsh-longbridge";

<Alert icon="circle-check">
  <AlertTitle>Your changes have been saved</AlertTitle>
  <AlertDescription>They apply to every member of the workspace.</AlertDescription>
</Alert>

<Alert variant="destructive" icon="octagon-x">
  <AlertTitle>Payment failed</AlertTitle>
  <AlertDescription>
    Your card was declined. Update your billing details to keep your plan.
  </AlertDescription>
  <AlertAction>
    <Button size="xs" variant="outline">Update</Button>
  </AlertAction>
</Alert>

// A notice there from the start: read where the reader reaches it, not announced.
<Alert icon="info" role="none">
  <AlertTitle>This project is read-only</AlertTitle>
</Alert>

<Alert variant="warning" icon="triangle-alert">
  <AlertTitle>Your trial ends in 3 days</AlertTitle>
</Alert>

// Give one alert a custom title and edge on the card surface.
<ThemeScope
  tokens={{
    "alert-foreground": { light: "#b45309", dark: "#fbbf24" },
    "alert-border": { light: "#fcd34d", dark: "#92400e" },
  }}
>
  <Alert icon="triangle-alert">
    <AlertTitle>Your trial ends in 3 days</AlertTitle>
  </Alert>
</ThemeScope>
```

```rust
use nsh_longbridge::{
    AlertVariant, ButtonVariant, IconName, Size, alert, alert_action, alert_description, alert_title, button,
};

alert()
    .variant(AlertVariant::Destructive)
    .icon(Some(IconName::OctagonX))
    .child(alert_title().child("Payment failed"))
    .child(alert_description().child("Your card was declined. Update your billing details to keep your plan."))
    .child(alert_action().child(button().size(Size::Xs).variant(ButtonVariant::Outline).child("Update")))
```

## NSH gaps

1. **No `:has()`**: the columns for the icon and the action are the alert's own prop and context (see
   "Implementation"), as `CardHeader`'s action.
2. **A child's type cannot be told** (only whether it is text, `Child::is_text`): an `svg` child cannot be placed in
   the icon column as shadcn/ui's `[&>svg]` does, hence the `icon` prop (Decisions 1).

## Decisions

1. **The icon is `icon: IconName`, not a child or a slot.** shadcn/ui's alert takes an `svg` child, placed by
   `has-[>svg]` and `[&>svg]` selectors; NSH has neither, and a component cannot tell an icon child from its parts. A
   prop named and typed as `Button`'s and `DropdownMenuItem`'s `icon` lets the alert make its column, size the icon
   to 16 and line it up with the title. An app's own icon (an image, another set) is an open question.
2. **`role` is declared, `"alert"` by default**, as `FieldError`'s: shadcn/ui's `role="alert"`, which a host `role`
   could not override in NSH (FieldError's Decisions 8).
3. **`AlertAction` is a grid column, not absolutely placed.** shadcn/ui places its alert action `absolute` at the top
   right and pads the alert's end for it (`pr-18`), a fixed room whatever the action's width; a column takes the
   action's width, and long text wraps before it.
4. ~~**`default` and `destructive` only**~~. Reopened (Open questions 1): `success`, `warning` and `info` added as
   tints, with `Badge`'s (Variants and sizes).
5. **One size**, as `Card`.

## Open questions

1. ~~**Status variants**~~: added (Variants and sizes). `Toast`'s status colors are still open.
2. **An app's own icon**: an `icon` slot (`Prop<Option<Slot>>`, any element) beside `icon: IconName` would need a
   second name (`media`, as `AlertDialogMedia`), since one name has one type (D5). Not added until an app needs it.
