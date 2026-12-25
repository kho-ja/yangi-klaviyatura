#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-0.3.1}"
ARCH="${2:-amd64}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
BIN="$REPO_ROOT/target/release/yangi-klaviyatura-linux"
DATA_DIR="$REPO_ROOT/target/release/data"
OUT_DIR="$REPO_ROOT/release"

if [ ! -f "$BIN" ]; then
    echo "Missing binary: $BIN" >&2
    exit 1
fi
if [ ! -f "$DATA_DIR/model.bin" ]; then
    echo "Missing model.bin in: $DATA_DIR" >&2
    exit 1
fi

cargo run --locked --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-engine --bin build_suggestions -- "$DATA_DIR"

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

PKG_ROOT="$WORK/pkg"
mkdir -p \
    "$PKG_ROOT/DEBIAN" \
    "$PKG_ROOT/usr/bin" \
    "$PKG_ROOT/usr/share/yangi-klaviyatura/data" \
    "$PKG_ROOT/etc/udev/rules.d" \
    "$PKG_ROOT/usr/lib/systemd/user" \
    "$OUT_DIR"

cp "$BIN" "$PKG_ROOT/usr/bin/yangi-klaviyatura-linux"
chmod 755 "$PKG_ROOT/usr/bin/yangi-klaviyatura-linux"
cp -f "$DATA_DIR/"* "$PKG_ROOT/usr/share/yangi-klaviyatura/data/"
chmod 644 "$PKG_ROOT/usr/share/yangi-klaviyatura/data/"*

echo 'KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"' \
    > "$PKG_ROOT/etc/udev/rules.d/99-yangi-klaviyatura.rules"

cat > "$PKG_ROOT/usr/lib/systemd/user/yangi-klaviyatura.service" <<'EOF'
[Unit]
Description=Yangi O'zbek Klaviaturasi (evdev + uinput)
PartOf=graphical-session.target
After=graphical-session-pre.target

[Service]
ExecStart=/usr/bin/yangi-klaviyatura-linux --data /usr/share/yangi-klaviyatura/data
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
EOF

INSTALLED_SIZE="$(du -sk "$PKG_ROOT/usr" "$PKG_ROOT/etc" | awk '{s+=$1} END {print s}')"

cat > "$PKG_ROOT/DEBIAN/control" <<EOF
Package: yangi-klaviyatura
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Depends: python3, python3-gi, python3-gi-cairo, gir1.2-gtk-3.0, gir1.2-atspi-2.0, at-spi2-core
Installed-Size: ${INSTALLED_SIZE}
Maintainer: kho-ja <https://github.com/kho-ja/yangi-klaviyatura>
Homepage: https://github.com/kho-ja/yangi-klaviyatura
Description: Yangi O'zbek Klaviaturasi (Wayland & X11)
 Automatic converter from old Uzbek Latin typing to the new 2026 Uzbek Latin
 alphabet (ö, ğ, ş, ç) using evdev + uinput. Works on both Wayland and X11.
 Toggle on/off anytime with Ctrl+Alt+Y.
EOF

cat > "$PKG_ROOT/DEBIAN/postinst" <<'EOF'
#!/usr/bin/env bash
set -e

udevadm control --reload-rules 2>/dev/null || true
udevadm trigger /dev/uinput 2>/dev/null || true

TARGET_USER="${SUDO_USER:-}"
if [ -n "$TARGET_USER" ] && [ "$TARGET_USER" != "root" ]; then
    if ! id -nG "$TARGET_USER" | grep -qw input; then
        usermod -aG input "$TARGET_USER" || true
        echo "Added $TARGET_USER to 'input' group (log out and back in once to activate)."
    fi
    UID_NUM="$(id -u "$TARGET_USER")"
    su - "$TARGET_USER" -c "XDG_RUNTIME_DIR=/run/user/$UID_NUM systemctl --user daemon-reload && XDG_RUNTIME_DIR=/run/user/$UID_NUM systemctl --user enable --now yangi-klaviyatura.service" 2>/dev/null || true
fi
exit 0
EOF
chmod 755 "$PKG_ROOT/DEBIAN/postinst"

cat > "$PKG_ROOT/DEBIAN/prerm" <<'EOF'
#!/usr/bin/env bash
set -e
TARGET_USER="${SUDO_USER:-}"
if [ -n "$TARGET_USER" ] && [ "$TARGET_USER" != "root" ]; then
    UID_NUM="$(id -u "$TARGET_USER")"
    su - "$TARGET_USER" -c "XDG_RUNTIME_DIR=/run/user/$UID_NUM systemctl --user disable --now yangi-klaviyatura.service" 2>/dev/null || true
fi
exit 0
EOF
chmod 755 "$PKG_ROOT/DEBIAN/prerm"

OUT_DEB="$OUT_DIR/yangi-klaviyatura_${VERSION}_${ARCH}.deb"
dpkg-deb --build --root-owner-group "$PKG_ROOT" "$OUT_DEB"
(cd "$OUT_DIR" && sha256sum "$(basename "$OUT_DEB")" > "$(basename "$OUT_DEB").sha256.txt")
echo "Built Linux .deb package: $OUT_DEB"
