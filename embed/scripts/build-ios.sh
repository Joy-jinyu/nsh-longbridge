#!/bin/zsh
# Builds NativeShell.xcframework with nsh-longbridge linked in, by the steps of
# NSH's `cargo xtask ios-embed` (crates/xtask/src/ios.rs) with this crate as
# the Rust part.
#
# Usage: scripts/build-ios.sh [--dev] [--catalyst] [--x86_64-simulator]
#   --dev                also NativeShellDev.xcframework (the dev server's client, hot reload)
#   --catalyst           add a Mac Catalyst slice
#   --x86_64-simulator   add an x86_64 simulator slice (Intel Macs, Rosetta)
# Output: dist/ios/NativeShell.xcframework, a static framework as NSH's own.
set -euo pipefail

ROOT=${0:A:h:h}
cd $ROOT
MIN_IOS=15.0   # as .cargo/config.toml and NSH's MIN_IOS
DEV=0; CATALYST=0; X86_SIM=0
for arg in "$@"; do
  case $arg in
    --dev) DEV=1 ;;
    --catalyst) CATALYST=1 ;;
    --x86_64-simulator) X86_SIM=1 ;;
    *) echo "unknown option $arg" >&2; exit 2 ;;
  esac
done

IOS_CRATE=$(python3 scripts/nsh-crate-dir.py nsh-platform-ios)
NSH_VERSION=$(python3 scripts/nsh-crate-dir.py nsh-platform-ios version)
TARGET_DIR=$(python3 scripts/nsh-crate-dir.py --target-dir)
OUT=$ROOT/dist/ios
WORK=$ROOT/build/ios
mkdir -p $OUT $WORK
echo "NSH $NSH_VERSION, platform crate: $IOS_CRATE"

# A slice is <sdk>|<plist platform>|<architectures>, an architecture
# <rust target>:<swift target prefix>:<swift target suffix>.
SLICES=(
  "iphoneos|iPhoneOS|aarch64-apple-ios:arm64-apple-ios:"
)
SIM="iphonesimulator|iPhoneSimulator|aarch64-apple-ios-sim:arm64-apple-ios:-simulator"
(( X86_SIM )) && SIM="$SIM x86_64-apple-ios:x86_64-apple-ios:-simulator"
SLICES+=("$SIM")
(( CATALYST )) && SLICES+=("macosx|MacOSX|aarch64-apple-ios-macabi:arm64-apple-ios:-macabi")

# The Swift module: NSH's NativeShell.swift and this crate's NshLongbridge.swift.
compile_swift() {  # sdk rust_target swift_prefix swift_suffix
  local sdk=$1 rust=$2 prefix=$3 suffix=${4:-}
  local dir=$WORK/swift/$rust sdk_path=$(xcrun --sdk $sdk --show-sdk-path)
  mkdir -p $dir
  local -a extra=()
  if [[ $sdk == macosx ]]; then
    # Mac Catalyst: UIKit is in the macOS SDK's iOSSupport.
    extra=(-Fsystem $sdk_path/System/iOSSupport/System/Library/Frameworks -I $sdk_path/System/iOSSupport/usr/lib/swift)
  fi
  xcrun swiftc $extra \
    -parse-as-library -module-name NativeShell \
    -target ${prefix}${MIN_IOS}${suffix} -sdk $sdk_path \
    -swift-version 5 -enable-library-evolution -O -whole-module-optimization \
    -emit-library -static \
    -emit-module-path $dir/${prefix}${suffix}.swiftmodule \
    -emit-module-interface-path $dir/${prefix}${suffix}.swiftinterface \
    -I $IOS_CRATE/include -I $ROOT/swift/include \
    $IOS_CRATE/swift/NativeShell.swift $ROOT/swift/NshLongbridge.swift \
    -o $dir/libNativeShellSwift.a
}

# The Rust runtime: the static library becomes one relocatable object that
# exports only the C ABI (_nsh_*). Rust's standard library and QuickJS turn
# local, so they cannot clash with another Rust static library in the app.
build_runtime() {  # name sdk rust_target swift_prefix swift_suffix
  local name=$1 sdk=$2 rust=$3 prefix=$4 suffix=${5:-}
  local -a features=()
  [[ $name == NativeShellDev ]] && features=(--features dev)
  cargo rustc --release --locked --target $rust $features --crate-type staticlib
  local dir=$WORK/$name/$rust sdk_path=$(xcrun --sdk $sdk --show-sdk-path)
  mkdir -p $dir
  echo "_nsh_*" > $dir/nsh-runtime.exports
  xcrun --sdk $sdk clang -r -nostdlib \
    -target ${prefix}${MIN_IOS}${suffix} -isysroot $sdk_path \
    -Wl,-force_load,$TARGET_DIR/$rust/release/libnsh.a \
    -Wl,-exported_symbols_list,$dir/nsh-runtime.exports \
    -o $dir/nsh-runtime.o
  xcrun libtool -static -no_warning_for_no_symbols -o $dir/NativeShell \
    $dir/nsh-runtime.o $WORK/swift/$rust/libNativeShellSwift.a
}

make_framework() {  # name sdk plist_platform arch...
  local name=$1 sdk=$2 platform=$3; shift 3
  local first=${${1}%%:*}
  local framework=$WORK/$name/$first/NativeShell.framework
  rm -rf $framework
  local contents=$framework resources=$framework
  if [[ $sdk == macosx ]]; then  # Catalyst takes macOS's versioned layout
    contents=$framework/Versions/A; resources=$contents/Resources
  fi
  mkdir -p $resources $contents/Modules/NativeShell.swiftmodule
  local -a binaries=()
  for arch in "$@"; do
    local rust=${arch%%:*}
    binaries+=($WORK/$name/$rust/NativeShell)
    for file in $WORK/swift/$rust/*.(swiftinterface|swiftmodule|swiftdoc)(N); do
      [[ $file == *.private.swiftinterface ]] && continue
      cp $file $contents/Modules/NativeShell.swiftmodule/
    done
  done
  if (( ${#binaries} == 1 )); then cp $binaries[1] $contents/NativeShell
  else xcrun lipo -create $binaries -output $contents/NativeShell; fi
  cat > $resources/Info.plist <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleExecutable</key><string>NativeShell</string>
    <key>CFBundleIdentifier</key><string>com.longbridge.nsh.NativeShell</string>
    <key>CFBundleName</key><string>NativeShell</string>
    <key>CFBundlePackageType</key><string>FMWK</string>
    <key>CFBundleShortVersionString</key><string>$NSH_VERSION</string>
    <key>CFBundleVersion</key><string>$NSH_VERSION</string>
    <key>CFBundleSupportedPlatforms</key><array><string>$platform</string></array>
    <key>MinimumOSVersion</key><string>$MIN_IOS</string>
</dict>
</plist>
PLIST
  if [[ $sdk == macosx ]]; then
    ln -s A $framework/Versions/Current
    ln -s Versions/Current/NativeShell $framework/NativeShell
    ln -s Versions/Current/Modules $framework/Modules
    ln -s Versions/Current/Resources $framework/Resources
  fi
  echo $framework
}

for slice in $SLICES; do
  parts=(${(s:|:)slice})
  for arch in ${=parts[3]}; do
    a=(${(s.:.)arch}); compile_swift $parts[1] $a[1] $a[2] "${a[3]:-}"
  done
done

NAMES=(NativeShell); (( DEV )) && NAMES+=(NativeShellDev)
for name in $NAMES; do
  frameworks=()
  for slice in $SLICES; do
    parts=(${(s:|:)slice})
    for arch in ${=parts[3]}; do
      a=(${(s.:.)arch}); build_runtime $name $parts[1] $a[1] $a[2] "${a[3]:-}"
    done
    frameworks+=(-framework $(make_framework $name $parts[1] $parts[2] ${=parts[3]} | tail -1))
  done
  rm -rf $OUT/$name.xcframework
  xcodebuild -create-xcframework $frameworks -output $OUT/$name.xcframework
  echo "✓ $OUT/$name.xcframework"
done
