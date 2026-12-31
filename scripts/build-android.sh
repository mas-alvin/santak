#!/usr/bin/env bash
set -euo pipefail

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
cargo ndk -t arm64-v8a -o "$ANDROID_DIR/app/src/main/jniLibs" build -p santak-app --features webview

GRADLE_BIN="${GRADLE_BIN:-$(find "$HOME/.gradle/wrapper/dists" -name gradle -type f 2>/dev/null | head -n 1 || true)}"
if [ -n "$GRADLE_BIN" ]; then
  cd "$ANDROID_DIR"
  GRADLE_OPTS_EXTRA=()
  if [ -n "${JAVA_HOME:-}" ]; then
    GRADLE_OPTS_EXTRA+=("-Dorg.gradle.java.home=$JAVA_HOME")
  fi
  "$GRADLE_BIN" assembleDebug --no-daemon "${GRADLE_OPTS_EXTRA[@]}"
else
  echo "Gradle binary not found in ~/.gradle/wrapper/dists; skipping APK assembly."
fi
