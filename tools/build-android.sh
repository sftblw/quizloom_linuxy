#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
target=${1:-aarch64-linux-android}
if [ "$#" -gt 1 ]; then
  echo "Usage: bash tools/build-android.sh [rust-android-target]" >&2
  exit 2
fi

# dx 0.7.10 regenerates its own launcher resources on every build.
dx build --android --target "$target" --release
root="${CARGO_TARGET_DIR:-target}/dx/quizloom_linuxy/release/android/app"
cp android/AndroidManifest.xml "$root/app/src/main/AndroidManifest.xml"
python tools/patch-android-microphone.py "$root"

res="$root/app/src/main/res"
cp android/res/drawable/ic_launcher_background.xml "$res/drawable/ic_launcher_background.xml"
cp android/res/drawable/ic_launcher_foreground.xml "$res/drawable-v24/ic_launcher_foreground.xml"

# Reassemble after installing the launcher resources and permission changes; dx's first APK
# has its default icon and generated manifest.
if ! (cd "$root" && cmd.exe /c gradlew.bat assembleRelease); then
  echo "Android release packaging failed; do not distribute the APK from the initial dx build." >&2
  exit 1
fi
