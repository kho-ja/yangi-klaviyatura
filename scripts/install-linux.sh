#!/usr/bin/env bash
set -euo pipefail

BIN_DIR="$HOME/.local/bin"
DATA_DIR="$HOME/.local/share/yangi-klaviyatura/data"
SERVICE_DIR="$HOME/.config/systemd/user"
SERVICE_FILE="$SERVICE_DIR/yangi-klaviyatura.service"
UDEV_RULE="/etc/udev/rules.d/99-yangi-klaviyatura.rules"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

DATA_URL="${YANGI_DATA_URL:-https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.2.0/yangi-klaviyatura-data-0.2.0.tar.gz}"

if ! /usr/bin/python3 -I -c 'import gi; gi.require_foreign("cairo"); gi.require_version("Gtk","3.0"); gi.require_version("Atspi","2.0"); from gi.repository import Gtk, Atspi'; then
    echo "Install python3-gi, python3-gi-cairo, gir1.2-gtk-3.0, gir1.2-atspi-2.0 and at-spi2-core first." >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$SERVICE_DIR"

if [ -f "$SCRIPT_DIR/yangi-klaviyatura-linux" ]; then
    binary="$SCRIPT_DIR/yangi-klaviyatura-linux"
else
    echo "Building yangi-klaviyatura-linux (release)..."
    cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux
    binary="$REPO_ROOT/target/release/yangi-klaviyatura-linux"
fi

mkdir -p "$DATA_DIR"
stage="$(mktemp -d "$DATA_DIR/.stage.XXXXXXXX")"
bin_tmp="$(mktemp "$BIN_DIR/.yk.XXXXXXXX")"
trap 'rm -rf "$stage"; rm -f "$bin_tmp"' EXIT
source_dir=""
if [ -f "$SCRIPT_DIR/data/model.bin" ]; then
    source_dir="$SCRIPT_DIR/data"
elif [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    source_dir="$REPO_ROOT/target/release/data"
elif [ ! -f "$DATA_DIR/model.bin" ]; then
    curl -fSL "$DATA_URL" -o "$stage/data.tar.gz"
    mkdir "$stage/data"
    tar -xzf "$stage/data.tar.gz" -C "$stage/data"
    source_dir="$stage/data"
fi
if [ -n "$source_dir" ]; then
    for file in "$source_dir"/*; do
        [ -f "$file" ] || continue
        target="$stage/$(basename "$file")"
        cp "$file" "$target"
        sync "$target"
        mv -f "$target" "$DATA_DIR/"
    done
fi

install -m 755 "$binary" "$bin_tmp"
mv -f "$bin_tmp" "$BIN_DIR/yangi-klaviyatura-linux"

# One-time udev rule + input group for /dev/uinput and /dev/input/event*
if [ ! -f "$UDEV_RULE" ]; then
    echo "Installing udev rule for /dev/uinput (sudo required)..."
    echo 'KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"' | sudo tee "$UDEV_RULE" >/dev/null
    sudo udevadm control --reload-rules
    sudo udevadm trigger /dev/uinput || true
fi

if ! id -nG "$USER" | grep -qw input; then
    echo "Adding $USER to 'input' group (sudo required)..."
    sudo usermod -aG input "$USER"
    echo "NOTE: Log out and log back in once so the 'input' group takes effect."
fi

cat > "$SERVICE_FILE" <<EOF
[Unit]
Description=Yangi O'zbek Klaviaturasi (evdev + uinput)
PartOf=graphical-session.target
After=graphical-session-pre.target

[Service]
ExecStart="%h/.local/bin/yangi-klaviyatura-linux" --data "%h/.local/share/yangi-klaviyatura/data"
Restart=on-failure
RestartSec=2

[Install]
WantedBy=graphical-session.target
EOF

systemctl --user daemon-reload
systemctl --user enable yangi-klaviyatura.service
systemctl --user restart yangi-klaviyatura.service

echo ""
echo "Installed Yangi O'zbek Klaviaturasi for Linux (Wayland & X11)."
echo "Ctrl+Alt+Y — power, Ctrl+Alt+L — alphabet, ↑/↓ — select, Tab — accept"
