# Skeleton

Status: implemented (P1). A loading placeholder: while content has not arrived, a slowly pulsing block holds its future place and shape.

## Usage

- Placeholders for lists, cards, avatars and text on first load, so the layout does not jump.
- Search terms: skeleton, loading placeholder, shimmer placeholder.

## When not to use

- A button or a small area is waiting: use `Spinner` (a button's own `loading` already has one).
- The shape of the content is unknown, or loading is fast (< 300 ms): show nothing, or a `Spinner`; a skeleton far from
  the real shape makes the layout jump more, not less.
- Text that says what is loading ("Thinking…", "Generating…"): use `Shimmer`. A pulsing block says "loading" without
  drawing the eye; shimmering words say what the wait is for.

## Built on

`nsh/base` has no counterpart; this library draws a `view`. It has no behavior.

Width, height and corner shape are the app's, given with `class` / `style`
(`<Skeleton class="h-4 w-[250px]" />`). There is no default size: without one it is 0 × 0 and invisible.

## API

| TSX | Rust | Type | Default | Description |
|---|---|---|---|---|
| `class` / `style` | `class` / `style` | | | The root, which is the block; size and `rounded-full` go here |

No events, no children, no parts.

## Variants and sizes

- No `variant`.
- No `size` (none of `xs` / `sm` / `md` / `lg`): its size is the placeholder's shape, set by the app.

### Look

In classes: `animate-pulse rounded-md bg-accent`.

| | Value |
|---|---|
| Fill | `skeleton` |
| Corners | `skeleton-radius`; a round avatar placeholder takes `class="rounded-full"` (`class` is merged last and wins over the token) |
| Animation | Tailwind's `animate-pulse`: `skeleton-duration` (2000 ms, Tailwind's 2 s) per cycle, `cubic-bezier(0.4, 0, 0.6, 1)`, opacity 1 → 0.5 → 1, endless, while `skeleton-animate` is not 0 and nothing stops it (see "States"). Drawn as NSH's `Pulse` keyframes with that duration, which with 2000 ms is `animate-pulse` |

The period is `skeleton-duration`; the curve is no token, as NSH tokens cannot hold a curve. `skeleton-animate` only
turns the pulse on (1) or off (0); `skeleton-duration` 0 or less also stills it.

## States

- **Reduced motion**: no pulse, it stays opaque (`motion-reduce:animate-none`), in line with conventions.md (transitions
  go to zero under reduced motion). The component takes the animation off itself, and follows the setting as it
  changes; it does not rely on NSH's core starting no keyframe animation then. The pulse is decoration only, so
  stopping it loses nothing.
- **Out of sight**: no pulse while the app is not visible (`lifecycle()` is `background`: its windows minimized, covered
  or hidden, a hidden browser tab), nor while the app pauses the library's loops; it pulses again when that ends. See
  "Pausing".
- **`skeleton-animate` 0**, or `skeleton-duration` 0 or less: no pulse, for the app or for a `ThemeScope`.
- No hover / active / focus / disabled.

## Pausing

An endless animation keeps the display's clock running, so the pulse runs only while it can be seen and is wanted
(conventions.md, "Drawing"):

| What | How it stops |
|---|---|
| The app is out of sight | By itself: the skeleton reads NSH's `lifecycle()`, and the platforms give a hidden window no frames |
| Reduced motion | By itself |
| What only the app knows: one hidden window of several, a pane behind another, a list scrolled away, a power-saving mode | Rust: `foundation::motion::set_loops_paused(move \|\| hidden.get())`, which pauses every loop of the library on the surface (skeletons, spinners, indeterminate bars, shimmers) while the closure holds; it is read as a binding, so it follows the signals it reads. TSX and Rust: `skeleton-animate: 0` in the theme (`setTheme`, `set_tokens`) or in a `ThemeScope` around the part |

`foundation::motion::loops_paused()` is what the library's loops read (out of sight, or paused by the app); an app's
own loops can read it in a binding too.

`set_loops_paused` and `loops_paused` are Rust only, with no TSX counterpart (api-design.md X3): they take and read a
binding of the app's Rust code. A TSX app pauses the loops with the `skeleton-animate`, `spinner-animate`,
`progress-animate` and `shimmer-animate` tokens, in its theme or in a `ThemeScope`.

## Pointer and touch

No difference.

## Accessibility

- No Tab stop, no pointer events.
- Out of the accessibility tree (`accessible={false}`). The container says "loading": give it
  `accessibilityState={{ busy: true }}` or a label ("Loading comments"). The skeleton itself says nothing, since a screen
  often has a dozen of them and hearing each one is useless.

## Tokens

Generated from the code's declarations (`NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens`); a test keeps it current.
Values are those of `nsh/base`'s default theme.

<!-- tokens:skeleton -->
| Token | Type | Derived default | Value |
|---|---|---|---|
| `skeleton` | color | `accent` |  |
| `skeleton-radius` | length | `radius-md` | 8 |
| `skeleton-duration` | number | `2000` | 2000 |
| `skeleton-animate` | number | `1` | 1 |
<!-- /tokens -->

`skeleton` follows `accent` (`neutral`: light `oklch(0.97 0 0)`, dark `oklch(0.269 0 0)`).
## Examples

```tsx
import { Skeleton } from "nsh-longbridge";

<View class="flex-row items-center gap-4" accessibilityLabel="Loading profile" accessibilityState={{ busy: true }}>
  <Skeleton class="size-12 rounded-full" />
  <View class="gap-2">
    <Skeleton class="h-4 w-[250px]" />
    <Skeleton class="h-4 w-[200px]" />
  </View>
</View>
```

```rust
use nsh_longbridge::skeleton;

view().flex_row().items_center().gap_4()
    .child(skeleton().size_12().rounded_full())
    .child(
        view().gap_2()
            .child(skeleton().h_4().w(px(250.0)))
            .child(skeleton().h_4().w(px(200.0))),
    )
```

In Rust `skeleton()` implements `Styled`: size and corners chain on it and win over the default corners, as TSX's
`class` does.

## NSH gaps

- **A view scrolled out of sight keeps animating.** Verified on NSH 0.7: a window none of which shows gets no frames
  (endless keyframes have no deadline, so only frames move them: NSH's `docs/dev/animation.md`, "Deadlines"), and
  `lifecycle()` says `background` on every platform, which the skeleton follows. What NSH does not tell a view is
  that it is clipped away by a scroll view or covered inside its own window, and one frame clock drives every window
  of an app, so a hidden window's loops step while another window shows. Workaround: the app says so
  (`motion::set_loops_paused`, or `skeleton-animate: 0` in a scope). A per-view "on screen" signal would let the
  loops stop by themselves there too.

## Decisions

None.
