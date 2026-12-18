#!/usr/bin/env bash
set -euo pipefail

APP_DIR="$HOME/Library/Application Support/YangiKlaviyatura"
BIN_PATH="$APP_DIR/yangi-klaviyatura-macos"
DATA_DST="$APP_DIR/data"
PLIST="$HOME/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

DATA_URL="${YANGI_DATA_URL:-https://github.com/kho-ja/yangi-klaviyatura/releases/download/v0.2.0/yangi-klaviyatura-data-0.2.0.tar.gz}"

mkdir -p "$APP_DIR" "$HOME/Library/LaunchAgents"

if [ -f "$SCRIPT_DIR/yangi-klaviyatura-macos" ]; then
    cp "$SCRIPT_DIR/yangi-klaviyatura-macos" "$BIN_PATH"
else
    echo "Building yangi-klaviyatura-macos (release)..."
    cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-macos
    cp "$REPO_ROOT/target/release/yangi-klaviyatura-macos" "$BIN_PATH"
fi
chmod +x "$BIN_PATH"

mkdir -p "$DATA_DST"
if [ -f "$SCRIPT_DIR/data/model.bin" ]; then
    cp -f "$SCRIPT_DIR/data/"* "$DATA_DST/"
    echo "Copied model + lexicon to $DATA_DST"
elif [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    cp -f "$REPO_ROOT/target/release/data/"* "$DATA_DST/"
    echo "Copied model + lexicon to $DATA_DST"
elif [ ! -f "$DATA_DST/model.bin" ]; then
    echo "Downloading model + lexicon data bundle..."
    tmp_tar="$(mktemp)"
    if curl -fSL "$DATA_URL" -o "$tmp_tar"; then
        tar -xzf "$tmp_tar" -C "$DATA_DST"
        echo "Installed model + lexicon to $DATA_DST"
    else
        echo "Warning: could not download data bundle; daemon will run with exact rules only."
    fi
    rm -f "$tmp_tar"
fi

cat > "$PLIST" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>uz.yangi-klaviyatura</string>
    <key>ProgramArguments</key>
    <array>
        <string>$BIN_PATH</string>
        <string>--data</string>
        <string>$DATA_DST</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>$APP_DIR/daemon.log</string>
    <key>StandardErrorPath</key>
    <string>$APP_DIR/daemon.err</string>
</dict>
</plist>
EOF

launchctl unload "$PLIST" 2>/dev/null || true
launchctl load -w "$PLIST"

echo ""
echo "Installed Yangi O'zbek Klaviaturasi for macOS."
echo "Next step: grant Accessibility permission in:"
echo "  System Settings -> Privacy & Security -> Accessibility -> add:"
echo "  $BIN_PATH"
echo "Toggle on/off anytime with: Ctrl+Option+Y"
