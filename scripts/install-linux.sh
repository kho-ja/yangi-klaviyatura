#!/usr/bin/env bash
set -euo pipefail

if [ -d "$HOME/.cargo/bin" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
fi

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

DEFAULT_VERSION="0.6.0"
if [ -s "$SCRIPT_DIR/VERSION" ]; then
    DEFAULT_VERSION="$(cat "$SCRIPT_DIR/VERSION")"
elif [ -f "$REPO_ROOT/crates/daemon-linux/Cargo.toml" ]; then
    parsed_version="$(tr -d '\r' < "$REPO_ROOT/crates/daemon-linux/Cargo.toml" | sed -n 's/^version = "\([^"]*\)"/\1/p' | head -n 1 || true)"
    if [ -n "$parsed_version" ]; then
        DEFAULT_VERSION="$parsed_version"
    fi
fi
VERSION="${1:-$DEFAULT_VERSION}"

BIN_DIR="$HOME/.local/bin"
SHARE_DIR="$HOME/.local/share/yangi-klaviyatura"
DATA_DIR="$SHARE_DIR/data"
ASSETS_DIR="$SHARE_DIR/assets"
APPS_DIR="$HOME/.local/share/applications"
DESKTOP_FILE="$APPS_DIR/yangi-klaviyatura.desktop"
SERVICE_DIR="$HOME/.config/systemd/user"
SERVICE_FILE="$SERVICE_DIR/yangi-klaviyatura.service"
UDEV_RULE="/etc/udev/rules.d/99-yangi-klaviyatura.rules"

DATA_URL="${YANGI_DATA_URL:-https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.2.0/yangi-klaviyatura-data-0.2.0.tar.gz}"

if ! /usr/bin/python3 -I -c 'import gi; gi.require_foreign("cairo"); gi.require_version("Gtk","3.0"); gi.require_version("Atspi","2.0"); from gi.repository import Gtk, Atspi'; then
    echo "Avval python3-gi, python3-gi-cairo, gir1.2-gtk-3.0, gir1.2-atspi-2.0 va at-spi2-core paketlarini örnating." >&2
    exit 1
fi

mkdir -p "$BIN_DIR" "$DATA_DIR" "$ASSETS_DIR" "$APPS_DIR" "$SERVICE_DIR"

# 1. Locate or build binary
if [ -n "${YANGI_LINUX_BIN:-}" ] && [ -f "$YANGI_LINUX_BIN" ]; then
    binary="$YANGI_LINUX_BIN"
elif [ -f "$SCRIPT_DIR/yangi-klaviyatura-linux" ]; then
    binary="$SCRIPT_DIR/yangi-klaviyatura-linux"
else
    echo "Yangi Klaviyatura (linux) yiğilmoqda…"
    cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-linux
    binary="$REPO_ROOT/target/release/yangi-klaviyatura-linux"
fi

# 2. Stage runtime data (model.ykmm, model.bin, suggestions.bin, lexicon.bin, english_reject.txt, uz_UZ.aff)
WORK="$(mktemp -d)"
bin_tmp="$(mktemp "$BIN_DIR/.yk.XXXXXXXX")"
trap 'rm -rf "$WORK"; rm -f "$bin_tmp"' EXIT
STAGE_DATA="$WORK/data"
bundled_data=0
mkdir -p "$STAGE_DATA"

copy_data_source() {
    local src="$1"
    for name in model.ykmm model.bin suggestions.bin lexicon.bin english_reject.txt uz_UZ.aff; do
        if [ -f "$src/$name" ]; then
            cp -f "$src/$name" "$STAGE_DATA/$name"
        fi
    done
}

if [ -n "${YANGI_KLAVIYATURA_DATA:-}" ] && { [ -f "$YANGI_KLAVIYATURA_DATA/model.ykmm" ] || [ -f "$YANGI_KLAVIYATURA_DATA/model.bin" ]; }; then
    copy_data_source "$YANGI_KLAVIYATURA_DATA"
    echo "Ma’lumotlar tayyorlandi — YANGI_KLAVIYATURA_DATA=$YANGI_KLAVIYATURA_DATA"
elif [ -f "$SCRIPT_DIR/data/model.ykmm" ] || [ -f "$SCRIPT_DIR/data/model.bin" ]; then
    copy_data_source "$SCRIPT_DIR/data"
    bundled_data=1
    echo "Ma’lumotlar tayyorlandi — $SCRIPT_DIR/data"
elif [ -f "$REPO_ROOT/target/release/data/model.ykmm" ] || [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    copy_data_source "$REPO_ROOT/target/release/data"
    echo "Ma’lumotlar tayyorlandi — $REPO_ROOT/target/release/data"
elif [ -f "$DATA_DIR/model.ykmm" ] || [ -f "$DATA_DIR/model.bin" ]; then
    copy_data_source "$DATA_DIR"
    echo "Mavjud ma’lumotlar işlatiladi — $DATA_DIR"
else
    echo "Model va luğat yuklanmoqda ($VERSION)..."
    tmp_tar="$WORK/data.tar.gz"
    if curl -fSL "$DATA_URL" -o "$tmp_tar"; then
        tar -xzf "$tmp_tar" -C "$STAGE_DATA"
        echo "Model va luğat yuklandi."
    else
        echo "Ma’lumotlarni yuklab bölmadi — $DATA_URL" >&2
    fi
fi

# Build mapped model and suggestions if only model.bin / lexicon.bin are present
if [ ! -f "$STAGE_DATA/model.ykmm" ] && [ -f "$STAGE_DATA/model.bin" ] && [ -f "$REPO_ROOT/Cargo.toml" ]; then
    echo "model.bin asosida model.ykmm yaratilmoqda…"
    cargo run --locked --release --manifest-path "$REPO_ROOT/Cargo.toml" \
        -p yangi-klaviyatura-engine --bin build_mapped -- \
        "$STAGE_DATA/model.bin" "$STAGE_DATA/model.ykmm"
fi

if [ ! -f "$STAGE_DATA/suggestions.bin" ] && [ -f "$STAGE_DATA/lexicon.bin" ] && [ -f "$REPO_ROOT/Cargo.toml" ]; then
    echo "lexicon.bin asosida suggestions.bin yaratilmoqda…"
    cargo run --locked --release --manifest-path "$REPO_ROOT/Cargo.toml" \
        -p yangi-klaviyatura-engine --bin build_suggestions -- \
        "$STAGE_DATA"
fi

# Atomically move runtime data files (preserves mmap safety)
for name in model.ykmm model.bin suggestions.bin lexicon.bin english_reject.txt uz_UZ.aff; do
    if [ -f "$STAGE_DATA/$name" ]; then
        tmp_data="$(mktemp "$DATA_DIR/.${name}.XXXXXXXX")"
        cp "$STAGE_DATA/$name" "$tmp_data"
        sync "$tmp_data" 2>/dev/null || true
        mv -f "$tmp_data" "$DATA_DIR/$name"
    fi
done

# Avoid shadowing a mapped-only update with the previous installation's model.
if [ -f "$STAGE_DATA/model.ykmm" ] && [ ! -f "$STAGE_DATA/model.bin" ] && [ -f "$DATA_DIR/model.bin" ]; then
    mv -f "$DATA_DIR/model.bin" "$WORK/old-model.bin"
fi
# Legacy suffix lists take precedence over the archive's dictionary.
if [ "$bundled_data" = 1 ] && [ -f "$STAGE_DATA/uz_UZ.aff" ]; then
    for name in suffixes.txt affixes.txt; do
        if [ -f "$DATA_DIR/$name" ]; then
            mv -f "$DATA_DIR/$name" "$WORK/old-$name"
        fi
    done
fi

# A replacement dictionary must never use the previous suggestion index.
if [ -f "$STAGE_DATA/lexicon.bin" ] && [ ! -f "$STAGE_DATA/suggestions.bin" ] && [ -f "$DATA_DIR/suggestions.bin" ]; then
    mv -f "$DATA_DIR/suggestions.bin" "$WORK/old-suggestions.bin"
fi

# 3. Install Design 1 tray icons and audio assets
ASSETS_SRC=""
if [ -d "$REPO_ROOT/crates/daemon-linux/assets" ]; then
    ASSETS_SRC="$REPO_ROOT/crates/daemon-linux/assets"
elif [ -d "$SCRIPT_DIR/assets" ]; then
    ASSETS_SRC="$SCRIPT_DIR/assets"
elif [ -d "$REPO_ROOT/crates/daemon-macos/assets" ]; then
    ASSETS_SRC="$REPO_ROOT/crates/daemon-macos/assets"
fi

if [ -n "$ASSETS_SRC" ]; then
    for asset in \
        tray-active.png \
        tray-off.png \
        tray-old.png \
        tray-exception.png \
        tray-unavailable.png \
        tray-error.png \
        intro.wav \
        tap.wav; do
        if [ -f "$ASSETS_SRC/$asset" ]; then
            install -m 644 "$ASSETS_SRC/$asset" "$ASSETS_DIR/$asset"
        fi
    done
else
    echo "Tasvir va tovüşlar papkasi topilmadi. Menyuda zaxira belgilar körsatiladi." >&2
fi

# Share the scalable launcher icon with the XDG autostart entry.
icon="$REPO_ROOT/docs/assets/yangi-klaviyatura.svg"
if [ -f "$SCRIPT_DIR/assets/yangi-klaviyatura.svg" ]; then
    icon="$SCRIPT_DIR/assets/yangi-klaviyatura.svg"
fi
if [ -f "$icon" ]; then
    install -Dm644 "$icon" "$HOME/.local/share/icons/hicolor/scalable/apps/yangi-klaviyatura.svg"
elif [ -f "$ASSETS_DIR/tray-active.png" ]; then
    install -Dm644 "$ASSETS_DIR/tray-active.png" "$HOME/.local/share/pixmaps/yangi-klaviyatura.png"
fi

# 4. Install binary atomically
install -m 755 "$binary" "$bin_tmp"
mv -f "$bin_tmp" "$BIN_DIR/yangi-klaviyatura-linux"

# 5. Post-install selftest verification
if [ -f "$DATA_DIR/model.ykmm" ] || [ -f "$DATA_DIR/model.bin" ]; then
    result="$("$BIN_DIR/yangi-klaviyatura-linux" --data "$DATA_DIR" --selftest "G'isht o'zbekcha ")"
    if [[ "$result" != *"model: yuklangan"* || "$result" != *"Ğişt özbekça"* ]]; then
        echo "Linux sinovida xato — $result" >&2
        exit 1
    fi
    echo "Model yuklandi. Yozuvni ögiriş sinovdan ötdi."
else
    result="$("$BIN_DIR/yangi-klaviyatura-linux" --data "$DATA_DIR" --selftest "G'isht o'zbekcha ")"
    if [[ "$result" != *"Ğişt"* ]]; then
        echo "Linux sinovida xato — $result" >&2
        exit 1
    fi
    echo "Qoidalar sinovdan ötdi. $DATA_DIR içida model topilmadi."
fi

# 6. Install desktop entry
cat > "$DESKTOP_FILE" <<EOF
[Desktop Entry]
Type=Application
Name=Yangi O'zbek Klaviaturasi
Comment=2026-yilgi yangi o'zbek alifbosiga avtomatik konvertatsiya (Wayland va X11)
Exec=${BIN_DIR}/yangi-klaviyatura-linux --data ${DATA_DIR}
Icon=yangi-klaviyatura
Terminal=false
Categories=Utility;
StartupNotify=false
EOF

# 7. One-time udev rule + input group for /dev/uinput and /dev/input/event*
if [ ! -f "$UDEV_RULE" ]; then
    echo "/dev/uinput uçun udev qoidasi örnatilmoqda (sudo kerak)…"
    echo 'KERNEL=="uinput", MODE="0660", GROUP="input", OPTIONS+="static_node=uinput"' | sudo tee "$UDEV_RULE" >/dev/null
    sudo udevadm control --reload-rules
    sudo udevadm trigger /dev/uinput || true
fi

if ! id -nG "$USER" | grep -qw input; then
    echo "$USER input guruhiga qöşilmoqda (sudo kerak)…"
    sudo usermod -aG input "$USER"
    echo "input guruhi ruxsatlari kuçga kirişi uçun tizimdan çiqib, qayta kiring."
fi

# 8. Install and start systemd user service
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
echo "Yangi Klaviyatura ($VERSION) Linux uçun örnatildi."
echo "Ctrl+Alt+Y — yoqiş yoki öçiriş. Ctrl+Alt+L — yozuvni almaştiriş."
