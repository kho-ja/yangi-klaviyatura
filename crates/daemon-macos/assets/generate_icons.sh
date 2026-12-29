#!/usr/bin/env bash
# macOS menyu paneli (tray-*.png, 36x36 @2x RGBA) va ilova belgisi
# (YangiKlaviyatura.icns) tasvirlarini crates/daemon-windows/*.ico
# manba fayllaridan (256x256 1-dizayn) sips + iconutil orqali yaratadi.
#
# Ishga tushirish:
#   crates/daemon-macos/assets/generate_icons.sh

set -euo pipefail

ASSETS_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WIN_DIR="$(cd "${ASSETS_DIR}/../../daemon-windows" && pwd)"

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/yk-icons.XXXXXX")"
trap 'rm -rf "${TMP_DIR}"' EXIT

STATES=(active off old exception unavailable error)

for state in "${STATES[@]}"; do
    ico="${WIN_DIR}/${state}.ico"
    if [[ ! -f "${ico}" ]]; then
        echo "Manba ICO topilmadi: ${ico}" >&2
        exit 1
    fi

    src_png="${TMP_DIR}/${state}-256.png"
    sips -s format png "${ico}" --out "${src_png}" >/dev/null
    sips -z 36 36 "${src_png}" --out "${ASSETS_DIR}/tray-${state}.png" >/dev/null
    cp "${ASSETS_DIR}/tray-${state}.png" "${ASSETS_DIR}/../../daemon-linux/assets/tray-${state}.png"
    echo "Generated tray-${state}.png"
done

ICONSET_DIR="${TMP_DIR}/YangiKlaviyatura.iconset"
mkdir -p "${ICONSET_DIR}"

ACTIVE_PNG="${TMP_DIR}/active-256.png"
ICNS_SPECS=(
    "icon_16x16.png:16"
    "icon_16x16@2x.png:32"
    "icon_32x32.png:32"
    "icon_32x32@2x.png:64"
    "icon_128x128.png:128"
    "icon_128x128@2x.png:256"
    "icon_256x256.png:256"
    "icon_256x256@2x.png:512"
    "icon_512x512.png:512"
    "icon_512x512@2x.png:1024"
)

for entry in "${ICNS_SPECS[@]}"; do
    name="${entry%%:*}"
    px="${entry##*:}"
    sips -z "${px}" "${px}" "${ACTIVE_PNG}" --out "${ICONSET_DIR}/${name}" >/dev/null
done

iconutil -c icns "${ICONSET_DIR}" -o "${ASSETS_DIR}/YangiKlaviyatura.icns"
echo "Generated YangiKlaviyatura.icns"
