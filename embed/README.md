# Embedding in iOS and Android apps

NSH's embedding runtime for iOS and Android with this library linked in: `NativeShell.xcframework` and `nsh.aar`,
whose packages can also `import { Button } from "nsh-longbridge"`. They are packed as NSH packs its own: static, with
NSH's Swift and Java API and one added type, `NshLongbridge`. What was built and run is arm64
("[What was verified](#what-was-verified)").

## Interim

This crate is a stopgap, experimental until NSH's SDK can do the same. Most of it fills gaps of that SDK, which NSH is
closing:

1. **A link-time hook for the UI sets on iOS**, as Android's `ui_sets!`, read when the first engine starts
   ([longbridge/nsh#6554](https://github.com/longbridge/nsh/pull/6554), in review). The `__mod_init_func` initializer
   and its cost at every launch go with it.
2. **`cargo xtask ios-embed` / `android-embed --runtime <crate>`**, building the SDK from a crate outside NSH (the same
   pull request). `scripts/build-ios.sh`, `scripts/build-android.sh`, `scripts/sync-profile.py`, `build.rs` and the
   copied release profiles go with it.
3. **The host profile from Swift and Java**, `NshTrust.hostProfile` and `NshTrust.getHostProfile()`
   ([longbridge/nsh#6540](https://github.com/longbridge/nsh/pull/6540), merged after 0.10.0). `swift/`, `java/` and
   `NshLongbridge` go with it.

Once the library builds against an NSH that has them, what stays is `Cargo.toml`, a `src/lib.rs` that lists the UI
sets, one script that runs NSH's xtask, and this README. `NshLongbridge` is not an API the library keeps: an app that
uses it moves to `NshTrust` then.

## Why

The library's components are Rust ([docs/language.md](../docs/language.md)), so they are compiled into the host. A
package holds only the app's TSX: a host that does not link and register the library cannot load a package that
imports it (`could not load module 'nsh-longbridge'`), and refuses a signed one that requires it
(``it needs `nsh-longbridge` 0.1.0 or a compatible newer version, which the host does not link``).

A Rust host registers the library's UI set itself. An iOS or Android app written in Swift or Kotlin takes NSH as a
prebuilt SDK, which registers `nsh/base` alone. This crate links NSH's platform crates and the library into one
runtime and packs it as that SDK is packed, so the app swaps the binary and changes nothing else. NSH's sources are
not changed.

## What is here

| Path | What |
|---|---|
| `Cargo.toml`, `src/lib.rs`, `build.rs` | The crate: registers the UI sets, exports the host profile |
| `swift/` | `NshLongbridge` in Swift, compiled into the `NativeShell` module with NSH's own source |
| `java/` | `com.longbridge.nsh.lb.NshLongbridge`, added to the aar's `classes.jar` |
| `scripts/build-ios.sh`, `scripts/build-android.sh` | Build the xcframework and the aar, by the steps of NSH's `cargo xtask ios-embed` and `android-embed` |
| `scripts/sync-profile.py` | Copies NSH's release profiles into `Cargo.toml` |
| `scripts/nsh-crate-dir.py` | Finds NSH's Swift, C and Java sources in Cargo's checkout |

It is a Cargo workspace of its own: the library's `cargo test` and Clippy do not build it, and CI only formats it and
checks its NSH commit (`tests/embed.rs`). Nothing builds it or runs `scripts/sync-profile.py --check` automatically:
whoever moves the library to another NSH does both, by the steps of
"[Moving to another NSH](#moving-to-another-nsh)", and whoever changes this crate builds it and runs it in a simulator.

The runtime registers `nsh/base`, `nsh-longbridge`, `nsh-icon` and `nsh-icon-lucide` (`ui_sets()` in `src/lib.rs`).
A host that runs the same packages on another platform registers the same sets there; a package that imports a
Rust nshm the runtime lacks does not load.

## Requirements

- macOS with Xcode (built on Apple silicon). The frameworks' minimum iOS is 15.0.
- Rust, with the targets to build:
  `rustup target add aarch64-apple-ios aarch64-apple-ios-sim aarch64-linux-android` (and `armv7-linux-androideabi`,
  `x86_64-linux-android`, `x86_64-apple-ios`, `aarch64-apple-ios-macabi` for the other slices).
- For Android: the SDK platform `android-35`, an NDK, and a JDK 17 or later. No Gradle.
- Python 3, for the two helper scripts.

No checkout of NSH: its Swift module, C headers and Java runtime are in its platform crates, which the scripts find
where Cargo checked them out.

## Build

```sh
cd embed

# The release profiles are NSH's (after a change of NSH's commit, without --check).
python3 scripts/sync-profile.py --check

# dist/ios/NativeShell.xcframework: device and simulator, arm64.
scripts/build-ios.sh
#   --x86_64-simulator, --catalyst: more slices; --dev: also NativeShellDev.xcframework

# dist/android/nsh.aar
JAVA_HOME=<a JDK 17> scripts/build-android.sh --abi arm64-v8a
#   without --abi: arm64-v8a, armeabi-v7a and x86_64; --dev: also nsh-dev.aar
```

The scripts do what NSH's xtask does, with this crate as the Rust part:

- iOS: `swiftc` compiles the `NativeShell` module (NSH's `NativeShell.swift` and `swift/NshLongbridge.swift`);
  `cargo rustc --release --crate-type staticlib` builds the runtime; `ld -r` makes it one object exporting only
  `_nsh_*`; `libtool` joins the two into the framework's static library; `xcodebuild -create-xcframework` packs the
  slices.
- Android: `javac` compiles NSH's Java runtime and `NshLongbridge.java`; `cargo build --release` with the NDK's
  toolchain builds `libnsh.so`; the script checks its 16 KB alignment, packed relocations and exported symbols, and
  packs the aar with NSH's manifest and R8 rules.

## In the app

### iOS

1. Replace the project's `NativeShell.xcframework` with `dist/ios/NativeShell.xcframework`. The module
   (`import NativeShell`) and `NshAppView`'s API are NSH's.
2. Add no registration: the library is registered when the image loads, before `main`, for every `NshAppView`. That
   costs every launch some time, whether or not the run shows an NSH view
   ("[What to know before changing it](#what-to-know-before-changing-it)").
3. Link `Network.framework` (Build Phases, Link Binary With Libraries). NSH 0.10.0's static framework does not name
   it among the system frameworks it links, and this one, built from the same module map, does not either: without
   it the link fails on `_nw_path_*` symbols. An app that already links Network sees nothing. NSH has fixed it
   ([longbridge/nsh#6471](https://github.com/longbridge/nsh/pull/6471)), after 0.10.0: once this crate builds
   against an NSH that carries the fix, the framework names Network itself and this step goes away.
4. `Info.plist` does not change.

### Android

1. Replace the `nsh.aar` the app depends on with `dist/android/nsh.aar`. The package (`com.longbridge.nsh`),
   `NshView`'s API, the aar's manifest and its R8 rules are NSH's; `classes.jar` gains one class.
2. Add no registration, and change nothing in Gradle (`minSdk` stays 26).

### The host profile

A host describes what it offers packages as a host profile: its runtime version, the Rust nshm it links and the
runtime parts built in. The service a host fetches packages from needs it to choose a package the host can run. NSH's
Swift and Java API do not give an app its profile, so this runtime adds `NshLongbridge`:

```swift
import NativeShell

NshLongbridge.hostProfile      // the profile, as JSON
NshLongbridge.runtimeVersion   // "0.10.0"
```

```kotlin
import com.longbridge.nsh.lb.NshLongbridge

NshLongbridge.hostProfile()      // the profile, as JSON
NshLongbridge.runtimeVersion()   // "0.10.0"
```

```json
{
  "runtime": "0.10.0",
  "nshm": [
    { "name": "nsh-longbridge", "version": "0.1.0" },
    { "name": "nsh-icon", "version": "0.2.5" },
    { "name": "nsh-icon-lucide", "version": "0.2.5" }
  ],
  "parts": ["crypto", "diff", "editor", "emoji-picker", "plot", "rich-editor", "term", "zlib"]
}
```

This is NSH's profile, unchanged; the versions are those of the linked crates. The form a package service takes it in
is that service's: an app builds it from `nshm` (a map of name to version, for one that asks which nshm a host links).
`nsh-icon-lucide`'s native module exports nothing (its icons are TSX, bundled into the package that imports them), so
no package depends on the version a host links.

Whatever a host reports, the runtime checks a signed package's requirements against what is linked when it opens the
package (`loadPackage(at:trust:)`, `NshTrust.openPackage`), and refuses one it cannot run, naming what is missing.

### Themes and scale

The host's theme and scale reach the library's components as they reach any NSH app's. Overrides are a theme file's
`cssVars`: `theme` holds what both appearances share, `light` and `dark` the colors; numbers are written as strings.

```swift
try app.setThemeOverrides("""
{ "cssVars": {
    "theme": { "radius": "1.25rem", "menu-presentation": "1", "toast-placement": "1" },
    "light": { "primary": "#e11d48", "primary-foreground": "#ffffff" },
    "dark":  { "primary": "#fb7185", "primary-foreground": "#1c1917" } } }
""")
app.uiScale = 1.3
try app.setThemeOverrides(nil)   // back to the package's theme
```

On Android: `nsh.setThemeOverrides(json)` (`null` clears them) and `nsh.setUiScale(1.3f)`.

`menu-presentation` and `toast-placement` are host conventions ([docs/tokens.md](../docs/tokens.md), "Host
conventions"). Left unset on a phone, a menu rises from the bottom as a sheet and a toast shows at the bottom; `1`
makes the menu a popup at its trigger and puts the toast at the top center.

## Moving to another NSH

The crate builds against the commit the library's `[patch.crates-io]` names, and `tests/embed.rs` fails when the two
differ. With the library's move:

1. Change every `rev` of nsh in `embed/Cargo.toml` (the dependencies, the two platform crates, `[patch.crates-io]`):
   they are one commit.
2. `python3 scripts/sync-profile.py`.
3. Update `Cargo.lock` (`cargo metadata`). To keep third-party crates at the versions NSH's SDK is built with, start
   from that commit's `Cargo.lock`: Cargo adds only what is missing.
4. Compare `crates/xtask/src/ios.rs` and `android.rs` at the new commit with the two scripts and `build.rs`: the
   `swiftc` arguments, the exported symbols, the link arguments, the aar's manifest and rules, the minimum OS versions.
5. Build both, and run a package that imports the library in each.

Packages are then built with the `nsh` CLI of the same release; `runtime` in the profile follows by itself.

A change to the library needs only the rebuild: the crate depends on it by path, and the profile takes its version
from the crate. A new Rust nshm for packages to import is a dependency and one more line of `ui_sets()`, on every platform
the packages run on.

## What to know before changing it

- **Profiles do not follow dependencies.** Cargo reads `[profile.*]` from the workspace's root only. NSH's SDK is
  built with `lto = "fat"`, `codegen-units = 1` and `opt-level = "s"` for a list of packages; `Cargo.toml` here
  carries a copy, kept by `scripts/sync-profile.py`. Cargo warns that a package named there (`image`) is not in this
  workspace, which is harmless.
- **Android's link arguments are repeated in `build.rs`.** The 16 KB page alignment and packed relocations apply to
  the final `cdylib` only, so `nsh-platform-android`'s build script cannot set them for this crate.
- **The library is named `nsh`.** NSH's Java runtime loads `libnsh.so`. `nsh-platform-android`'s library has the same
  name, so the dependency is renamed (`nsh-android`).
- **One `nsh-core`.** The library and the icon modules require nsh's crates from crates.io, the platform crates come
  from nsh's repository: `[patch.crates-io]` points the first at the second. Without it two copies are linked and
  their types do not match.
- **Only `_nsh_*` is exported on iOS.** A C function this crate adds starts with `nsh_` (`nsh_lb_host_profile`), or
  the framework hides it from the Swift module.
- **Swift additions are compiled into the `NativeShell` module.** NSH's C module is imported internally, so another
  module cannot call its functions; `swift/include` holds this crate's own module map.
- **iOS registers through `__mod_init_func`, at a cost to every launch.** `nsh-platform-android` looks up the
  `nsh_app_ui_sets` symbol (`ui_sets!`); `nsh-platform-ios` has only `set_ui_sets`, which the crate calls from an
  initializer the loader runs before `main`. The initializer builds every registry on every launch, even in a run that
  never shows an NSH view; NSH's own SDK builds them when the first engine starts. In the review of this crate, building
  them cold took about 16 ms on an Apple silicon Mac (`nsh/base` 10.6 ms, this library 5.0 ms, the icons 0.5 ms). It
  was not measured on a phone, which is likely slower. It goes with the link-time hook ("[Interim](#interim)", 1).
- **The CLI must match the runtime.** A bundle or package built by another release's `nsh` does not load.

## What was verified

On an Apple M4 Mac, with NSH 0.10.0 at the commit `Cargo.toml` names, Xcode 27.3 and NDK 29, in an iOS 18.3 simulator
(iPhone 16 Pro) and an Android API 34 arm64 emulator, with a small embedding host on each (Swift with `swiftc`, Java
with `aapt2` and `d8`; no Xcode project, no Gradle):

- A bundle that imports the library loads and draws `Button`, `Checkbox`, `Switch`, `Tabs`, `Input`, `Dialog`,
  `DropdownMenu` and `Toaster`. NSH's own SDK fails on the same bundle with `could not load module 'nsh-longbridge'`.
- `NshLongbridge` returns the host profile on both.
- `setThemeOverrides` changes colors (light and dark), `radius`, `menu-presentation` and `toast-placement`;
  `uiScale` scales the page.
- A signed package that requires `nsh-longbridge` and `nsh-icon` is verified and opened; NSH's own SDK refuses it.
- On Android, taps and typing through the emulator's input: a button, a checkbox, a switch, the keyboard.
- The aar's manifest and R8 rules are byte for byte those of NSH's aar; `libnsh.so` passes the xtask's ELF checks.

Not verified:

- A device. The iOS device slice builds and links; it was not installed, signed or archived.
- A real Xcode project or Gradle build, and linking beside an app's other dependencies.
- The other slices: `armeabi-v7a` and `x86_64` on Android, the x86_64 simulator and Mac Catalyst on iOS.
- The development runtimes (`--dev`).
- A dynamic framework, which NSH's xtask can build (`--dynamic`) and these scripts cannot. An app that already links
  another Rust static library may need it.
- Touch on iOS: the host forwarded the actions to the app there.
- The other components, one by one, and how any of them looks and feels on a phone.
- Startup time on a device (the initializer's cost above is a Mac's), memory and frame rate.
- A system with 16 KB pages: the alignment was checked in the ELF file only.

## Size and build time

Against NSH's own SDK at the same commit, on the machine above, measured when this crate was added (the library has
grown a little since). Bytes; "linked" is the embedding host's executable
(`swiftc`, stripped), not an Xcode archive.

| | NSH's SDK | With the library | Difference |
|---|---:|---:|---:|
| Android `libnsh.so`, arm64-v8a, stripped | 46,180,512 | 49,290,424 | 3,109,912 |
| The same, `gzip -9` | 20,709,053 | 23,342,398 | 2,633,345 |
| `nsh.aar`, arm64-v8a only, with symbols | 25,185,089 | 26,473,288 | 1,288,199 |
| iOS device, arm64, linked | 44,632,288 | 50,252,600 | 5,620,312 |
| The same, `gzip -9` | 20,887,773 | 23,141,938 | 2,254,165 |
| The framework's static library, `ios-arm64` | 72,914,888 | 84,764,720 | 11,849,832 |

A release build of one target (one Android ABI, one iOS architecture) took 4 to 8 minutes, as NSH's own SDK does (4
to 7 minutes there): most of it is the link-time optimization of the whole runtime, which every change to the library
or to this crate repeats.
