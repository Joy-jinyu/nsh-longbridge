# Resizable

Status: implemented (P3, under review). Panels side by side (or stacked) that the user resizes by dragging the thin
line between them: `ResizablePanelGroup` and its `ResizablePanel`s, the library's look on `nsh/base`'s resizable
panels.

## Usage

- A layout the user divides: a sidebar beside the content, a list beside its details, an editor above its output,
  an inspector at the side. Groups nest: a vertical group inside a panel of a horizontal one.
- The sizes the user drags to are reported when a drag ends; an app that keeps them across launches saves them and
  passes them back as each panel's `preferredSize`.
- Search terms: resizable, resizable panels, split view, split pane, splitter, divider, panel group, drag to resize,
  sidebar width.

## When not to use

| Need | Use instead |
|---|---|
| A line between sections that is not dragged | [Separator](separator.md) |
| A panel that slides in over the page | [Sheet](sheet.md) |
| Columns of a table the user resizes | [DataTable](data-table.md) (its own column handles) |
| The edge of a container that is not one of a group's panels (a dock's edge) | `nsh/base`'s `ResizeHandle` (Rust) |
| Views of one page, one at a time | [Tabs](tabs.md) |

## Built on

`nsh/base`'s resizable module (`crates/nsh-base/src/resizable/`): `ResizablePanelGroup` and `ResizablePanel`. They
have no look; this library adds it. What `nsh/base` already does, not rewritten:

| Provided by `nsh/base` (not rewritten here) | |
|---|---|
| Layout | The group fills its parent and lays its panels out along `axis`; a panel with a size has it as its flex basis (within its range), shrinks while the group is too small and comes back to it when there is room; panels without one share the rest; when every panel has one they share a wider group in proportion; `fixed` panels keep their size; a group too short for its panels' minimums shares its length in proportion to them; on the desktop each handle's line takes 1 point between the panels it divides, so they share what is left |
| Handles | One per boundary between two panels, placed by the group (the app writes none): a band 9 points thick centered on the boundary, the resize cursor, a hit slop of 10 more points on either side on touch screens |
| Drags | Followed in the core frame by frame, no round trip to JS: the panel before the handle takes its size at the press plus the drag's offset, growing from the panels after it (nearest first) as far as their `minSize` lets it, shrinking below its own minimum from the panels before it; reported once, when the drag ends |
| Events | The group's `onResize({ sizes })` and each changed panel's `onResize({ size })`, when a drag (or a screen reader's step) ends |
| Order | The panels as they are laid out (left to right, top to bottom; right to left in a right-to-left layout), whatever order the app made them in |
| Accessibility | Each handle `adjustable`, its value the size of the panel before it in that panel's range, `increment` / `decrement` actions moving it 10 points; its label (`handleAccessibilityLabel`) |
| Terminal | Each handle is a `│` / `─` line a Cell wide, focusable, moved by the arrows; this library's look does not apply there |

This library adds the look: the line on each boundary, the indicator that rides on it while the pointer engages the
handle, and the grip (`handleThumb`).

### Props and `nsh/base`'s

| `nsh/base` | Here | Why |
|---|---|---|
| `ResizablePanelGroup` `axis`, `disabled`, `onResize` | The same | A1 |
| `handleClass` / `handleStyle` | The same: the line on each boundary | A1, P2; the library's look comes first, the app's after it |
| `handleThumbClass` / `handleThumbStyle` | The same, with `nsh/base`'s meaning: given, a thumb shows on each handle, the app's alone (in place of the indicator); with `handleThumb`, after the library's grip | A1, P2, S3 |
| `handleAccessibilityLabel` | The same | A1, R3 |
| `renderHandle` | Not exposed | The indicator and the grip are `nsh/base`'s thumb (`handleThumb`, `handleThumbClass`); a render prop for content of the app's inside the line can be added later (V2) |
| `children` | The same: the panels | |
| `ResizablePanel` `size` | `preferredSize` | `size` is the library's `Size` everywhere (`tests/api.rs`, T1), and `defaultSize` would claim a controlled `size` (C1). `nsh/base` calls it "the size it wants" (Decisions 2) |
| `minSize`, `maxSize`, `fixed`, `onResize({ size })` | The same | A1 |
| `visible` | Not exposed | A word the rules replace (N4); a panel the app shows and hides is one it adds and removes (`<If>`): the others take its space and give it back (Decisions 3) |
| `ResizeHandle` (Rust, a container's own edge) | Not wrapped | Not a panel group's handle: see "When not to use" |

### No `ResizableHandle`

Web libraries have the app write a handle between two panels (`<ResizableHandle withHandle />`). `nsh/base`'s group
places a handle on every boundary itself and draws them all from the group's props, so this library has no handle
component: the grip is the group's `handleThumb`, and the handles' parts are the group's. A handle component would only
carry a look, matched to a boundary by its place, and leaving it out would still leave a handle there (Decisions 1).

### Implementation

- `#[component] fn ResizablePanelGroup` whose root is `nsh_base::resizable_panel_group()`; `axis`, `disabled`,
  `handleAccessibilityLabel` and `children` (lazy: made where `nsh/base`'s group places them) passed through,
  `onResize` forwarded.
- `#[component] fn ResizablePanel` whose root is `nsh_base::resizable_panel()`, so the group sees it as its direct
  child; `preferredSize` is passed as `nsh/base`'s `size`, `minSize`, `maxSize`, `fixed` and `children` as they are,
  `onResize` forwarded. No look: the panel and its content are the app's (`class`, `style`).
- **The line** is `nsh/base`'s handle indicator, given its look as classes generated from the resolved tokens before
  the app's `handleClass` (conventions, "Drawing": a part of an `nsh/base` component): `resizable-handle-thickness`
  across the boundary (`w-[1px]`, `h-[1px]` on a vertical group), the whole boundary along it, fill
  `resizable-handle`, and `group-active:` fill `resizable-handle-active` (the band is `nsh/base`'s group: pressed or
  dragged), which is `resizable-handle` by default: the line keeps its color, the indicator marks the handle held
  (Decisions 5). `handleStyle` is merged last.
- **The indicator** is `nsh/base`'s handle thumb too (below), while there is no grip and no thumb of the app's: a pill
  centered on the line, drawn upright (`resizable-handle-indicator-thickness` across the line,
  `resizable-handle-indicator-length-active` along it, fully rounded, fill `resizable-handle-indicator`), turned a
  quarter on a stacked group by `nsh/base`. At rest it is not seen (`opacity-0`, `scale-y-0`); `group-hover:` shows it
  at `resizable-handle-indicator-length-hover` and `resizable-handle-indicator-opacity-hover`, `group-active:` (pressed
  or dragged, ranked after hover) at `resizable-handle-indicator-length-active` and
  `resizable-handle-indicator-opacity-active`. Its length changes as a `scale-y` of the longer of the two lengths, so it
  transitions natively (NSH gaps 5), with its opacity: Tailwind's `transition` (NSH 0.9.1 has no `transition-[…]`) over
  `duration-fast`, the library's easing (`ease-in-out`), none with reduced motion. A disabled group has no indicator.
- **The grip** is `nsh/base`'s handle thumb, one view per handle that stays as the handle's state changes (so
  `group-hover:` / `group-active:` changes of its classes transition), which `nsh/base` centers on the line and turns
  a quarter on a stacked group. While `handleThumb`, the library gives it its look as generated classes before the
  app's `handleThumbClass`: `resizable-handle-thumb-width` × `-height` (12 × 16), `resizable-handle-thumb-radius`
  corners, fill `resizable-handle-thumb` (`border`; `muted` in dark, where `border` is see-through and would show the
  line through the grip), `opacity-disabled` while `disabled`. Its six dots are drawn over the fill as
  six radial gradients (two columns of three, `resizable-handle-thumb-dot-size` across and a dot apart, in
  `resizable-handle-thumb-foreground`, placed as shares of the grip so a grip the app resizes keeps them in its
  middle): the thumb holds no views. They are its style, under the app's `handleThumbStyle` (NSH gaps 2). No icon is
  drawn: the grip has no SVG and adds no `IconName`.
- `handleThumbClass` and `handleThumbStyle` mean what they mean in `nsh/base`: either given, each handle has a thumb,
  the app's alone without `handleThumb`. `nsh/base` gives each handle one thumb, so the indicator, the grip and a thumb
  of the app's take turns on it: the grip while `handleThumb` (the app's classes after it), else the app's thumb when
  it gives one, else the indicator (Decisions 6).

## API

### Components

| TSX | Rust builder | What |
|---|---|---|
| `ResizablePanelGroup` | `resizable_panel_group()` | The group: lays out its panels and places a handle on each boundary |
| `ResizablePanel` | `resizable_panel()` | A panel, a direct child of the group |

### `ResizablePanelGroup`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `axis` | `axis` | `"horizontal"` \| `"vertical"` (`Axis`) | `"horizontal"` | Side by side (dragged left and right) or stacked (dragged up and down) |
| `disabled` | `disabled` | `boolean` | `false` | No drags: the handles stay where they are (a locked layout); the default cursor, no indicator, the grip dimmed |
| `handleThumb` | `handle_thumb` | `boolean` | `false` | The library's grip on each handle's line (the handle's thumb), showing that it can be dragged, in place of the indicator (Decisions 4, 6) |
| `handleAccessibilityLabel` | `handle_accessibility_label` | `string` | — | What screen readers say for each handle: what it resizes ("Sidebar width") |
| `handleClass` / `handleStyle` | `handle_class` / `handle_style` | | — | Each handle's line: thickness (`w-[3px]`), color; after its look |
| `handleThumbClass` / `handleThumbStyle` | `handle_thumb_class` / `handle_thumb_style` | | — | Each handle's thumb (`nsh/base`'s): given, a thumb shows even without `handleThumb` (the app's alone, in place of the indicator); with it, after the library's grip. Drawn upright and turned a quarter on a vertical group, so one class fits both; `group-hover:` / `group-active:` restyle and transition it |
| `class` / `style` | `class` / `style` | | — | The group, which fills its parent (`size-full`) unless its class says otherwise |
| `children` | `.child(..)` | `ResizablePanel`s | — | The panels, its direct children |

| Event | Rust | Payload | When |
|---|---|---|---|
| `onResize` | `on_resize` | `{ sizes: number[] }` | A drag of a handle (or a screen reader's step) ended and moved it: every panel's size along the axis, in the order they are laid out |

### `ResizablePanel`

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `preferredSize` | `preferred_size` | `number \| null` | — | The size it wants along the group's axis, in points, within its range: it shrinks while the group is too small and comes back when there is room. Left out, it shares what the panels with a size leave. A drag gives it the user's size until the app passes a new value; pass back what `onResize` reports to keep it |
| `minSize` | `min_size` | `number` | `100` | The smallest it gets |
| `maxSize` | `max_size` | `number \| null` | — (no limit) | The largest it gets |
| `fixed` | `fixed` | `boolean` | `false` | It keeps its size when the group grows or shrinks (a sidebar, an inspector); its own handle still resizes it. It takes a `preferredSize`, and one panel of the group should not be fixed |
| `class` / `style` | `class` / `style` | | — | The panel: its fill, padding (its size along the axis is the group's) |
| `children` | `.child(..)` | elements | — | The content; a nested `ResizablePanelGroup` fills it |

| Event | Rust | Payload | When |
|---|---|---|---|
| `onResize` | `on_resize` | `{ size: number }` | A drag of one of the group's handles ended and changed its size: the new one, to pass back as `preferredSize` |

No `size` and no variants: a group has one look; the line's thickness, the indicator's and the grip's size are tokens.

### Parts

| Part | What | Customize with |
|---|---|---|
| root | The group | `class` / `style` |
| `handle` | The line on each boundary, in the middle of the handle's band | `handleClass` / `handleStyle` |
| `handleThumb` | What rides on each line: the indicator by default, the library's grip while `handleThumb`, the app's thumb with only its classes or style | `handleThumbClass` / `handleThumbStyle` |
| panel | Each `ResizablePanel` | its `class` / `style` |

`handleClass` reaches `nsh/base`'s band as a group: `group-hover:` restyles the line while the pointer is over the
band, `group-active:` while it is pressed or dragged.

## Variants and sizes

### Look

| Part | In classes | This library |
|---|---|---|
| line | `bg-border w-px` (`h-px` stacked) | `resizable-handle` (`border`), `resizable-handle-thickness` (1) across, the whole boundary along it |
| line, pressed or dragged | — | `resizable-handle-active` (`resizable-handle`): the line keeps its color; the indicator marks the boundary held |
| indicator | — | A pill on the line, 3 across (`resizable-handle-indicator-thickness`), fully rounded, fill `resizable-handle-indicator` (`muted-foreground`); none at rest |
| indicator, hover | — | 20 long (`resizable-handle-indicator-length-hover`) at 0.35 (`resizable-handle-indicator-opacity-hover`) |
| indicator, pressed or dragged | — | 44 long (`resizable-handle-indicator-length-active`) at 0.9 (`resizable-handle-indicator-opacity-active`); grows and solidifies over `duration-fast` |
| grip | `bg-border h-4 w-3 rounded-xs border`, a `grip-vertical` icon of 10 | Fill `resizable-handle-thumb` (`border`; opaque `muted` in dark), 12 × 16 (`resizable-handle-thumb-width` / `-height`), corners `resizable-handle-thumb-radius` (`radius-xs`), six dots of `resizable-handle-thumb-dot-size` (1.5) a dot apart, in `resizable-handle-thumb-foreground` (`foreground`), drawn as gradients (no icon); turned a quarter when stacked |

The line is drawn over the boundary between two panels (half a point on either side of it), not between them: the
panels touch, so a panel's own edge or fill meets the line.

## States

| State | Look |
|---|---|
| At rest | The line alone (and the grip with `handleThumb`): a group with a dozen boundaries shows a dozen hairlines, no pills |
| Hover | The resize cursor (`nsh/base`'s); the indicator, short and faint |
| Pressed, dragged | The indicator, long and nearly solid; the line in `resizable-handle-active` (its own color by default); the grip as at rest |
| Disabled | The default cursor; the line as at rest; no indicator; the grip at `opacity-disabled` |

The indicator grows between these looks (its length and its opacity), over `duration-fast`, and at once with reduced
motion. Pressed and dragged look the same: classes see both as `group-active:` (NSH gaps 4).

No focus ring: `nsh/base`'s handles take no keyboard focus outside a terminal (NSH gaps 1).

## Pointer and touch

- Pointer: the band is 9 points thick, with the resize cursor (`col-resize` side by side, `row-resize` stacked).
- Touch: `nsh/base` adds a hit slop of 10 points on either side across the band (29 in all, about a fingertip); the
  line and the grip keep their look. With no hover, the indicator shows while a finger holds the handle. A scroll view around the group does not take the drag over.

## Accessibility

`nsh/base`'s: each handle is `adjustable`, named by `handleAccessibilityLabel`, its value the size of the panel before
it within that panel's range; VoiceOver's swipe up and down and TalkBack's volume keys move it 10 points as a drag
would (reported with `onResize`; nothing while `disabled`). The line, the indicator and the grip are drawn only. Name the handles
(`handleAccessibilityLabel="Sidebar width"`): `nsh/base` gives them no name of their own.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:resizable -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `resizable-handle` | color | `border` |  |
| `resizable-handle-active` | color | `resizable-handle` |  |
| `resizable-handle-thickness` | length | `border-width` | 1 |
| `resizable-handle-thumb` | color | `light_dark(border, muted)` |  |
| `resizable-handle-thumb-foreground` | color | `foreground` |  |
| `resizable-handle-thumb-width` | length | `spacing × 3` | 12 |
| `resizable-handle-thumb-height` | length | `spacing × 4` | 16 |
| `resizable-handle-thumb-radius` | length | `radius-xs` | 2 |
| `resizable-handle-thumb-dot-size` | length | `border-width × 1.5` | 1.5 |
| `resizable-handle-indicator` | color | `muted-foreground` |  |
| `resizable-handle-indicator-thickness` | length | `border-width × 3` | 3 |
| `resizable-handle-indicator-length-hover` | length | `spacing × 5` | 20 |
| `resizable-handle-indicator-length-active` | length | `spacing × 11` | 44 |
| `resizable-handle-indicator-opacity-hover` | number | `0.35` | 0.35 |
| `resizable-handle-indicator-opacity-active` | number | `0.9` | 0.9 |
<!-- /tokens -->

- `resizable-handle` is the line (the handle's bare name, tokens.md); its thickness is drawn across the boundary,
  centered on it.
- The grip is `nsh/base`'s handle thumb, hence `resizable-handle-thumb-*`.
- The indicator is a part of its own (`resizable-handle-indicator-*`), drawn on the same thumb: its fill is the bare
  name; its length and opacity take the `-hover` and `-active` (pressed or dragged) state suffixes; at rest it has
  none. `resizable-handle-indicator-opacity-*` are kept between 0 and 1.

## Examples

TSX:

```tsx
import { signal, Text, View } from "nsh";
import { ResizablePanel, ResizablePanelGroup } from "nsh-longbridge";

const sidebar = signal(240);

<View class="h-80 rounded-lg border border-border">
  <ResizablePanelGroup handleThumb handleAccessibilityLabel="Sidebar width">
    <ResizablePanel
      preferredSize={sidebar()}
      minSize={160}
      maxSize={480}
      onResize={({ size }) => sidebar.set(size)}
    >
      <Text>Sidebar</Text>
    </ResizablePanel>
    <ResizablePanel>
      <ResizablePanelGroup axis="vertical">
        <ResizablePanel>
          <Text>Editor</Text>
        </ResizablePanel>
        <ResizablePanel preferredSize={120} minSize={60}>
          <Text>Output</Text>
        </ResizablePanel>
      </ResizablePanelGroup>
    </ResizablePanel>
  </ResizablePanelGroup>
</View>
```

Rust:

```rust
use nsh_core::{geometry::Axis, prelude::*};
use nsh_longbridge::{resizable_panel, resizable_panel_group};

let sidebar = signal(px(240.0));

resizable_panel_group()
    .handle_thumb(true)
    .handle_accessibility_label("Sidebar width")
    .child(
        resizable_panel()
            .preferred_size(move || Some(sidebar.get()))
            .min_size(px(160.0))
            .max_size(Some(px(480.0)))
            .on_resize(move |size: &Points| sidebar.set(*size))
            .child(text("Sidebar")),
    )
    .child(
        resizable_panel().child(
            resizable_panel_group()
                .axis(Axis::Vertical)
                .child(resizable_panel().child(text("Editor")))
                .child(resizable_panel().preferred_size(Some(px(120.0))).min_size(px(60.0)).child(text("Output"))),
        ),
    )
```


## NSH gaps

1. ★ **No keyboard focus on a handle.** Outside a terminal, `nsh/base`'s handles are no stop of the keyboard focus and
   take no arrow keys (its module says so: no event tells a view other than an input that it took the focus, so a
   handle cannot tell that the arrows are meant for it), so the focus ring web libraries draw on a focused handle
   (`focus-visible:ring`) would never show, and the library draws none. Keyboard users cannot resize; screen readers
   can (`increment` / `decrement`). The fix belongs in `nsh/base` (a focusable band that binds its axis's arrows while
   focused, as its `Slider`'s thumbs do and its terminal band already does); the library then adds the ring
   (`group-focus-visible:` on the line) with no API change.
2. **A class draws one gradient.** NSH's `bg-[image:…]` class takes a single gradient (it checks the value as one), so
   the grip's six dots cannot be a generated class before the app's: they are the thumb's style, under the app's
   `handleThumbStyle`. An app's class does not remove them (`handleThumbStyle={{ backgroundImage: "none" }}` does).
   When a class takes several gradients, the dots move into the generated class with no API change.
3. **A thumb centered on a 1-point line.** `nsh/base` centers a thumb half a point into the line, the middle of its
   default 1-point line, not of the line the app's `handleClass` draws: on a 3-point line (`w-[3px]`) the grip sits
   a point off its middle. Centering on the line's own thickness (a transform of half the line's size, which layout
   does not round) belongs in `nsh/base`.
4. **Pressed and dragged look the same.** `nsh/base`'s handle tells pressed from dragged (its `renderHandle` is
   told), but its thumb's classes see only `group-hover:` (the pointer over the band, also while it presses) and
   `group-active:` (pressed or dragged). The indicator has two engaged looks, hover and held, the held one the
   dragged look (a press is a drag's first moment). `renderHandle` cannot stand in: it draws its content again on
   each state, so nothing would transition. A `group-data-*` state of the band (pressed, dragged) in `nsh/base` would
   give a pressed look between the two with no API change.
5. **No length transition.** NSH transitions transforms, opacity, colors, shapes and clips natively, not a view's
   width or height, and a thumb's class has no clip of its own. The indicator is laid out at its longer length and
   scaled along the line (`scale-y`), so while it is shorter its rounded ends are flattened in proportion (at 20 of
   44, a 1.5-point end is drawn 0.7 deep). A width or height transition in NSH would let it change its length instead,
   with no API change.

## Decisions

1. **No `ResizableHandle`.** `nsh/base`'s group places and draws every handle; a handle component written between
   panels would only carry a look matched to a boundary by its place (fragile when a panel comes and goes), and
   leaving it out would not remove the handle. The grip is the group's `handleThumb`, the handles' parts the group's
   (`nsh/base`'s names). If a group needs a grip on one handle only, `handleThumbClass` can't single one out; a
   render prop could (V2).
2. **`preferredSize`, not `size`.** `size` is the library's `Size` (`xs` to `lg`) on every component that has it, and
   `defaultSize` (web libraries' name) would promise a controlled `size` (C1). `nsh/base`'s prop is the size the
   panel wants, which it keeps when there is room, and a new value from the app replaces the one the user dragged to:
   "preferred" says both. `onResize` keeps `nsh/base`'s payload, `{ size }`: the size the panel now has, which the app
   passes back as `preferredSize`.
3. **No `visible`.** `visible` is a word the rules replace (N4), and a panel shown and hidden is one the app adds and
   removes (`<If>`): the group orders panels by where they are laid out, the others take its space, and it comes
   back at its `preferredSize`. `nsh/base`'s `visible` keeps a hidden panel's content alive; it can be added under a
   name of the rules later (V2) if apps need that.
4. **`handleThumb`, `false` by default.** Whether the grip shows is a boolean named after its part (N2), the handle's
   thumb (`handleThumbClass`), rather than web libraries' `withHandle`. N2 and D3 make a part's visibility `true` by
   default; this one is `false`, as web libraries' grip is: the line alone is the usual look, the grip a choice for a
   group whose boundaries the user may not find, and `true` would change every group's look for the rare one.
5. **The indicator marks a drag; the line keeps its color.** The boundary the user holds is shown (desktop
   conventions: every state visible) by the indicator, which grows and solidifies as the pointer engages the handle,
   rather than by recoloring the whole line: a hairline that turns `ring` along a whole window's height is louder than
   it needs to be, and it changes at once where the pill eases. `resizable-handle-active` stays the line's fill while
   pressed or dragged, now `resizable-handle` by default; a theme that wants the line marked too sets it (`ring`, as
   before).
6. **One thumb, three looks.** `nsh/base` places one thumb on each handle's line, which stays one view as the
   handle's state changes (so its classes transition). The indicator is the default look on it. `handleThumb` puts
   the grip there instead, unchanged: the grip already shows where to drag at rest, and drawing both would need a
   second view `nsh/base` does not have. A thumb of the app's (`handleThumbClass` or `handleThumbStyle` without
   `handleThumb`) is the app's alone, as in `nsh/base` and as before: the indicator's state classes would otherwise
   leak into it (a `scale-y-0` at rest). An app keeps the indicator and tunes it with its tokens.
