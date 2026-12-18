# Working on nsh-longbridge

A component library for NSH apps: this library's look on `nsh/base`'s behavior, one Rust implementation for TSX and
Rust apps. These notes are for contributors and coding agents alike. `CLAUDE.md` imports only this file: keep it short,
and leave the detail to the documents it points to.

## Where things are

- `src/components/<name>.rs`: one component and its `tokens!`; `src/foundation/`: what the components share (press,
  focus, popups, menus, field, typography, motion); `src/theme/`: tokens, their tiers, theme files and `ThemeScope`.
- `tests/`: headless tests, one binary per file: `<component>.rs` for a component, others for what the components
  share (`theme_scope.rs`, `no_color_literals.rs`), and `api.rs`, `tokens.rs` and `skill.rs` for the whole library.
- `themes/`: `default.json` (generated) and the presets.
- `gallery/`: an NSH app showing every component (`pages/<name>.tsx`), with its browser tests in `gallery/tests/`.
- `website/`: the Astro home page around the gallery's web build ([website/README.md](website/README.md)).
- `skills/nsh-longbridge/`: the agent skill for apps that use the library.
- `embed/`: NSH's embedding runtime for iOS and Android apps with the library linked in, a Cargo workspace of its own
  with the scripts that build `NativeShell.xcframework` and `nsh.aar` ([embed/README.md](embed/README.md)). Interim:
  its README's "Interim" lists what goes as NSH's SDK closes the gaps it fills.

## Find the relevant guidance

[README.md](README.md) says what the library is and promises. Before a change, read the sections of these documents
that it touches, not all of them:

| Work | Reference |
|---|---|
| A component, a prop, an event or its payload, a ref method, a part's class or style, a slot, a type exported from `src/lib.rs`, a token | [docs/api-design.md](docs/api-design.md) and [docs/conventions.md](docs/conventions.md) "API" |
| How a component is drawn, its states and sizes | [docs/conventions.md](docs/conventions.md) "Drawing" |
| Dialogs, sheets, menus, popovers, toasts | [docs/conventions.md](docs/conventions.md) "Overlays" |
| Tokens, their tiers, names and derived values | [docs/tokens.md](docs/tokens.md) |
| One component | `docs/components/<name>.md`, indexed in [docs/components/README.md](docs/components/README.md) |
| The gallery and the website | [website/README.md](website/README.md), [gallery/tests/gallery.ts](gallery/tests/gallery.ts) |

These are requirements, not inspiration. Before calling a component's work done, check it against
[docs/conventions.md](docs/conventions.md) "What each component delivers": spec, code, gallery page, tests,
screenshots, index row.

## Changing the public API

1. **Spec first.** Change the component's spec (its API tables, and for a new component its comparison with
   `nsh/base`'s counterpart) before the code, in the same pull request or one before it.
2. **Follow `docs/api-design.md`.** Take `nsh/base`'s name for the same thing; otherwise NSH's naming rules as that
   document restates them. Within `0.1.x` the API only grows: its "Versions" section lists what counts as breaking.
   Never rename or remove a released name to satisfy a rule; a breaking change is a maintainer's decision, recorded
   with its migration in that document's "Exceptions".
3. **Run `cargo test --test api`.** It checks names, payloads, controlled pairs, parts, shared types, Rust exports,
   token names, and that every prop, event and method is documented and in its spec. Do not add an exception to
   its lists without saying so in the pull request.
4. **List the API changes in the pull request description**: every added or changed prop, event, method, part,
   slot, type and token, each with the rule ids of `docs/api-design.md` it was checked against, and whether it is
   breaking.

## NSH

- The library builds against nsh's crates at the commit `[patch.crates-io]` in `Cargo.toml` names, until the release
  that carries it; the comments there say why and when the patch goes.
- Run the gallery with the `nsh` CLI built from that commit, as `.github/workflows/gallery-pages.yml` does: a release
  CLI builds the app with its own nsh crates, not the patched ones.
- A pull request that moves to a new NSH release adds a row for the previous release to the README's "NSH versions"
  table, with the commit the pull request's merge has as its parent on `main` (checked just before merging), moves the
  newest row to the new release, and updates the commit the skill's Install rule gives.
- A change of the commit `[patch.crates-io]` names moves `embed/Cargo.toml` to the same commit (`cargo test --test
  embed` fails until it does), by the steps of [embed/README.md](embed/README.md) "Moving to another NSH".
- What `nsh/base` lacks is written down in the component spec's "NSH gaps" and fixed in nsh, not worked around here;
  the patch then moves to the commit with the fix.

## Fixing

Reproduce a defect and trace it to the state where it starts. Do not hide it behind a retry, a swallowed error or a
guard whose need is not shown. One pull request solves one problem, with the refactoring its cause needs and no
unrelated cleanup.

## Checks

- `cargo fmt --check` and `cargo clippy --all-targets --locked -- -D warnings`, as CI runs them.
- `cargo test --test api`, `cargo test --test tokens`, `cargo test --test skill`, and the tests of the components a
  change touches (`cargo test --test <component>`). CI runs `cargo test --locked`, every test file.
  `NSH_LONGBRIDGE_WRITE=1 cargo test --test tokens` regenerates the token tables and `themes/default.json`.
- The agent skill's references (`skills/nsh-longbridge/references/`) are generated from the specs, the component
  index and `docs/tokens.md`: a change to them is followed by `NSH_LONGBRIDGE_WRITE=1 cargo test --test skill`.
  `skills/nsh-longbridge/SKILL.md` is written by hand; update it when a rule it states changes. The same test
  regenerates `website/public/llms.txt` from them; the site's build makes `llms-full.txt`
  (`website/scripts/llms-full.mjs`).
- The MCP server (`mcp/`, run by `npx` through `package.json`) reads those files, the specs' API tables and the
  theme files as they are. `cargo test --test mcp` runs it with Node (required; `NSH_LONGBRIDGE_SKIP_NODE=1` skips
  it): every component, token table, preset and the rules; `check_usage` against every prop, event and value of the
  registry and every example of the specs; `add_to_project` and `create_theme` on temporary apps. A spec's API table
  that `check_usage` misreads fails it.
- A change to a component's look or behavior: the gallery's tests, `nsh test --target web` in `gallery/` (CI runs
  them on pull requests; on macOS, with `AR_wasm32_unknown_unknown=llvm-ar` and LLVM's `bin` on `PATH`).
- Screenshots: `gallery/tools/serve.mjs` serves the gallery's web build and `gallery/tools/shot.mjs` takes them; their
  first lines list the options.
- `embed/` is not built by the commands above or by CI, which formats it (`cargo fmt --check --manifest-path
  embed/Cargo.toml`). A change to it is built with its scripts on a Mac and run in a simulator
  ([embed/README.md](embed/README.md)); Clippy needs a mobile target (`cargo clippy --locked --target
  aarch64-apple-ios-sim -- -D warnings` in `embed/`).

## Pull requests

- Commit and pull request titles are `<area>: <Sentence>`, with code names in backticks. The area is the component's
  module name (`button`, `dropdown_menu`), or `components` for a new one, or one of `theme`, `themes`, `gallery`, `mcp`,
  `website`, `skills`, `embed`, `docs`, `deps`, `ci`; several are joined with commas (`gallery, website: …`).
- A pull request that changes how a component looks (a token default or a drawn look) shows it before and after, on
  the web and macOS, light and dark, even when no API changes (`docs/api-design.md` V4).

## Writing

- English everywhere: code, doc comments, docs, commit messages, pull requests.
- Comments say why the code is as it is: the constraint it meets, not what the next line does.
- This repository is public: no product, customer or internal project names, internal links or business context in
  code, docs, commits or pull requests.
