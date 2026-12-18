#!/bin/zsh
# Builds nsh.aar with nsh-longbridge linked in, by the steps of NSH's
# `cargo xtask android-embed` (crates/xtask/src/android.rs): libnsh.so is this
# crate, and classes.jar gains com.longbridge.nsh.lb.NshLongbridge.
#
# Usage: scripts/build-android.sh [--dev] [--abi arm64-v8a]...
#   --abi   build this ABI only; repeat for several (default: arm64-v8a armeabi-v7a x86_64)
#   --dev   also nsh-dev.aar
# Environment: ANDROID_HOME (default ~/Library/Android/sdk), ANDROID_NDK_HOME (default: the
#   newest NDK of the SDK), JAVA_HOME (JDK 17 or later). No Gradle.
# Output: dist/android/nsh.aar; dist/android/stripped/<abi>/libnsh.so is the library without
#   symbols, for its size.
set -euo pipefail

ROOT=${0:A:h:h}
cd $ROOT
MIN_SDK=26       # NSH's MIN_SDK and COMPILE_SDK
COMPILE_SDK=35
DEV=0; ABIS=()
while (( $# )); do
  case $1 in
    --dev) DEV=1 ;;
    --abi) shift; ABIS+=($1) ;;
    *) echo "unknown option $1" >&2; exit 2 ;;
  esac
  shift
done
(( ${#ABIS} )) || ABIS=(arm64-v8a armeabi-v7a x86_64)

SDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}
NDK=${ANDROID_NDK_HOME:-$(ls -d $SDK/ndk/*(n) | tail -1)}
# The NDK's darwin-x86_64 toolchain is a universal binary.
TOOLCHAIN=$NDK/toolchains/llvm/prebuilt/darwin-x86_64
ANDROID_JAR=$SDK/platforms/android-$COMPILE_SDK/android.jar
[[ -f $ANDROID_JAR ]] || { echo "the SDK platform android-$COMPILE_SDK is not installed" >&2; exit 1 }
JAVAC=${JAVA_HOME:+$JAVA_HOME/bin/}javac
JAR=${JAVA_HOME:+$JAVA_HOME/bin/}jar

ANDROID_CRATE=$(python3 scripts/nsh-crate-dir.py nsh-platform-android)
TARGET_DIR=$(python3 scripts/nsh-crate-dir.py --target-dir)
OUT=$ROOT/dist/android
WORK=$ROOT/build/android
mkdir -p $OUT $WORK
echo "NDK: $NDK, platform crate: $ANDROID_CRATE"

triple_of() {
  case $1 in
    arm64-v8a) echo aarch64-linux-android ;;
    armeabi-v7a) echo armv7-linux-androideabi ;;
    x86_64) echo x86_64-linux-android ;;
    *) echo "unsupported ABI $1" >&2; exit 2 ;;
  esac
}

# libnsh.so, cross-compiled with the NDK.
build_so() {  # abi dev
  local abi=$1 dev=$2 triple=$(triple_of $1)
  local clang_target=$triple
  [[ $triple == armv7-linux-androideabi ]] && clang_target=armv7a-linux-androideabi
  local env_triple=${triple//-/_}
  local clang=$TOOLCHAIN/bin/${clang_target}${MIN_SDK}-clang
  local clang_include=$(ls -d $TOOLCHAIN/lib/clang/*/include | head -1)
  local -a features=()
  (( dev )) && features=(--features dev)
  local -a libclang=()
  [[ -f $TOOLCHAIN/lib/libclang.dylib ]] && libclang=(LIBCLANG_PATH=$TOOLCHAIN/lib)
  env $libclang \
    CC_$env_triple=$clang \
    AR_$env_triple=$TOOLCHAIN/bin/llvm-ar \
    CARGO_TARGET_${(U)env_triple}_LINKER=$clang \
    BINDGEN_EXTRA_CLANG_ARGS_$env_triple="--target=${clang_target}${MIN_SDK} --sysroot=\"$TOOLCHAIN/sysroot\" -idirafter \"$clang_include\"" \
    cargo build --release --locked --target $triple $features
  local so=$TARGET_DIR/$triple/release/libnsh.so
  check_elf $so
  local variant=release; (( dev )) && variant=release-dev
  mkdir -p $WORK/$variant/symbols/$abi $WORK/$variant/stripped/$abi
  cp $so $WORK/$variant/symbols/$abi/libnsh.so
  $TOOLCHAIN/bin/llvm-strip --strip-unneeded -o $WORK/$variant/stripped/$abi/libnsh.so $so
}

# The xtask's checks, and this crate's symbols: LOAD segments aligned to 16 KB,
# packed relocations, the JNI entry points and the UI sets exported.
check_elf() {
  local headers=$($TOOLCHAIN/bin/llvm-objdump -p $1)
  if print -r -- $headers | grep -E '^ *LOAD' | grep -vqE 'align 2\*\*(1[4-9]|[2-9][0-9])'; then
    echo "$1: a LOAD segment is not aligned to 16 KB" >&2; exit 1
  fi
  print -r -- $headers | grep -qE '^ *ANDROID_RELA?\b' || { echo "$1: relocations are not packed" >&2; exit 1 }
  local symbols=$($TOOLCHAIN/bin/llvm-nm -D --defined-only $1)
  for symbol in JNI_OnLoad nsh_app_ui_sets Java_com_longbridge_nsh_Native_create Java_com_longbridge_nsh_lb_NshLongbridge_hostProfile; do
    print -r -- $symbols | grep -q " $symbol\$" || { echo "$1 does not export $symbol" >&2; exit 1 }
  done
}

# classes.jar: NSH's Java runtime, of the commit libnsh.so is built from, and
# this crate's class. Java 17 bytecode; the app's Gradle build dexes it.
build_classes() {
  local classes=$WORK/classes
  rm -rf $classes; mkdir -p $classes
  $JAVAC --release 17 -Xlint:-options -encoding UTF-8 -classpath $ANDROID_JAR -d $classes \
    $(find $ANDROID_CRATE/java $ROOT/java -name '*.java')
  rm -f $WORK/classes.jar
  $JAR cf $WORK/classes.jar -C $classes .
}

# The aar: the manifest and R8 rules are the xtask's `make_aar`'s. The
# libraries keep their symbols: the app's Gradle build strips them and keeps
# the symbols for crash reports.
make_aar() {  # variant name dev
  local variant=$1 name=$2 dev=$3 dir=$WORK/$2-aar
  rm -rf $dir; mkdir -p $dir
  local cleartext=""
  (( dev )) && cleartext=$'\n    <application android:usesCleartextTraffic="true" />'
  cat > $dir/AndroidManifest.xml <<XML
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="com.longbridge.nsh">
    <uses-sdk android:minSdkVersion="$MIN_SDK" />
    <!-- Keeps the receivers registered at run time to the app before
        Android 13, as \`RECEIVER_NOT_EXPORTED\` does from 13: androidx's
        name, so an app with androidx gets one permission. -->
    <permission android:name="\${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION" android:protectionLevel="signature" />
    <uses-permission android:name="\${applicationId}.DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION" />
    <uses-permission android:name="android.permission.INTERNET" />
    <!-- The default network's callback (\`network()\`). -->
    <uses-permission android:name="android.permission.ACCESS_NETWORK_STATE" />
    <!-- Text actions (Translate and the like) the selection menu offers,
        as TextView's: Android 11+ hides other apps' activities otherwise. -->
    <queries>
        <intent>
            <action android:name="android.intent.action.PROCESS_TEXT" />
            <data android:mimeType="text/plain" />
        </intent>
    </queries>$cleartext
</manifest>
XML
  : > $dir/R.txt
  cat > $dir/proguard.txt <<'RULES'
# Native Shell: libnsh.so finds these classes and members by name over JNI
# and binds native methods by their Java names.
-keep class com.longbridge.nsh.** { *; }
# The WebSocket client's TLS verifier (rustls-platform-verifier) calls these
# over JNI.
-keep class org.rustls.platformverifier.** { *; }
RULES
  cp $WORK/classes.jar $dir/classes.jar
  for abi in $ABIS; do
    mkdir -p $dir/jni/$abi
    cp $WORK/$variant/symbols/$abi/libnsh.so $dir/jni/$abi/libnsh.so
  done
  rm -f $OUT/$name
  (cd $dir && zip -q -r -X $OUT/$name .)
  echo "✓ $OUT/$name"
}

build_classes
for abi in $ABIS; do build_so $abi 0; done
make_aar release nsh.aar 0
rm -rf $OUT/stripped; cp -R $WORK/release/stripped $OUT/stripped
if (( DEV )); then
  for abi in $ABIS; do build_so $abi 1; done
  make_aar release-dev nsh-dev.aar 1
fi
