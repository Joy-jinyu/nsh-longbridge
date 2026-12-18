# nsh-longbridge

A component library for [NSH](https://github.com/longbridge/nsh) apps: a neutral look on `nsh/base`'s behavior, one
Rust implementation for TSX and Rust apps, customizable through design tokens.

See every component, and make a theme, in the [gallery](https://longbridge.github.io/nsh-longbridge/).

## Install

```sh
nsh add github:longbridge/nsh-longbridge
```

```tsx
import { Button } from "nsh-longbridge";

<Button variant="outline">Save</Button>;
```

Rust apps depend on the crate (`nsh-longbridge = { git = "https://github.com/longbridge/nsh-longbridge" }`) and
`use nsh_longbridge::*`. An app's own crate requires nsh's crates by release (`nsh-core = "0.10"`), not by Git
revision: the workspace `nsh` generates for the app takes the library's from crates.io, and a Git `nsh-core` beside
them links two copies. A TSX app whose own Rust does not use the library needs no `nsh-longbridge` line in its
`Cargo.toml`.

It requires NSH 0.10; for an older NSH, take the commit of its row in [NSH versions](#nsh-versions). Within `0.1.x`
the public API only grows, but for a few recorded changes, each with its migration
([docs/api-design.md](docs/api-design.md), "Exceptions").

Its components are Rust, so an app that uses it builds with Rust, and its web build compiles the library into the
app's `nsh.wasm`: that needs the `wasm32-unknown-unknown` target, and a `clang` and `llvm-ar` that compile to
WebAssembly (NSH's web docs, "Apps with Rust components"). A host whose web side loads only an app's JavaScript
cannot run such an app on the web.

## NSH versions

Each NSH release builds with this library's commits made for it. The library has no release tags yet: `nsh add` takes
its default branch, which follows NSH's latest release, and refuses it under an older NSH
(`nsh-core requires nsh 0.10; this is nsh 0.9.0`). For an older NSH, add its row's commit with `--rev`; `nsh.json`
keeps the rev and `nsh.lock` the commit.

| NSH | This library | Add it with |
|---|---|---|
| 0.10.0 | `0dedbf2` and later (the default branch) | `nsh add github:longbridge/nsh-longbridge` |
| 0.9.0 | `3111807`, the last commit for 0.9 | `nsh add github:longbridge/nsh-longbridge --rev 311180756a0d971617620b5c64c86b2e53e7554e` |

A Rust app pins the same commit
(`nsh-longbridge = { git = "https://github.com/longbridge/nsh-longbridge", rev = "…" }`) and requires nsh's crates of
that release (`nsh-core = "0.9"` for 0.9.0).

On NSH 0.9.0, a theme file that copies this library's entries loses those written with `min()`, `max()` or `clamp()`
or naming a `font-weight-*` (`radius-xs`, `scale-active-sm`, `kbd-tooltip-radius`, `label-font-weight` and the ones
derived from them): `nsh build` warns `is no number, ignored` for those and builds, and reads `font-weight-medium`
and `font-weight-semibold` themselves as font families, silently. NSH 0.10.0 reads them all.

## Agent skill

Coding agents building an app with this library get its skill, which works alongside NSH's own: which component to
use, how to compose, theme and test them.

```sh
npx skills add longbridge/nsh-longbridge
```

It installs into the project's `.agents/skills/` (and `.claude/skills/` for Claude Code); add `-g` to install it for
every project in your home folder instead. [The Agent skill page](https://longbridge.github.io/nsh-longbridge/skill)
has the rest: where each file goes and what the skill covers.

An MCP server serves the same references on demand, and does what a skill cannot: it checks code against the specs,
adds the library to an app and makes theme files. Add it to the app's `.mcp.json` (Node 18 or later; no clone), pinned
to the commit the app uses:

```json
{
  "mcpServers": {
    "nsh-longbridge": { "command": "npx", "args": ["-y", "github:longbridge/nsh-longbridge#<commit>"] }
  }
}
```

| Tool | Does |
|---|---|
| `list_components`, `search_components` | Every component, or those for what the UI needs, with what to use instead |
| `get_component` | A component's reference (props, events, parts, examples); with `full`, its whole spec |
| `get_tokens`, `get_rules` | A component's tokens, a preset theme file or how theming works; the skill's rules |
| `check_usage` | Reads TSX, Rust or a theme file and reports, by line, every component, prop, event, value and token name the specs do not define, with the closest one they do |
| `add_to_project` | The edits that make an app depend on the library at the served commit (`nsh.json` for TSX, `Cargo.toml` for Rust); `apply` writes them |
| `create_theme` | A theme file from a few tokens (seeds, colors, type, component tokens), checked against their names and kinds |

When the app's `Cargo.lock` or `nsh.lock` pins another commit than the docs served, every result says so, with the
`npx` line that serves the matching docs. For agents that read the web,
[llms.txt](https://longbridge.github.io/nsh-longbridge/llms.txt) indexes the references and
[llms-full.txt](https://longbridge.github.io/nsh-longbridge/llms-full.txt), made when the site is built, holds them in
one file.

## Platforms

The web and the desktops first: reviewed on macOS, built and spot-checked on Windows and Linux. Sizes have pointer and
touch values throughout; phones are reviewed later.

An iOS or Android app that embeds NSH needs the library compiled into its runtime, which the SDK NSH builds does not
have: [embed/](embed/README.md) builds that runtime (`NativeShell.xcframework`, `nsh.aar`) with the library in it. It
loads and draws the components in the simulators; that is a build, not the review of how they look and feel on a phone.
It is an interim, experimental crate: most of it goes once NSH's SDK takes a host's UI sets and gives its host profile
itself, and the type it adds for Swift and Java is not an API the library keeps.

## Customize

Every look is a token. Seed tokens (`radius`, `spacing`, `control-height`, `text-control`, `duration`) reshape
every component in proportion, semantic tokens (`primary`, `border`) restyle a role, and component tokens
(`button-radius`) one kind of component. `ThemeScope` themes part of a screen (`provide_theme_scope` does it without a
view, for Rust components that wrap these); `class` and `style` reach a single instance. A token left unset derives from
the tier below, so hover, press and focus states follow a changed color. Theme files are in `themes/`.

## Documentation

- [Components](docs/components/README.md): find one by what it is for; each has a spec
- [Tokens](docs/tokens.md): the tiers, the names and how values derive
- [Conventions](docs/conventions.md): how a component is built and drawn
- [API design](docs/api-design.md): the rules of the public API, and what is breaking
- [Why Rust](docs/language.md): why the library is Rust and not TSX, what it costs, and when to revisit
- `gallery/`: an app showing every component in light and dark, with its tokens editable live

## License

Copyright 2026 Longbridge. Licensed under the [Apache License, Version 2.0](LICENSE).

## Acknowledgments

The default look and the theme variables' names draw on [shadcn/ui](https://ui.shadcn.com) (MIT), so its themes can be
used as theme files here.
