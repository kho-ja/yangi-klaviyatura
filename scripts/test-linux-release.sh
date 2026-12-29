#!/usr/bin/env bash
# Verify both Linux distributions without installing or starting the service.
set -euo pipefail
version="${1:?missing version}"
cd "$(dirname "$0")/../release"
deb="yangi-klaviyatura_${version}_amd64.deb"
archive="yangi-klaviyatura-$version-linux-x86_64"
sha256sum -c "$deb.sha256.txt" "$archive.tar.gz.sha256.txt"
test "$(dpkg-deb -f "$deb" Version)" = "$version"
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
dpkg-deb -x "$deb" "$work"
tar xzf "$archive.tar.gz" -C "$work"
data="$work/usr/share/yangi-klaviyatura/data"
bin="$work/usr/bin/yangi-klaviyatura-linux"
cmp "$bin" "$work/$archive/yangi-klaviyatura-linux"
diff -qr "$data" "$work/$archive/data"
test -s "$data/suggestions.bin"
if [ -s "$data/model.bin" ]; then
    test ! -e "$data/model.ykmm"
else
    test -s "$data/model.ykmm"
fi
unset YANGI_KLAVIYATURA_DATA
result="$("$bin" --data "$data" --selftest "G'isht o'zbekcha ")"
echo "$result"
[[ "$result" == *"model: yuklangan"* && "$result" == *"$data/lexicon.bin"* && "$result" == *"Ğişt özbekça"* ]]
