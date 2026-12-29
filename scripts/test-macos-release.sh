#!/usr/bin/env bash
# Check the actual archives without launching a keyboard or changing login items.
set -euo pipefail
version="${1:?missing version}"
release_dir="$(cd "$(dirname "$0")/../release" && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
export HOME="$work/home" YANGI_SKIP_LAUNCHCTL=1 YANGI_CODESIGN_IDENTITY=-
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
unset YANGI_KLAVIYATURA_DATA
mkdir "$HOME"
cd "$work"
pkg="Yangi-Ozbek-Klaviaturasi-$version-macos-aarch64.pkg"
archive="yangi-klaviyatura-$version-macos-aarch64"
(cd "$release_dir" && shasum -a 256 -c "$pkg.sha256.txt" "$archive.tar.gz.sha256.txt")
pkgutil --expand-full "$release_dir/$pkg" "$work/package"
app="$(find "$work/package" -name '*.app' -type d -print -quit)"
test -n "$app"
codesign --verify --strict "$app"
test "$(plutil -extract CFBundleShortVersionString raw -o - "$app/Contents/Info.plist")" = "$version"
payload="$app/Contents/Resources/data"
test -s "$payload/model.ykmm"
"$app/Contents/MacOS/yangi-klaviyatura-macos" --selftest "G'isht o'zbekcha " | grep -F 'Ğişt özbekça'
tar xzf "$release_dir/$archive.tar.gz"
bash "$archive/install-macos.sh"
installed="$HOME/Applications/Yangi O'zbek Klaviaturasi.app/Contents/Resources/data"
cmp "$installed/suggestions.bin" "$payload/suggestions.bin"
# Upgrade from a binary model to a mapped-only package with legacy suffix files.
for name in model.bin suffixes.txt affixes.txt; do
    printf stale > "$installed/$name"
done
rm -f "$archive/data/model.bin"
cp "$payload/model.ykmm" "$archive/data/"
bash "$archive/install-macos.sh"
for name in model.bin suffixes.txt affixes.txt; do
    test ! -e "$installed/$name"
done
cmp "$installed/model.ykmm" "$payload/model.ykmm"
