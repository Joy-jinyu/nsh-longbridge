# API design

The rules every public API of this library follows: the components' props, events, parts, slots and refs, their Rust
faces, the types they use and the tokens. Apps use this library beside `nsh/base` and NSH's elements, so it speaks
NSH's vocabulary: one thing has one name, one shape and one behavior across the three. Each rule has an id (`E3`),
says where it comes from, and says how it is checked: by `tests/api.rs` (**test**) or by review (**review**).

Change this document before changing a rule. [conventions.md](conventions.md) says how a component is built and
drawn; this document says what its API looks like.

Sources cited below: NSH's [`docs/dev/api-naming.md`](https://github.com/longbridge/nsh/blob/main/docs/dev/api-naming.md)
(*naming*), [`docs/dev/components.md`](https://github.com/longbridge/nsh/blob/main/docs/dev/components.md)
(*components*), [`docs/dev/reactive-components.md`](https://github.com/longbridge/nsh/blob/main/docs/dev/reactive-components.md)
(*reactive*), and `nsh/base`'s components (`crates/nsh-base/src/<name>.rs` in NSH).

## Where a name comes from

- **A1. `nsh/base` first.** Where `nsh/base` has the same thing (the component this one wraps, or its sibling), its
  name, type and payload are taken as they are: `cleanable`, `closeOnPressOutside`, `onChangeEnd({ value })`,
  `DataTable`'s `hasMore`, `ContextMenuEvents`. This holds even where *naming* would say otherwise; the spec's
  Decisions says so. *(naming, "Where names come from"; review)*
- **A2. Then NSH's rules.** A name `nsh/base` does not have follows *naming*'s "Translation", "Conventions" and
  "Shapes that can grow", as this document restates them. *(review, and the tests below)*
- **A3. Then the look's vocabulary.** A name for what only this library has (a variant, a look, a part
  `nsh/base` does not draw) is shadcn/ui's when one exists and it breaks none of A2 (`variant="outline"`, `CardHeader`,
  `iconOnly`). *(README "Acknowledgments"; review)*
- **A4. A deviation is recorded.** A name that follows none of these, or breaks a rule here, has a row in its spec's
  Decisions with the reason, and an entry in `tests/api.rs`'s exceptions when a test sees it (see "Exceptions").
  *(review)*

## Components and their Rust faces

- **X1. One export per component**, PascalCase, the type's name (`#[component] pub fn Button` is `Button` in TSX); a
  part of a family is `<Component><Part>` (`CardHeader`, `DropdownMenuItem`). An export with NSH's name keeps it
  (`Input`, `Select`); an app using both renames one on import. *(components, "Writing a component"; review)*
- **X2. The Rust face, at the crate root.** For `Foo`: the component `Foo`, its element `FooElement`, its builder
  `foo()`, its props `FooProps`, its events `FooEvent` (or `NoEvent`), its ref API `FooApi`, its choice types
  `Foo<What>` (`ButtonVariant`, `ToastPlacement`). A part that takes another component's props and events reuses
  their types (`AlertDialogAction` takes `ButtonProps`, `ButtonEvent`). Everything is re-exported from `src/lib.rs`.
  *(components, "The API"; test `rust_exports_follow_the_components`)*
- **X3. Rust and TSX are one API.** Props are the `FooProps` fields (`snake_case` → `camelCase`: `icon_only` is
  `iconOnly`, setter `.icon_only(..)`), events the `FooEvent` variants (`Press` is `onPress`, `.on_press(..)`), choices
  the `PropEnum` variants (`MonthToggle` is `"monthToggle"`), methods the `FooApi` methods. Nothing is renamed by hand
  (`#[prop(rename)]`) except a part's test id (`inputTestID`, N1) and values whose names belong elsewhere (icon names,
  label keys). What Rust has beyond the props (a builder like `toast(..).show()`, a free function) mirrors a TSX
  function of the same meaning. *(naming, "Translation"; review)*
- **X4. A choice type** is a `#[derive(PropEnum)]` of the component (`ButtonVariant`), `foundation`'s (`Size`) or NSH's
  (`Placement`, `Align`, `Axis`, `OpenChangeReason`), never a second type for a thing one of those already is.
  *(review)*
- **X5. A data type** of the API is a `#[derive(JsObject)]` struct (`SelectItem`, `DateRangePreset`); one an event
  passes, or a method returns, is `#[non_exhaustive]`, so a field can be added (V2). *(naming, "Shapes that can
  grow"; review)*

## Names

- **N1. camelCase**, from the Rust field's `snake_case`; one word stays one word (`readonly`, never `readOnly`). A
  part's test id is `<part>TestID` (`#[prop(rename = "inputTestID")]`), as `testID` is the host's. *(naming,
  "Translation"; test `names_follow_the_rules`)*
- **N2. Booleans** are named after the state, positively: `disabled`, `open`, `checked`, `loading`, `invalid`; no
  `is` / `has` prefix (those are for read-only payload fields: `isAvailable`), no `Enabled` suffix where an adjective
  exists (`resizable`, `selectable`). Whether a part shows is a boolean named after the part, `true` by default
  (`scrollbar`, `caret`); where that name is a slot, `<part>Visible`. Never `show<Part>`, `shows<Part>`,
  `<part>Shown`, `<part>Hidden`. *(naming, "Conventions" / "States"; test `names_follow_the_rules`)*
- **N3. States mean one thing each**: `disabled` blocks interaction (and is announced), `readonly` allows selecting
  and focusing but not editing, `selected` is membership or the current item, `checked` a checkbox's value, `pressed`
  a toggle's, `invalid` the app's checks failing, `loading` an action running (not pressable, not dimmed).
  *(naming, "States"; conventions.md "Drawing"; review)*
- **N4. Words the rules replace**: `visible` / `onRequestClose` → `open` / `onOpenChange`; `source`, `uri` → `src`
  (what shows a resource) or `url`; `click` → `press`; `Begin` → `Start`; `hoverIn` / `hoverOut` → `mouseEnter` /
  `mouseLeave`; `*Component` slots → the slot's name; `Percent` → a fraction from 0 to 1; `position` is a `Point`,
  never a side (P below). *(naming, "Conventions"; test `names_follow_the_rules`)*
- **N5. String values** of the library's unions are camelCase words, the Rust variants' names (`"topLeft"`,
  `"inlineStart"`, `"monthToggle"`). Not: icon names (lucide's), label keys (kebab-case, conventions.md), HTML's
  `autocomplete` tokens, and NSH's own types passed on (`KeyboardType`). *(naming, "Translation"; test
  `enum_values_are_camel_case`)*
- **N6. Units**: lengths in points, times in milliseconds, shares as fractions from 0 to 1; one unit per quantity.
  *(naming, "Units"; review)*
- **N7. Placement.** Which side of something a thing goes on is a `placement` (the component's own) or
  `<part>Placement`, typed by a `Placement` union (NSH's `Placement`: `"top"`, `"bottom"`,
  `"left"`, `"right"`, or the component's `<Component>Placement`: `ToastPlacement`'s `"topRight"`); how it lines up
  along that side is `align` (NSH's `Align`). Never `position`, `side`, `anchor` or `location` for it: `position` is
  a `Point`. *(naming, "Sides and runs"; `nsh/base` `Popover::placement` / `align`; test `names_follow_the_rules`,
  `shared_props_have_one_type`)*

## Booleans or unions

- **U1. A state is a boolean; a mode is a string union.** A state is on or off and is what the user or the app
  toggles (`disabled`, `open`, `checked`, `loading`, `multiple`). A mode is how the component is laid out, shown or
  drawn, which can gain a value later: `variant`, `size`, `orientation`, a presentation. A mode is never a boolean,
  even with two values today. So a dialog shown over the whole window is a value of its mode
  (`size="fullScreen"`), never `fullScreen: boolean`, as NSH replaced the window's `toggleFullScreen` with
  `WindowMode` `"normal" | "maximized" | "fullScreen"`. *(naming, "Shapes that can grow" and its `Window` rows;
  review)*
- **U2. A boolean that later needs a third value** is not widened to `boolean | "…"` (a value has one type): a new
  union prop takes its place, and the boolean stays, deprecated, until the next minor release (V3). *(naming,
  "Shapes that can grow"; review)*
- **U3. A part's visibility** is a boolean (N2); a choice of which part shows is a union (`bubble: "none" | "auto" |
  "always"`). *(review)*

## Events

- **E1. Names**: `on<Event>`, a present-tense verb or noun (`onPress`, `onChange`, `onOpenChange`, `onSelect`,
  `onConfirm`, `onCancel`, `onSubmit`, `onFocus`, `onBlur`); never past tense; never `on<Noun>Request` (an attempt is
  named after the act: `onCancel`); a phase is `<act>Start` / `<act>End` (`onChangeEnd`); never `click`. *(naming,
  "Conventions" / "Events" / "Press, not click" / "Begin and end"; test `names_follow_the_rules`)*
- **E2. Which event.**
  - `onPress`: an action with no value of its own (`Button`, a toolbar's `Toggle` pressed again). It never reports a
    value change.
  - `onChange({ <prop> })`: the component's value, the field named as the prop it reports (`onChange({ checked })`,
    `onChange({ pressed })`, `onChange({ value })`, `onChange({ page })`); a second value is `on<Value>Change`
    (`onQueryChange({ query })`, `onSelectionChange({ selection })`). The payload's first field is that prop.
  - `onOpenChange({ open, reason })`: an open state, with `nsh/base`'s reasons, reported once per request, before
    the state changes. `onOpen` / `onClose` are the lifecycle after the layer is shown / gone (also when the app
    closed it); `onCancel` an attempt to close without a choice, whether or not it closes.
  - `onSelect`: a menu item chosen (`nsh/base` `MenuItem`). `onConfirm({ value })`: a choice committed when a list
    closes (`Combobox`). `onSubmit({ value })`: a field's Return.
  - `on<Value>Change` without a prop reports a state the app reads but does not set (`onStatusChange({ status })`).

  *(naming, "Conventions"; `nsh/base` `Switch`, `Select`, `Popover`, `MenuItem`; test `controlled_values_pair_up`
  for the payload's field, review for the choice)*
- **E3. Payloads**: one object, even with one field, its fields named as the props they report; an event with
  nothing to report passes nothing. In Rust a variant of one unnamed field is named with `#[args(<field>)]`
  (`#[args(checked)] Change(bool)`), several with `#[args(open, reason)]`. A payload of its own type
  (`#[args(event)] RowPress(DataTablePress)`) is a struct made for that event, never a data type of the API (an item,
  a value) passed as the payload. *(naming, "Payloads"; components, "The API"; test `payloads_are_objects`)*
- **E4. Press payloads.** A press event carries what NSH's `PressEvent` carries, on the press event itself: `onPress(e)`
  with `{ position: Point; pagePosition: Point; modifiers: Modifiers; clickCount: number; pointerType: PointerType |
  null }`. `clickCount` is NSH's (1 a click, 2 a double click, 0 from the keyboard or an assistive technology, as the
  DOM's `detail`); `pointerType` is NSH's `ContextMenuEvent` field (`"mouse"`, `"pen"`, `"touch"`; `null` for no
  pointer). There is no `source` enum: a keyboard press is `pointerType: null`. The same payload goes with
  `onPressDown`, `onPressUp` and `onLongPress` where a component has them. Until NSH's own `PressEvent` carries
  `pointerType`, the library declares its own `#[non_exhaustive]` `JsObject` with exactly these fields, named
  `PressEvent` as NSH's (an app importing both renames one, X1), and moves to NSH's when it does.
  *(naming, "Payloads" and its `onPress` row: NSH made every element's `onPress` pass a `PressEvent`; review)*
- **E5. One act, one event.** An act is not reported twice (no `onPressInfo` / `on<Event>Details` beside
  `on<Event>`): data an event lacks is added to its payload (E3, V2). In Rust, giving a data-less event a payload
  changes its listeners' type (`.on_press(move || ..)` becomes `.on_press(move |e: &PressEvent| ..)`, or
  `move |_: &_| ..`), a breaking change (V1):
  the library's press events (`Button` and the parts that take its props, `Toggle`, `TabsTrigger`, the actions of
  `SelectionBar` and `InputGroup`) gain E4's payload together, once, as one recorded exception to V1 with its
  migration in the release notes. A new press event has E4's payload from its first release. *(naming,
  "Payloads": "an event … can gain an object later"; review)*
- **E6. Emitted for the user's acts.** A prop the app sets emits nothing (a controlled `value` set by the app is no
  `onChange`), except the lifecycle events (`onClose` also when the app closed it). An event the component forwards
  from `nsh/base` keeps its name, payload and timing. *(components, "Events"; `nsh/base` `Popover`; review)*

## Controlled and uncontrolled

- **C1. Value state**: `value` + `onChange({ value })` (the field named as the prop: `checked`, `pressed`, `page`),
  the app owning the value. Where `nsh/base`'s counterpart can keep its own value, the library's can too: `value` is
  `T | null` (left out: uncontrolled) and `defaultValue` is its start. A `default<X>` always has its `x` and an event
  reporting `x`. Where `nsh/base` is controlled only (`Checkbox`, `Switch`, `Toggle`), so is the library's: no
  `default<X>`. *(naming, "Conventions" / "Value state"; `nsh/base` `Slider::default_value`, `Switch`; test
  `controlled_values_pair_up`)*
- **C2. Open state**: `open` (`boolean | null`, left out: uncontrolled) + `onOpenChange({ open, reason })`,
  `defaultOpen` when uncontrolled; never `visible`, `show` / `hide` props or `onRequestClose`. *(naming, "Open
  state"; test `controlled_values_pair_up`)*
- **C3. Dismissal flags**: `closeOn<Trigger>`, positive, `true` by default (`closeOnEscape`,
  `closeOnBackdropPress`, `closeOnPressOutside`, `closeOnSelect`); the attempt is reported either way. *(naming,
  "Dismissal flags"; review)*
- **C4. A second value** of one component is its own controlled pair (`query` / `defaultQuery` /
  `onQueryChange({ query })`). *(naming, "Value state"; `nsh/base` `Select::query`; test
  `controlled_values_pair_up`)*

## Defaults, optional and required

- **D1. Optional by default.** Every prop may be left out, except what the component means nothing without
  (`Pagination`'s `page` and `totalPages`, `Icon`'s `name`): those are required, a plain field with no default.
  *(components, "The API": `label: Prop<SharedString>` is required in TS; review)*
- **D2. An identifier the app matches on is required** (an item's `value`, an action's `id`): it is the app's, never
  derived from what is shown. *(naming, "Shapes that can grow"; `nsh/base` `AlertDialogAction.id`; review)*
- **D3. Defaults are the neutral value**: booleans `false`, except a part's visibility and `closeOn<Trigger>` (`true`);
  `variant` `"default"`; `size` `"md"`; a number its documented value. `#[prop(default)]` or
  `#[prop(default = …)]` sets it; the doc comment and the spec's table say it. *(review)*
- **D4. `T | null`** (`Option<T>`) only where "not given" means something of its own: uncontrolled (C1, C2), automatic
  (`hitSlop` on touch screens), or taken from a context (`size` inside a group: `Size | null`). Otherwise the prop has
  a default. *(review; test `shared_props_have_one_type` for `size`)*
- **D5. One type per value**: never `string | number` or `boolean | string`. *(naming, "Shapes that can grow";
  review)*
- **D6. A host's convention and a screen's choice** ([tokens.md](tokens.md), "Host conventions"). A prop for what a
  host-convention token also decides falls in one of two kinds, by one test: does a screen have a good reason to
  turn the part on, or to pick a value, whatever the host's convention?
  - No: a platform's convention only (the "×" of a `DialogContent`, a `SheetContent` or a toast). The host decides,
    and the app can only take the part away: the prop is a `boolean`, default `true`, and the part is drawn while
    the prop and the token both say so; `true` never forces in what a host leaves out. What the host alone decides
    and an app never needs to turn off (where toasts stack, `toast-placement`) has no prop; a screen that needs
    another value sets the token in a `ThemeScope`.
  - Yes: a choice a screen makes for its own reasons (`DataTable`'s `stripe`: few tables want their rows striped;
    `NumberInput`'s `controlsRight`: a narrow place, a table's cell; `Input`'s `cleanable`: a search or filter field;
    `TabsList`'s `overflow`: a list whose tabs must all stay in sight). The prop is optional (`T | null`, D4): left out,
    the token decides; given, the prop wins.
  *(a maintainer's decision)*

## Parts, classes and styles

- **P1. The root** takes the app's `class` and `style` as a view does (NSH's host props), merged last. A component
  declares `class` / `style` itself only when they go to another part than its host (an overlay's panel: `Popover`,
  `DialogContent`), and its doc comment says which. *(components, "The host node and ids"; conventions.md "API";
  test `parts_pair_class_and_style`, `shared_props_have_one_type`)*
- **P2. Each part** takes `<part>Class` and `<part>Style`, always both. The part is named after `nsh/base`'s part
  where it wraps one (`track`, `thumb`, `indicator`), else after what it is (`label`, `icon`, `content`); the name
  never repeats the component (`contentStyle`, not `popoverContentStyle`). The spec's Parts table lists each.
  *(naming, "Parts"; test `parts_pair_class_and_style`)*
- **P3. Entrance and exit looks** of a part are `<part>StartingClass` / `<part>StartingStyle` (its first frame) and
  `<part>EndingClass` / `<part>EndingStyle` (while it goes), always the four together where the part animates in and
  out; a component that is itself the animated bubble drops the part (`startingClass`, as `nsh/base`'s `Tooltip`).
  *(naming, the `popupStartingClass` row; `nsh/base` `Popover`, `Menu`, `ContextMenu`; test
  `parts_pair_class_and_style`)*
- **P4. Part style types**: a text part's style is `TextPartStyle` (`StyleProp<TextStyle>`), a field's
  `InputPartStyle`, any other `Style` (`StyleProp<ViewStyle>`). *(review)*
- **P5. Colors are tokens or styles**, never props (`placeholderColor` is a style key). A look for one screen is the
  app's `class`, `style` or a `ThemeScope`, not a prop. *(naming, "Colors are styles"; conventions.md "Out of
  scope"; review)*
- **P6. States are variants**, not props: `hover:`, `active:`, `focus:`, `disabled:`, `selected:`, `checked:`,
  `expanded:` in the classes; no per-feedback props (`activeOpacity`). *(naming, "State styles"; review)*

## Slots, children and renderers

- **L1. Slots** are named after what they are (`trigger`, `empty`, `fallback`, `overflow`, `header`, `footer`):
  `Prop<Option<Slot>>`, never a `*Component` suffix or a render function for static content. *(naming, "Slots";
  components, "The API"; review)*
- **L2. Render functions** are `render<Thing>` (`renderItem`, `renderCell`), given an object of what the thing is,
  never its state (states are the row's classes). *(components, "The API"; `nsh/base` `Select::render_item`; review)*
- **L3. Children** are the content (`children: Prop<Children>`); a string child is wrapped in the `label` part.
  `#[prop(lazy)]` for content made only while shown (a popup's). *(conventions.md "API"; review)*
- **L4. Composition over switches**: a structure is parts (`CardHeader`, `CardContent`), not booleans that show or
  hide pieces of fixed markup. Options a list draws by the thousand are data (`items`), as `nsh/base` takes them.
  *(conventions.md "API"; review)*

## Refs and methods

- **M1. A ref's methods** are an API type: `#[methods] impl FooApi`, registered with `cx.methods(..)` and named by
  `#[component(methods = FooApi)]`; TSX gets `FooRef`, Rust `ComponentRef::api::<FooApi>()`. *(components,
  "Methods"; test `rust_exports_follow_the_components`)*
- **M2. A method is an act, not state**: `focus`, `blur`, `setSelection(start, end)`, `insertText(text)`,
  `scrollToRow(row, animated?)`. What the app owns is a prop; a value read is a method returning it (a `Promise` in
  TSX). Replacing a whole value is `set<Field>`. *(naming, "Navigation verbs" and "Shapes that can grow"; review)*
- **M3. Commands never throw**: given an unknown id or an index out of range, a method returning nothing does
  nothing and logs a warning. Parameters that may grow are one options object. *(components, "Methods"; naming,
  "Shapes that can grow"; review)*
- **M4. Each component has its own ref type** (`CheckboxRef`, `InputRef`); a method added to one never appears on
  another's. *(naming, "Shapes that can grow"; review)*

## Accessibility and test ids

- **R1. Host props pass through.** `testID`, `accessibilityLabel`, `accessibilityHint`, `role`, `accessibilityState`,
  `tooltip`, `onLayout`, the mouse events and the other host props reach the component's root without being declared.
  A component declares one only to route it to the part that needs it (the press target, the text field inside), with
  the same name and type, and its doc comment says where it goes. *(components, "The host node and ids":
  `HOST_PROPS`; test `shared_props_have_one_type`)*
- **R2. Roles**: an element's accessibility role is `role: Prop<Option<AccessibilityRole>>` (TSX
  `AccessibilityRole | null`), as `nsh/base`'s `Button`, `Checkbox` and `MenuItem` take it. Never a `semantics` enum
  or a `<role>Semantics` boolean. A group that behaves as another pattern (a toggle group that is a radio group:
  one value, arrows that select) says so with its own mode (`multiple`), and its items' roles follow from it.
  *(naming, "Roles, not looks"; test `names_follow_the_rules` for `semantics`, `shared_props_have_one_type` for the
  type)*
- **R3. Labels**: a control whose content may have no text (`iconOnly`, an icon button) takes `accessibilityLabel`;
  a part with its own label is `<part>AccessibilityLabel` (`previousAccessibilityLabel`). The library's own words
  (a default label, "Loading") go through `labels` and are translatable. *(naming, "Roles, not looks";
  conventions.md "API"; test `shared_props_have_one_type` for `iconOnly`)*
- **R4. Test ids of parts**: a part a UI test must find and the app cannot reach (a text field inside the component)
  takes `<part>TestID`, as `nsh/base`'s `inputTestID` and `searchTestID`. *(`nsh/base` `Combobox`, `Select`; test
  `names_follow_the_rules` for the casing)*
- **R5. Decorative components** are hidden from accessibility and take no accessibility props. *(conventions.md
  "Drawing"; review)*

## Tokens

- **K1. Names** are kebab-case, `<component>[-<variant>][-<part>]-<property>[-<state>]` as [tokens.md](tokens.md) sets
  them, starting with the component's name, its module's or its family's (`input-*`, `popover-*`, `menu-*`,
  `scrollbar-*`), each with a doc comment. A text tier's line height is the one name with a double hyphen, Tailwind
  4's `<tier>--line-height` (`text-sm--line-height`). *(tokens.md "Component tokens", "Text tiers"; test
  `tokens_are_named_for_their_component`, `tokens`)*
- **K2. A token's name is public API**: apps write it in theme files and `ThemeScope`s. Renaming or removing one
  is breaking (V1); its default is the look (V4). *(review)*

## Documentation

- **S1. Every component has a spec**, `docs/components/<name>.md`, and a row in the index, `docs/components/README.md`
  (a family shares its root's spec). *(conventions.md "What each component delivers"; test
  `every_component_has_a_spec`)*
- **S2. Every prop, event and method** has an English doc comment, which is its TypeScript doc, and a row in the
  spec's API tables (TSX name, Rust name, type, default, notes). *(components, "Writing a component"; test
  `every_export_is_documented`, `every_prop_event_and_method_is_in_its_spec`)*
- **S3. The spec compares** the component with its `nsh/base` counterpart (Built on): each of `nsh/base`'s props,
  events, parts and slots is taken as is, renamed (why), or not exposed (why). *(naming, "Features as well as
  names"; review)*

## Versions

- **V1. Within `0.1.x` the public API only grows** (README). Breaking, and so not made within `0.1.x`:
  - removing or renaming an export, a prop, an event, a method, a part (`<part>Class` / `<part>Style`), a slot, a
    `PropEnum` value or a token;
  - changing a type in a way that rejects what was accepted: narrowing a TSX type, any change of a Rust field's or
    variant's type, making an optional prop required;
  - changing a default, or what a value means (a prop that now does something else for the same value);
  - removing, renaming or retyping a payload field; giving a data-less event a payload (Rust listeners, E5); passing
    a different payload type;
  - adding a variant to a Rust enum an app matches on that is not `#[non_exhaustive]` (an event enum, a payload's
    enum such as `AvatarStatus`);
  - an event no longer emitted where it was, or emitted in another order relative to the others.
- **V2. Not breaking** (additive): a new export; a new optional prop whose default keeps the behavior and the look; a
  new event; a new method; a new value of a union an app passes in; a new field of a `#[non_exhaustive]` payload or
  returned object; widening an input type; a new token whose default keeps the look.
- **V3. Deprecation**: a replaced name keeps working until the next minor release; its doc comment starts with
  `Deprecated:` and names the replacement, and the spec marks it.
- **V4. Looks**: a token default or a drawn look that changes is not an API change, but the pull request says so with
  before and after screenshots (conventions.md "What each component delivers").

## How a new or changed API is made

- **W1. The spec first.** The spec's API tables change in the pull request that changes the code, or in one before
  it, and say how each new name follows this document. A new component's spec has its Built on comparison (S3)
  before its code. *(conventions.md "API")*
- **W2. The pull request lists the API changes**: each added or changed prop, event, method, part, slot, type and
  token, its rule ids here, and whether it is breaking (V1). A breaking change or a new exception is a maintainer's
  decision. *(review)*
- **W3. `tests/api.rs` passes.** It checks what can be read from the generated specs: documentation, spec coverage,
  names, payloads, controlled pairs, parts, shared types, enum values, Rust exports and token names.

## Exceptions

A rule an already released name breaks is not fixed by renaming it (V1). The name is listed in `tests/api.rs` with
its reason (`NAMES`, `CONTROLLED`, `WITHOUT_SPEC`, `KEBAB_VALUES`, `NSH_TYPES`), so new code cannot copy it unnoticed,
and a test fails once an exception no longer applies. The next minor release revisits each one.

A breaking change within `0.1.x` is made only as a maintainer's decision, recorded here with its migration. Recorded:

- **Press events carry a `PressEvent` (E4, E5).** `Button`'s `onPress` (and so `AlertDialogAction`,
  `AlertDialogCancel` and `DialogClose`'s), `SelectionBarAction`'s and `InputGroupButton`'s, data-less until then,
  pass a `PressEvent`, together with the new `onPress(e)` of `Toggle` and `TabsTrigger`. TSX listeners are
  unchanged. Rust listeners take the event: `.on_press(move || ..)` becomes `.on_press(move |_: &_| ..)` (`move |_|
  ..` does not compile: the argument must be a reference), or `.on_press(move |e: &PressEvent| ..)` to read it;
  with NSH's prelude glob-imported too, name `nsh_longbridge::PressEvent` by its path or rename it on import. The
  first exception to V1 within `0.1.x`; a press event added later has the payload from its first release. A Rust
  `match` on `ButtonEvent::Press`, `SelectionBarActionEvent::Press` or `InputGroupButtonEvent::Press` binds the
  payload: `ButtonEvent::Press(e)` (or `Press(_)`).
- **Delete and Backspace no longer clear a `DatePicker` (V1: an event no longer emitted where it was).** `nsh/base`
  now clears with them only a `cleanable` picker, and the library's takes no `cleanable` yet, so neither path
  (`confirm` included) reports `onChange(null)` for them. Followed on both paths, as the maintainer decided; an app
  gives the user its own clear control until `cleanable` comes with its clear button
  ([date-picker.md](components/date-picker.md), NSH gaps 16).
- **The controls' type tokens are `text-control` (V1: renaming a token).** NSH reads a theme file's `font-*` name as a
  font family, so `font-size` and `font-size-xs` to `-lg` could never be set in a theme file nor named by its `calc()`,
  and NSH 0.9 refuses a file that names them. Renamed into Tailwind 4's type namespace, `text-control` and
  `text-control-xs` to `-lg` (Rust `TEXT_CONTROL*`), with no alias, as the maintainer decided: few apps used them, and
  moving to NSH 0.9 has them edit their theme file anyway. `tests/tokens.rs` keeps every number token off `font-*` names
  (`font-weight-*` aside, which NSH reads as numbers). The tokens derived from them keep their names (`icon-size-*`,
  `badge-font-size`, `input-font-size-md`). Migration:
  - A theme file copied from `themes/default.json` or a preset: rename the keys and the `var()`s that name them, or
    copy the file again. This turns the previous `themes/default.json` into the new one:

    ```sh
    perl -pi -e 's/"font-size(-xs|-sm|-md|-lg)?"/"text-control$1"/g; s/--font-size(-xs|-sm|-md|-lg)?(?![\w-])/--text-control$1/g' theme.json
    ```

  - TSX: a `ThemeScope`'s `tokens` and a `setTheme` theme name the new tokens (`tokens={{ "text-control": "13px" }}`).
  - Rust: `theme::seeds::FONT_SIZE` becomes `TEXT_CONTROL`, `theme::semantic::FONT_SIZE_XS` … `FONT_SIZE_LG` become
    `TEXT_CONTROL_XS` … `TEXT_CONTROL_LG`; rename the names passed to `set_tokens` and `provide_theme_scope` too.
- **`Toaster`'s `placement` is removed (V1: removing a prop).** Where the stack of toasts is is a host's convention,
  `toast-placement` ([tokens.md](tokens.md), "Host conventions"; D6), so an app no longer chooses it per `Toaster`.
  The token's default is the old default, `bottomRight`, so an app that did not set `placement` sees no change.
  Made as the maintainer decided.
  Migration:
  - TSX: drop `placement`. A screen that needs another place wraps its `Toaster` in a `ThemeScope` that sets the
    token, numbered in `ToastPlacement`'s order (0 `topLeft` … 5 `bottomRight`):
    `<ThemeScope tokens={{ "toast-placement": 1 }}><Toaster /></ThemeScope>`.
  - Rust: drop `.placement(…)`; `theme_scope().tokens(ScopeTokens::new().set("toast-placement",
    ToastPlacement::TopCenter as u8)).child(toaster())`.
- **`Toaster`'s and a toast's `closeButton` can only take the "×" away (V1: a default, and what a value means).** `true`
  used to show the "×" on every toast; it now leaves it to `toast-close-button-visible` (D6), whose default, 0, shows
  none. Made as the maintainer decided. `Toaster`'s default is now `true` (it was `false`), and `false`, on a toaster or
  a toast, still shows none, so an app that set neither sees no change. Migration: an app that showed the "×" with
  `closeButton` asks its host for `toast-close-button-visible` 1 (2: on hover), or sets it in a `ThemeScope` around its
  `Toaster` (`tokens={{ "toast-close-button-visible": 1 }}`); a toast that never times out gives the user a button of
  its own (an action, a cancel).
- **`DataTable`'s `stripe` is optional (V1: a Rust field's type).** It had a default of its own (`false`); left out,
  it now takes the host's convention from `table-row-stripe-visible` ([tokens.md](tokens.md), "Host conventions"),
  and given, it wins: striping a table is a screen's choice (D6). The token's default, 0, is the old default, so an
  app that sets neither sees no change.
  Migration:
  - TSX: nothing. The prop was optional and keeps its type.
  - Rust builders: a value (`.stripe(true)`) or a closure that returns one (`.stripe(move || on.get())`)
    still compiles. A `Signal<bool>`, `Memo<bool>` or `Prop<bool>` passed as it is no longer does: NSH turns a
    handle into a prop of its own type only. Pass a closure that reads it, or hold a `Signal<Option<bool>>`.
  - Rust code that names the field: `DataTableProps::stripe` is `Prop<Option<bool>>`. Wrap a value in `Some`, and
    read one with `.unwrap_or(…)`: `None` is "as the token says".
- **`NumberInput`'s `controlsRight` is optional (V1: a Rust field's type).** It had a default of its own (`false`);
  left out, it now takes the host's convention from `number-input-controls` ([tokens.md](tokens.md), "Host
  conventions"), and given, it wins: a screen may need the other layout for its own reasons (D6). The token's
  default, 0 (a minus and a plus at the ends), is the old default, so an app that sets neither sees no change.
  Migration:
  - TSX: nothing. The prop was optional and keeps its type.
  - Rust builders: a value (`.controls_right(true)`) or a closure that returns one
    (`.controls_right(move || on.get())`) still compiles. A `Signal<bool>`, `Memo<bool>` or `Prop<bool>` passed
    as it is no longer does: NSH turns a handle into a prop of its own type only. Pass a closure that reads it, or
    hold a `Signal<Option<bool>>`.
  - Rust code that names the field: `NumberInputProps::controls_right` is `Prop<Option<bool>>`. Wrap a value in
    `Some`, and read one with `.unwrap_or(…)`: `None` is "as the token says".

## What review checks

The tests read names and types; they cannot read meaning. A reviewer checks, with this document open: which event a
change reports (E2), that an act is reported once (E5), that a boolean is a state and not a mode (U1), that a
default is neutral (D3), that a required prop is an identifier or the component's whole meaning (D1, D2), that a
method is an act (M2), where a declared host prop goes (R1), that a part's name is `nsh/base`'s (P2), the spec's
comparison with `nsh/base` (S3) and the breaking list (V1).
