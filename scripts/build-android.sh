#!/usr/bin/env bash
# Cross-compile NexServ for Android from a Linux/macOS host with the NDK.
#
# Prereqs:
#   rustup target add aarch64-linux-android armv7-linux-androideabi
#   $ANDROID_NDK_HOME pointing at an NDK install
#   cargo-ndk:  cargo install cargo-ndk
#
# Produces backend/target/aarch64-linux-android/release/nexserv
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT/backend"

: "${ANDROID_NDK_HOME:?set ANDROID_NDK_HOME to your NDK path}"
API_LEVEL="${API_LEVEL:-26}"   # Android 8.0 (API 26) — the stated minimum

for t in aarch64-linux-android armv7-linux-androideabi x86_64-linux-android; do
  echo "== building $t (api $API_LEVEL) =="
  cargo ndk -t "$t" --platform "$API_LEVEL" build --release || {
    echo "warn: $t build failed — continuing" >&2
  }
done

echo "done. Binaries under target/<triple>/release/"
