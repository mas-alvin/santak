#!/usr/bin/env bash
set -euo pipefail

BUILD_MODE="${1:-debug}"
if [ "$BUILD_MODE" != "debug" ] && [ "$BUILD_MODE" != "release" ] && [ "$BUILD_MODE" != "--release" ]; then
  echo "Usage: $0 [debug|--release]"
  exit 1
fi
IS_RELEASE=0
if [ "$BUILD_MODE" = "release" ] || [ "$BUILD_MODE" = "--release" ]; then
  IS_RELEASE=1
fi

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANDROID_DIR="$ROOT_DIR/src-tauri/gen/android"
export ANDROID_HOME="${ANDROID_HOME:-$HOME/Android/Sdk}"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$ANDROID_HOME/ndk/28.2.13676358}"
if [ -x "/usr/lib/jvm/java-17-openjdk-amd64/bin/javac" ]; then
  export JAVA_HOME="/usr/lib/jvm/java-17-openjdk-amd64"
fi
export TAURI_ANDROID_PROJECT_PATH="$ANDROID_DIR"
export WRY_ANDROID_PACKAGE="com.santak.browser"
export WRY_ANDROID_LIBRARY="santak_app_lib"
export WRY_ANDROID_KOTLIN_FILES_OUT_DIR="$ANDROID_DIR/app/src/main/java/com/santak/browser"

mkdir -p "$WRY_ANDROID_KOTLIN_FILES_OUT_DIR" "$ANDROID_DIR/app/src/main/jniLibs"

cd "$ROOT_DIR"
if [ "$IS_RELEASE" -eq 1 ]; then
  cargo ndk -t arm64-v8a -t armeabi-v7a -o "$ANDROID_DIR/app/src/main/jniLibs" build -p santak-app --features webview --release
else
  cargo ndk -t arm64-v8a -t armeabi-v7a -o "$ANDROID_DIR/app/src/main/jniLibs" build -p santak-app --features webview
fi

GRADLE_BIN="${GRADLE_BIN:-$(find "$HOME/.gradle/wrapper/dists" -name gradle -type f 2>/dev/null | head -n 1 || true)}"
if [ -n "$GRADLE_BIN" ]; then
  cd "$ANDROID_DIR"
  GRADLE_OPTS_EXTRA=()
  if [ -n "${JAVA_HOME:-}" ]; then
    GRADLE_OPTS_EXTRA+=("-Dorg.gradle.java.home=$JAVA_HOME")
  fi
  if [ "$IS_RELEASE" -eq 1 ]; then
    "$GRADLE_BIN" assembleRelease --no-daemon "${GRADLE_OPTS_EXTRA[@]}"
    UNSIGNED_APK="$ANDROID_DIR/app/build/outputs/apk/release/app-release-unsigned.apk"
    ALIGNED_APK="$ANDROID_DIR/app/build/outputs/apk/release/app-release-aligned.apk"
    ZIPALIGN_BIN="$ANDROID_HOME/build-tools/36.0.0/zipalign"
    APKSIGNER_BIN="$ANDROID_HOME/build-tools/36.0.0/apksigner"
    if [ -x "$ZIPALIGN_BIN" ] && [ -f "$UNSIGNED_APK" ]; then
      "$ZIPALIGN_BIN" -f -p 4 "$UNSIGNED_APK" "$ALIGNED_APK"
      if [ -n "${SANTAK_KEYSTORE:-}" ] && [ -x "$APKSIGNER_BIN" ]; then
        SIGNED_APK="$ANDROID_DIR/app/build/outputs/apk/release/santak-universal-release.apk"
        SIGN_PASS_ARGS=()
        if [ -n "${SANTAK_KEYSTORE_PASS:-}" ]; then
          export SANTAK_KEY_PASS="${SANTAK_KEY_PASS:-$SANTAK_KEYSTORE_PASS}"
          SIGN_PASS_ARGS=(--ks-pass "env:SANTAK_KEYSTORE_PASS" --key-pass "env:SANTAK_KEY_PASS")
        fi
        "$APKSIGNER_BIN" sign --ks "$SANTAK_KEYSTORE" --ks-key-alias "${SANTAK_KEY_ALIAS:-santak}" "${SIGN_PASS_ARGS[@]}" --out "$SIGNED_APK" "$ALIGNED_APK"
        echo "Signed release APK ready: $SIGNED_APK"
      else
        echo "Aligned unsigned APK ready: $ALIGNED_APK (set SANTAK_KEYSTORE to auto-sign)"
      fi
    fi
  else
    "$GRADLE_BIN" assembleDebug --no-daemon "${GRADLE_OPTS_EXTRA[@]}"
  fi
else
  echo "Gradle binary not found in ~/.gradle/wrapper/dists; skipping APK assembly."
fi
