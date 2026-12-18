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

mkdir -p "$BIN_DIR" "$SERVICE_DIR"

if [ -f "$SCRIPT_DIR/yangi-klaviyatura-linux" ]; then
    cp "$SCRIPT_DIR/yangi-klaviyatura-linux" "$BIN_DIR/yangi-klaviyatura-linux"
else
    echo "Building yangi-klaviyatura-linux (release)..."
    cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux
    cp "$REPO_ROOT/target/release/yangi-klaviyatura-linux" "$BIN_DIR/yangi-klaviyatura-linux"
fi
chmod +x "$BIN_DIR/yangi-klaviyatura-linux"

mkdir -p "$DATA_DIR"
if [ -f "$SCRIPT_DIR/data/model.bin" ]; then
    cp -f "$SCRIPT_DIR/data/"* "$DATA_DIR/"
    echo "Copied model + lexicon to $DATA_DIR"
elif [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    cp -f "$REPO_ROOT/target/release/data/"* "$DATA_DIR/"
    echo "Copied model + lexicon to $DATA_DIR"
elif [ ! -f "$DATA_DIR/model.bin" ]; then
    echo "Downloading model + lexicon data bundle..."
    tmp_tar="$(mktemp)"
    if curl -fSL "$DATA_URL" -o "$tmp_tar"; then
        tar -xzf "$tmp_tar" -C "$DATA_DIR"
        echo "Installed model + lexicon to $DATA_DIR"
    else
        echo "Warning: could not download data bundle; daemon will run with exact rules only."
    fi
    rm -f "$tmp_tar"
fi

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
After=graphical-session.target

[Service]
ExecStart=$BIN_DIR/yangi-klaviyatura-linux --data $DATA_DIR
Restart=on-failure
RestartSec=2

[Install]
WantedBy=default.target
EOF

systemctl --user daemon-reload
systemctl --user enable --now yangi-klaviyatura.service || true

echo ""
echo "Installed Yangi O'zbek Klaviaturasi for Linux (Wayland & X11)."
echo "Toggle on/off anytime with: Ctrl+Alt+Y"
