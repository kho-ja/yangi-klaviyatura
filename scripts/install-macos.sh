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
elif [ -f "$REPO_ROOT/crates/daemon-macos/Cargo.toml" ]; then
    parsed_version="$(tr -d '\r' < "$REPO_ROOT/crates/daemon-macos/Cargo.toml" | sed -n 's/^version = "\([^"]*\)"/\1/p' | head -n 1 || true)"
    if [ -n "$parsed_version" ]; then
        DEFAULT_VERSION="$parsed_version"
    fi
fi
VERSION="${1:-$DEFAULT_VERSION}"

APP_ROOT="$HOME/Applications"
APP="$APP_ROOT/Yangi O'zbek Klaviaturasi.app"
BIN_DST="$APP/Contents/MacOS/yangi-klaviyatura-macos"
RES_DIR="$APP/Contents/Resources"
DATA_DST="$RES_DIR/data"
LOG_DIR="$HOME/Library/Logs/YangiKlaviyatura"
LAUNCH_AGENTS_DIR="$HOME/Library/LaunchAgents"
OLD_USER_PLIST="$LAUNCH_AGENTS_DIR/uz.yangi-klaviyatura.plist"
USER_PLIST="$LAUNCH_AGENTS_DIR/uz.yangi-klaviyatura.user.plist"
SYSTEM_PLIST="/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
UID_NUM="$(id -u)"

DATA_URL="${YANGI_DATA_URL:-https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.2.0/yangi-klaviyatura-data-0.2.0.tar.gz}"

mkdir -p "$APP/Contents/MacOS" "$DATA_DST" "$LOG_DIR" "$LAUNCH_AGENTS_DIR"

# 1. Locate or build binary
if [ -n "${YANGI_MACOS_BIN:-}" ] && [ -f "$YANGI_MACOS_BIN" ]; then
    binary="$YANGI_MACOS_BIN"
elif [ -f "$SCRIPT_DIR/yangi-klaviyatura-macos" ]; then
    binary="$SCRIPT_DIR/yangi-klaviyatura-macos"
else
    echo "Building yangi-klaviyatura-macos (release)..."
    cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-macos
    binary="$REPO_ROOT/target/release/yangi-klaviyatura-macos"
fi

# 2. Stage runtime data (model.ykmm, suggestions.bin, lexicon.bin, english_reject.txt, uz_UZ.aff)
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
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
    echo "Staged data from YANGI_KLAVIYATURA_DATA=$YANGI_KLAVIYATURA_DATA"
elif [ -f "$SCRIPT_DIR/data/model.ykmm" ] || [ -f "$SCRIPT_DIR/data/model.bin" ]; then
    copy_data_source "$SCRIPT_DIR/data"
    bundled_data=1
    echo "Staged data from $SCRIPT_DIR/data"
elif [ -f "$REPO_ROOT/target/release/data/model.ykmm" ] || [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    copy_data_source "$REPO_ROOT/target/release/data"
    echo "Staged data from $REPO_ROOT/target/release/data"
elif [ -f "$DATA_DST/model.ykmm" ] || [ -f "$DATA_DST/model.bin" ]; then
    copy_data_source "$DATA_DST"
    echo "Reusing existing data from $DATA_DST"
else
    echo "Downloading model + lexicon data bundle..."
    tmp_tar="$WORK/data.tar.gz"
    if curl -fSL "$DATA_URL" -o "$tmp_tar"; then
        tar -xzf "$tmp_tar" -C "$STAGE_DATA"
        echo "Downloaded data bundle."
    else
        echo "Warning: could not download data bundle from $DATA_URL" >&2
    fi
fi

# Build mapped model and suggestions if only model.bin / lexicon.bin are present.
if [ ! -f "$STAGE_DATA/model.ykmm" ] && [ -f "$STAGE_DATA/model.bin" ] && [ -f "$REPO_ROOT/Cargo.toml" ]; then
    echo "Building model.ykmm from model.bin..."
    cargo run --locked --release --manifest-path "$REPO_ROOT/Cargo.toml" \
        -p yangi-klaviyatura-engine --bin build_mapped -- \
        "$STAGE_DATA/model.bin" "$STAGE_DATA/model.ykmm"
fi

if [ ! -f "$STAGE_DATA/suggestions.bin" ] && [ -f "$STAGE_DATA/lexicon.bin" ] && [ -f "$REPO_ROOT/Cargo.toml" ]; then
    echo "Building suggestions.bin from lexicon.bin..."
    cargo run --locked --release --manifest-path "$REPO_ROOT/Cargo.toml" \
        -p yangi-klaviyatura-engine --bin build_suggestions -- \
        "$STAGE_DATA"
fi

# Atomically move runtime files into the bundle (preserves mmap safety).
for name in model.ykmm model.bin suggestions.bin lexicon.bin english_reject.txt uz_UZ.aff; do
    if [ -f "$STAGE_DATA/$name" ]; then
        tmp_data="$(mktemp "$DATA_DST/.${name}.XXXXXXXX")"
        cp "$STAGE_DATA/$name" "$tmp_data"
        mv -f "$tmp_data" "$DATA_DST/$name"
    fi
done

# Do not leave a previous binary model ahead of the newly installed mapped one.
if [ -f "$STAGE_DATA/model.ykmm" ] && [ ! -f "$STAGE_DATA/model.bin" ] && [ -f "$DATA_DST/model.bin" ]; then
    mv -f "$DATA_DST/model.bin" "$WORK/old-model.bin"
fi
# Legacy suffix lists take precedence over the archive's dictionary.
if [ "$bundled_data" = 1 ] && [ -f "$STAGE_DATA/uz_UZ.aff" ]; then
    for name in suffixes.txt affixes.txt; do
        if [ -f "$DATA_DST/$name" ]; then
            mv -f "$DATA_DST/$name" "$WORK/old-$name"
        fi
    done
fi

# A replacement dictionary must never use the previous suggestion index.
if [ -f "$STAGE_DATA/lexicon.bin" ] && [ ! -f "$STAGE_DATA/suggestions.bin" ] && [ -f "$DATA_DST/suggestions.bin" ]; then
    mv -f "$DATA_DST/suggestions.bin" "$WORK/old-suggestions.bin"
fi

# 3. Install binary, app icon, and Info.plist
bin_tmp="$(mktemp "$APP/Contents/MacOS/.yk.XXXXXXXX")"
install -m 755 "$binary" "$bin_tmp"
mv -f "$bin_tmp" "$BIN_DST"

ICON_SRC=""
if [ -f "$REPO_ROOT/crates/daemon-macos/assets/YangiKlaviyatura.icns" ]; then
    ICON_SRC="$REPO_ROOT/crates/daemon-macos/assets/YangiKlaviyatura.icns"
elif [ -f "$SCRIPT_DIR/assets/YangiKlaviyatura.icns" ]; then
    ICON_SRC="$SCRIPT_DIR/assets/YangiKlaviyatura.icns"
fi
if [ -n "$ICON_SRC" ]; then
    cp -f "$ICON_SRC" "$RES_DIR/YangiKlaviyatura.icns"
else
    echo "Warning: YangiKlaviyatura.icns not found; app bundle will use default icon." >&2
fi

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>uz</string>
    <key>CFBundleExecutable</key>
    <string>yangi-klaviyatura-macos</string>
    <key>CFBundleIdentifier</key>
    <string>uz.yangi-klaviyatura</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Yangi O'zbek Klaviaturasi</string>
    <key>CFBundleDisplayName</key>
    <string>Yangi O'zbek Klaviaturasi</string>
    <key>CFBundleIconFile</key>
    <string>YangiKlaviyatura</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSUIElement</key>
    <true/>
</dict>
</plist>
EOF

# 4. Stable local code signing
SIGN_IDENTITY="${YANGI_CODESIGN_IDENTITY:-}"
if [ -z "$SIGN_IDENTITY" ]; then
    if security find-identity -v -p codesigning 2>/dev/null | grep -v "CSSMERR_TP_CERT_REVOKED" | grep -Fq '"Yangi Klaviyatura Local"'; then
        SIGN_IDENTITY="Yangi Klaviyatura Local"
    fi
fi

if [ -n "$SIGN_IDENTITY" ]; then
    echo "Signing app bundle with identity: $SIGN_IDENTITY"
    if ! codesign --force --deep --options runtime --identifier uz.yangi-klaviyatura --sign "$SIGN_IDENTITY" "$APP" 2>/dev/null; then
        codesign --force --deep --identifier uz.yangi-klaviyatura --sign "$SIGN_IDENTITY" "$APP"
    fi
else
    echo "Signing app bundle with ad-hoc signature..."
    codesign --force --deep --identifier uz.yangi-klaviyatura --sign - "$APP"
    echo "Tip: Create a self-signed Code Signing certificate named \"Yangi Klaviyatura Local\" in Keychain Access (Certificate Assistant -> Create a Certificate) so macOS preserves Accessibility permission across rebuilds."
fi

codesign --verify --deep --strict "$APP"

# 5. Self-test the signed app bundle
result="$("$BIN_DST" --selftest "G'isht o'zbekcha ")"
if [[ "$result" != *"model: yuklangan"* || "$result" != *"Ğişt özbekça"* ]]; then
    echo "Desktop selftest failed: $result" >&2
    exit 1
fi
echo "Selftest passed: model loaded and conversion verified."

# 6. Single LaunchAgent hygiene (preserve existing NSUserDefaults / settings.txt, never reset TCC)
if [ "${YANGI_SKIP_LAUNCHCTL:-0}" != "1" ] && [ -f "$SYSTEM_PLIST" ]; then
    launchctl bootout "gui/$UID_NUM" "$SYSTEM_PLIST" 2>/dev/null || launchctl unload "$SYSTEM_PLIST" 2>/dev/null || true
    if [ -w "$(dirname "$SYSTEM_PLIST")" ]; then
        rm -f "$SYSTEM_PLIST"
        echo "Removed conflicting system-wide LaunchAgent at $SYSTEM_PLIST."
    else
        echo "Warning: system-wide LaunchAgent exists at $SYSTEM_PLIST (unloaded for this session, but will reload on next login)." >&2
        echo "Remove it permanently to avoid duplicate instances:" >&2
        echo "  sudo launchctl bootout gui/$UID_NUM $SYSTEM_PLIST 2>/dev/null || true && sudo rm -f $SYSTEM_PLIST" >&2
    fi
fi

if [ "${YANGI_SKIP_LAUNCHCTL:-0}" != "1" ]; then
    if [ -f "$OLD_USER_PLIST" ]; then
        launchctl bootout "gui/$UID_NUM" "$OLD_USER_PLIST" 2>/dev/null || launchctl unload "$OLD_USER_PLIST" 2>/dev/null || true
        rm -f "$OLD_USER_PLIST"
    fi
    if [ -f "$USER_PLIST" ]; then
        launchctl bootout "gui/$UID_NUM" "$USER_PLIST" 2>/dev/null || launchctl unload "$USER_PLIST" 2>/dev/null || true
    fi
else
    rm -f "$OLD_USER_PLIST"
fi

cat > "$USER_PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>uz.yangi-klaviyatura.user</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BIN_DST</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict><key>SuccessfulExit</key><false/></dict>
    <key>StandardOutPath</key>
    <string>$LOG_DIR/daemon.log</string>
    <key>StandardErrorPath</key>
    <string>$LOG_DIR/daemon.err</string>
</dict>
</plist>
EOF

if [ "${YANGI_SKIP_LAUNCHCTL:-0}" != "1" ]; then
    launchctl bootstrap "gui/$UID_NUM" "$USER_PLIST" 2>/dev/null || launchctl load -w "$USER_PLIST"
fi

echo ""
echo "Installed Yangi O'zbek Klaviaturasi ($VERSION) to:"
echo "  $APP"
echo "LaunchAgent:"
echo "  $USER_PLIST"
echo "Next step (first install only): grant Accessibility permission in:"
echo "  System Settings -> Privacy & Security -> Accessibility -> add:"
echo "  $APP"
echo "Toggle on/off anytime with: Ctrl+Option+Y (switch script: Ctrl+Option+L)"
