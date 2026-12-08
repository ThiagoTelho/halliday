#!/bin/bash
# The firmware a Realtek RTL8761B USB Bluetooth adapter needs at every power-up (the optional
# adapter for the Sense controllers: core/halliday-core/src/adapter/). Realtek's files as the
# linux-firmware project distributes them (rtl_bt/, "Redistributable", Realtek's licence
# beside them), pinned to a tag and to each file's fingerprint, into
# reference/adapter-firmware/ (git-ignored): never committed, copied into the app's bundle by
# the Makefile with the licence.
set -euo pipefail
cd "$(dirname "$0")/.."

TAG=20261124
BASE="https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain"
DEST=reference/adapter-firmware
[ -f "$DEST/.version" ] && [ "$(cat "$DEST/.version")" = "$TAG" ] && exit 0

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
take() { # path in linux-firmware, the name to keep, its SHA-256
    curl -fsSL -A halliday-build -o "$TMP/$2" "$BASE/$1?h=$TAG"
    echo "$3  $TMP/$2" | shasum -a 256 -c - >/dev/null || { echo "$2: fingerprint doesn't match"; exit 1; }
}
take rtl_bt/rtl8761bu_fw.bin rtl8761bu_fw.bin 1d7a9597349ad89344fa16c1913d3e39e9a12e966e417ca16871bc79bbe59edb
take rtl_bt/rtl8761bu_config.bin rtl8761bu_config.bin 6c28a3f07c6a30ed208c4b64862a23f02b7d93543ea980edd24df16bab45095f
take LICENSES/LICENCE.rtlwifi_firmware.txt LICENCE.rtlwifi_firmware.txt a61351665b4f264f6c631364f85b907d8f8f41f8b369533ef4021765f9f3b62e
rm -rf "$DEST"
mkdir -p "$DEST"
cp "$TMP"/* "$DEST/"
echo "$TAG" > "$DEST/.version"
echo "Adapter firmware (linux-firmware $TAG) in $DEST"
