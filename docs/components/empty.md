# Empty

Status: implemented (P3). An empty state: what is missing and what to do about it, centered in the area
it fills, as a media (an icon in a tinted square, or an image or avatars as they are), a title, a description and
actions. No behavior.

## Usage

- A list, a table or a folder with nothing in it yet ("No projects yet", with "Create project").
- A search or a filter with no results ("No results for “acme”", with "Clear filters").
- A first-run page: what the area is for and the first step.
- A missing permission or a missing connection ("You don't have access", with "Request access"), a page with nothing
  to show.
- Search terms: empty state, blank state, zero state, no data, no results, nothing found, placeholder page, first run,
  onboarding hint.

## When not to use

| Need | Use instead |
|---|---|
| A notice beside content that is there (offline, read-only, a failed payment) | `Alert` |
| Content that is loading | `Skeleton`, `Spinner` |
| A list's own empty row (`Select`'s, `Combobox`'s, `Command`'s list) | That component's `empty` slot, which keeps the list's look |
| An error that must be answered before going on | `AlertDialog` |

## Built on

`nsh/base` has no counterpart: it has no empty-state component (lists such as `VirtualList`, `Select` and `Combobox`
take an `empty` slot, which an `Empty` can fill). So there are no `nsh/base` props, events, parts or slots to compare
(S3); the names come from the look's vocabulary (A3): `Empty`, `EmptyHeader`, `EmptyMedia`, `EmptyTitle`,
`EmptyDescription` and `EmptyContent`, and `EmptyMedia`'s `variant` `default` / `icon`, as shadcn/ui's. This library
composes `view`s and `text`s.

```
Empty                     a column, centered, filling its parent's free room
├─ EmptyHeader            a column, centered, at most `empty-max-width` wide
│  ├─ EmptyMedia          optional: `variant="icon"` an icon in a tinted square; `default` its content as is
│  ├─ EmptyTitle
│  └─ EmptyDescription
└─ EmptyContent           optional: buttons, a search field, a link; a column, centered
```

No behavior: not focusable, no presses; the controls in `EmptyContent` work as usual.

### Implementation

- **The parts are a column each, centered across** (`items-center`) and the text centered on its lines: the root's
  `text-center` reaches the titles and descriptions inside through NSH's text style inheritance.
- **The root fills its parent's free room** (`flex-auto min-w-0`, a generated class: the app's `class` goes over it,
  `flex-none` for an empty state as tall as its content) and centers its parts in it (`justify-center`): an empty
  list's area, a page's body.
- **Its padding** is `empty-padding` (24), twice that (48) in a window at least 768 wide (Tailwind's `md`, as
  shadcn/ui's `p-6 md:p-12`), read from the window's width as `Dialog` reads `sm`. A generated class: an app's `p-4`
  goes over it in a narrow side panel of a wide window.
- **The bordered form is the app's class**: the root's edge is already dashed and `empty-border`, 0 wide, with
  `empty-radius` corners (generated classes), so `class="border"` draws a dashed box and `class="border border-solid"`
  a solid one; a fill (`bg-muted/30`) is a class too. No `variant` for it (Decisions 2).
- **`EmptyMedia`** is the header's first row, 8 above the title (`mb-2`, on top of the header's gap). With
  `variant="icon"` it is a square `empty-media-size` (40), `empty-media` fill, `radius-lg` corners, its content
  centered in `empty-media-foreground`, and gives the icons inside `empty-media-icon-size` (24) when they have no
  `size` of their own (`AlertDialogMedia`'s way). With `default` its content is placed as it is (an `Image`, an
  `AvatarGroup`, an icon at its own size), centered. Its margin, and with `icon` its side, corners, fill and text
  color, are generated classes: the app's `class` goes over them (`class="size-12 rounded-full bg-primary/10"`).
- **`EmptyTitle` and `EmptyDescription` are a `text` each**; their children are its content (a string child's text
  takes their styles).
- **`EmptyContent`** is a column as wide as the header may be (`w-full max-w-sm`), its children `empty-content-gap`
  apart and centered, text 14 for the app's own text in it. Buttons side by side are a row the app writes in it
  (`<View class="flex-row gap-2">`), as in shadcn/ui's examples.
- **Its text color**: inside a library part that colors its text (a `Card`, a `Dialog`), an `Empty` keeps that color;
  elsewhere it sets `foreground` (NSH's own text color, where nothing sets one, is black in both appearances).

## API

| Component | TSX | Rust | Takes | Description |
|---|---|---|---|---|
| `Empty` | `<Empty>` | `empty()` | `children`, `class`, `style` | The root: a centered column filling its parent's free room |
| `EmptyHeader` | `<EmptyHeader>` | `empty_header()` | Same | The media, the title and the description |
| `EmptyMedia` | `<EmptyMedia>` | `empty_media()` | The prop below, `children`, `class`, `style` | An icon in a tinted square, or an image or avatars as they are; decorative |
| `EmptyTitle` | `<EmptyTitle>` | `empty_title()` | `children`, `class`, `style` | The title, a heading; string children are wrapped in a text |
| `EmptyDescription` | `<EmptyDescription>` | `empty_description()` | Same | The description; string children are wrapped in a text |
| `EmptyContent` | `<EmptyContent>` | `empty_content()` | Same | What to do: buttons, a search field, a link |

### `EmptyMedia`'s props

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `variant` | `variant` | `"default"` \| `"icon"` (`EmptyMediaVariant`) | `"default"` | How the media is drawn: `default` its content as it is; `icon` an icon in a tinted square (Variants) |
| `children` | `.child(..)` | element | | An `Icon`, an `Image`, an `AvatarGroup` |
| `class` / `style` | `class` / `style` | | | The media's box (the square with `icon`) |

No events, no controlled values, no ref. Every part is optional; the order is the children's order.

### Parts

| Part | Element | Styled by |
|---|---|---|
| root | The column | `class` / `style` |
| `EmptyHeader`, `EmptyMedia`, `EmptyTitle`, `EmptyDescription`, `EmptyContent` | Components of their own | Their `class` / `style` |

## Variants and sizes

| `EmptyMedia` `variant` | Look | Classes |
|---|---|---|
| `default` | Its content as it is, centered | `bg-transparent` |
| `icon` | A square `empty-media-size` (40), fill `empty-media`, `radius-lg` corners, icons `empty-media-icon-size` (24) in `empty-media-foreground` | `flex size-10 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground [&_svg:not([class*='size-'])]:size-6` |

- **No `variant` on `Empty`**: the bordered and filled forms are the app's `class` ("Implementation").
- **No `size`**: one size, as `Card` and `Alert`. A denser empty state changes `empty-padding` / `empty-gap` or the
  `spacing` seed.

### Look

| Part | Classes | Layout |
|---|---|---|
| `Empty` | `flex min-w-0 flex-1 flex-col items-center justify-center gap-6 rounded-lg border-dashed p-6 text-center text-balance md:p-12` | A column filling its parent's free room (`flex-auto min-w-0`, not `flex-1`: Decisions 6), its parts centered both ways, `empty-gap` (24) apart; padding `empty-padding` (24, 48 in a window at least 768 wide); corners `empty-radius`; edge dashed, `empty-border`, 0 wide until the app's `border`; text centered, `foreground` unless inside a part that colors its text |
| `EmptyHeader` | `flex max-w-sm flex-col items-center gap-2 text-center` | A column, centered, `empty-header-gap` (8) apart, at most `empty-max-width` (384) wide |
| `EmptyMedia` | `mb-2 flex shrink-0 items-center justify-center`, by variant | Its content centered, 8 below it, not shrunk; by variant (above) |
| `EmptyTitle` | `text-lg font-medium tracking-tight` | `empty-title-font-size` (18) on its line height (28), `empty-title-font-weight` (`font-weight-medium`, read when the title is made) |
| `EmptyDescription` | `text-sm/relaxed text-muted-foreground [&>a]:underline [&>a]:underline-offset-4 [&>a:hover]:text-primary` | `empty-description-font-size` (14) on its line height (20), `empty-description-foreground` |
| `EmptyContent` | `flex w-full max-w-sm min-w-0 flex-col items-center gap-4 text-sm text-balance` | A column, centered, `empty-content-gap` (16) apart, as wide as its parent up to `empty-max-width`; text `text-sm` (14) on its line height (20) |

- The widths (`w-full`, `max-w-…`), the root's `flex-auto min-w-0`, padding, corners and edge, and the media's
  margin, side, corners, fill and text color are generated classes, so the app's class goes over them; the rest
  (layout, gaps, text sizes) is drawn as typed styles.
- shadcn/ui's `tracking-tight` on the title is not drawn: the library sets no letter spacing on its titles
  (`CardTitle`, `AlertTitle`).
- shadcn/ui's `text-sm/relaxed` description (a 1.625 line) takes the foundation's line height for 14 (20): components
  set no line heights of their own (conventions, "Drawing").
- shadcn/ui's link styles in the description (`[&>a]`) have nothing to match: NSH has no `a` element and no child
  selectors. A link there is the app's (`Button variant="link"` in `EmptyContent`).

## States

No hover / active / focus / disabled: the empty state is not interactive. The controls inside have their own states.

## Pointer and touch

Same look. On touch screens a `Button` in `EmptyContent` grows to `control-height-touch-*` by itself; the empty state
does nothing extra.

## Accessibility

- Not a Tab stop; Tab moves to the controls inside as usual.
- `EmptyTitle` has the `header` role, as `CardTitle`'s: a screen reader jumps to it by heading, and reads the
  description after it.
- `EmptyMedia` is decorative: hidden from screen readers, its content included (an icon, an illustration, avatars
  that only decorate). What is missing is said by the title and the description.
- The root and the other parts have no role. The root is not a live region: an empty state that replaces a list
  after a search is found where the list was; an app that wants it announced gives the root `accessibilityLiveRegion="polite"`
  (a host prop: read once the user is idle).

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:empty -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `empty-border` | color | `border` |  |
| `empty-description-foreground` | color | `muted-foreground` |  |
| `empty-media` | color | `muted` |  |
| `empty-media-foreground` | color | `foreground` |  |
| `empty-radius` | length | `radius-lg` | 10 |
| `empty-padding` | length | `spacing × 6` | 24 |
| `empty-gap` | length | `spacing × 6` | 24 |
| `empty-header-gap` | length | `spacing × 2` | 8 |
| `empty-content-gap` | length | `spacing × 4` | 16 |
| `empty-max-width` | length | `384` | 384 |
| `empty-media-size` | length | `spacing × 10` | 40 |
| `empty-media-icon-size` | length | `spacing × 6` | 24 |
| `empty-title-font-size` | length | `text-lg` | 18 |
| `empty-title-font-weight` | number | `font-weight-medium` | 500 |
| `empty-description-font-size` | length | `text-sm` | 14 |
<!-- /tokens -->

- The root's text is `foreground` (or the color of the part it is in), the title's too: no token of their own, as
  the page's text.
- The media's corners are `radius-lg` (`rounded-lg`), not a token of its own, as `AlertDialogMedia`'s `radius-md`.
- `empty-max-width` is Tailwind's fixed `max-w-sm` (384): the header and the content keep one measure.

## Examples

```tsx
import { View } from "nsh";
import { Button, Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle, Icon } from "nsh-longbridge";

<Empty>
  <EmptyHeader>
    <EmptyMedia variant="icon">
      <Icon name="archive" />
    </EmptyMedia>
    <EmptyTitle>No projects yet</EmptyTitle>
    <EmptyDescription>You haven't created any projects yet. Get started by creating your first project.</EmptyDescription>
  </EmptyHeader>
  <EmptyContent>
    <View class="flex-row gap-2">
      <Button>Create project</Button>
      <Button variant="outline">Import project</Button>
    </View>
  </EmptyContent>
</Empty>

// A dashed box: the app's `border`.
<Empty class="border">
  <EmptyHeader>
    <EmptyMedia variant="icon">
      <Icon name="search" />
    </EmptyMedia>
    <EmptyTitle>No results</EmptyTitle>
    <EmptyDescription>Try another search term or clear the filters.</EmptyDescription>
  </EmptyHeader>
  <EmptyContent>
    <Button variant="outline" size="sm">Clear filters</Button>
  </EmptyContent>
</Empty>
```

```rust
use nsh_longbridge::{
    ButtonVariant, EmptyMediaVariant, IconName, button, empty, empty_content, empty_description, empty_header,
    empty_media, empty_title, icon,
};

empty()
    .child(
        empty_header()
            .child(empty_media().variant(EmptyMediaVariant::Icon).child(icon().name(IconName::Archive)))
            .child(empty_title().child("No projects yet"))
            .child(empty_description().child("Get started by creating your first project.")),
    )
    .child(empty_content().child(button().child("Create project")))
```

## NSH gaps

1. **No `text-wrap: balance`** (`text-balance`): NSH wraps a centered title or description greedily, so its last line
   may be short. Not worked around.
2. **No `:has()` or child selectors** (`[&_svg:not([class*='size-'])]:size-6`, `[&>a]`): the icon tile sizes its
   icons through context (`provide_icon_side`, as `AlertDialogMedia`), which an `Icon` with its own `size` ignores;
   links are the app's ("Look").
3. **No automatic minimum size for flex items** (CSS's `min-height: auto` / `min-width: auto`): an item that may
   shrink (`flex-shrink: 1`) can be made smaller than its content. The root grows from its content's size
   (`flex-auto`, Decisions 6), so it keeps its content wherever its parent has the room; in a parent shorter than
   its content it is squeezed and its parts overflow its edges (CSS would let the root overflow the parent instead).
   The app gives such a place a scroll view or `class="flex-none"`.
4. **Font weight is read once** (Button's G2): `empty-title-font-weight` is read when the title is made; a
   `setTheme` that changes it applies once the title is made again.

## Decisions

1. **The media's two looks are `EmptyMedia`'s `variant`** (`default`, `icon`), shadcn/ui's names (A3): a mode of
   how it is drawn, a union (U1), so a later look (an illustration's frame) is a new value (V2).
2. **No bordered `variant` on `Empty`.** The root's edge is dashed and colored but 0 wide, so the app's `class="border"`
   draws it, as shadcn/ui's `border-dashed` waits for a `border` class; a variant would be a second way to draw what
   one class draws.
3. **The padding follows the window's width** (24, 48 from 768), one token: shadcn/ui's `p-6 md:p-12` with
   `md` read from the window, as `Dialog`'s `sm`. A second token for the wide padding was left out: the two values
   keep their ratio, and a place that needs another padding sets a class.
4. **`EmptyMedia` is decorative**, as `AlertDialogMedia` and `Alert`'s icon: an empty state's picture repeats what
   its title says.
5. **`EmptyTitle` has the `header` role**, as `CardTitle`; the root has none and is no live region (Accessibility).
6. **`flex-auto`, not shadcn/ui's `flex-1`.** Both grow into the parent's free room. `flex-1` grows from a basis of 0,
   and NSH's layout gives a flex item no automatic minimum size (CSS's `min-height: auto`), so empty states stacked
   in a column as tall as its content share its height in equal parts and the taller one is cut below its content
   (NSH gaps 3); from its content's size (`auto`) each keeps at least its content. Two side by side in a row share
   the free width by their content rather than equally.
