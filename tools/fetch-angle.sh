#!/bin/bash
# ANGLE (https://chromium.googlesource.com/angle/angle, BSD-3-Clause): OpenGL ES on Metal, which
# Quest apps that draw with OpenGL ES need (Klepton's KL_GLFB path; without it they show nothing).
# This takes the two prebuilt libraries out of the Klepton fork's v0.1.0 player release (ANGLE at
# commit 25e72112 with the fork's angle-patches/klepton.patch), pinned to the release's checksum
# and to each library's fingerprint as the fork records them in launcher/shared-runtime.json, into
# reference/angle-prebuilt/ (git-ignored). The Makefile prefers an ANGLE built here from source
# (reference/klepton-moltenvr/vendor/out/Release, the fork's `make angle-fetch` then `gn gen` with
# is_debug=false, angle_enable_vulkan=false, angle_enable_swiftshader=false) and runs this
# otherwise.
set -euo pipefail
cd "$(dirname "$0")/.."

RELEASE=v0.1.0
ZIP=APK-VR-Library-macOS-arm64-$RELEASE.zip
ZIP_SHA256=fe0881a00d23aeb0953d86a50d3455de942fc5c807b2b93eca0b469c8a346b7d
EGL_SHA256=2ce7ebcdb842b5b665d17e639ce6396eb097acfc2d4f26962a29176e61d99aa6
GLES_SHA256=17230f7e5a350268170cc0ec11315134de9b0ac941b1685f2c59d7d35ad6775a
DEST=reference/angle-prebuilt
[ -f "$DEST/.version" ] && [ "$(cat "$DEST/.version")" = "$RELEASE" ] && exit 0

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
curl -fsSL -o "$TMP/$ZIP" "https://github.com/armax9/Klepton-MoltenVR/releases/download/$RELEASE/$ZIP"
echo "$ZIP_SHA256  $TMP/$ZIP" | shasum -a 256 -c - >/dev/null || { echo "Klepton $RELEASE: checksum doesn't match"; exit 1; }
unzip -q -j "$TMP/$ZIP" 'APK VR Library/runtime/graphics/angle/libEGL.dylib' \
    'APK VR Library/runtime/graphics/angle/libGLESv2.dylib' -d "$TMP/angle"
echo "$EGL_SHA256  $TMP/angle/libEGL.dylib" | shasum -a 256 -c - >/dev/null || { echo "libEGL.dylib: fingerprint doesn't match"; exit 1; }
echo "$GLES_SHA256  $TMP/angle/libGLESv2.dylib" | shasum -a 256 -c - >/dev/null || { echo "libGLESv2.dylib: fingerprint doesn't match"; exit 1; }
rm -rf "$DEST"
mkdir -p "$DEST"
cp "$TMP/angle/libEGL.dylib" "$TMP/angle/libGLESv2.dylib" "$DEST/"
echo "$RELEASE" > "$DEST/.version"
echo "ANGLE (Klepton $RELEASE) in $DEST"
