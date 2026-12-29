#!/usr/bin/env bash
# Run as the desktop user. Only the package manager needs sudo.
set -euo pipefail

repo="kho-ja/yangi-klaviyatura"
os="$(uname -s)"
arch="$(uname -m)"
case "$os/$arch" in
    Darwin/arm64|Darwin/aarch64) format=pkg ;;
    Linux/x86_64)
        if command -v apt-get >/dev/null && command -v dpkg >/dev/null; then
            format=deb
        else
            format=tar
        fi
        ;;
    *)
        echo "$os ($arch) uçun tayyor paket yöq. https://github.com/$repo#örnatiş" >&2
        exit 1
        ;;
esac

download() {
    curl --proto '=https' --proto-redir '=https' -fsSL --retry 3 "$@"
}

url="$(download -o /dev/null -w '%{url_effective}' "https://github.com/$repo/releases/latest")"
tag="${url##*/}"
if [[ ! "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "GitHub’dan sönggi versiyani aniqlab bölmadi." >&2
    exit 1
fi
version="${tag#v}"
case "$format" in
    pkg) file="Yangi-Ozbek-Klaviaturasi-$version-macos-aarch64.pkg" ;;
    deb) file="yangi-klaviyatura_${version}_amd64.deb" ;;
    tar) file="yangi-klaviyatura-$version-linux-x86_64.tar.gz" ;;
esac

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
base="https://github.com/$repo/releases/download/$tag"
echo "$file yuklanmoqda…"
download "$base/$file.sha256.txt" -o "$tmp/checksum"
download "$base/$file" -o "$tmp/$file"
expected="$(cat "$tmp/checksum")"
if [ "$os" = Darwin ]; then
    actual="$(cd "$tmp" && shasum -a 256 "$file")"
else
    actual="$(cd "$tmp" && sha256sum "$file")"
fi
if [ -z "$actual" ] || [ "$actual" != "$expected" ]; then
    echo "SHA-256 mos kelmadi. Örnatiş töxtatildi." >&2
    exit 1
fi

echo "SHA-256 tekşirildi. Yangi Klaviyatura $tag örnatilmoqda…"
case "$format" in
    pkg) sudo installer -pkg "$tmp/$file" -target / ;;
    deb) sudo apt-get install -y "$tmp/$file" ;;
    tar)
        tar -xzf "$tmp/$file" -C "$tmp"
        bash "$tmp/${file%.tar.gz}/install-linux.sh"
        ;;
esac

echo "Yangi Klaviyatura $tag örnatildi."
if [ "$os" = Darwin ]; then
    echo "System Settings → Privacy & Security → Accessibility bölimida ilovaga ruxsat bering."
    echo "Ctrl+Option+Y — yoqiş yoki öçiriş. Ctrl+Option+L — yozuvni almaştiriş."
else
    echo "input guruhiga yangi qöşilgan bölsangiz, tizimdan çiqib, qayta kiring."
    echo "Ctrl+Alt+Y — yoqiş yoki öçiriş. Ctrl+Alt+L — yozuvni almaştiriş."
fi
