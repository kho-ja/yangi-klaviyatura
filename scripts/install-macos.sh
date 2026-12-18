#!/usr/bin/env bash
set -euo pipefail

APP_DIR="$HOME/Library/Application Support/YangiKlaviyatura"
BIN_PATH="$APP_DIR/yangi-klaviyatura-macos"
DATA_DST="$APP_DIR/data"
PLIST="$HOME/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

echo "Building yangi-klaviyatura-macos (release)..."
cargo build --release --manifest-path "$REPO_ROOT/Cargo.toml" -p yangi-klaviyatura-macos

mkdir -p "$APP_DIR" "$HOME/Library/LaunchAgents"
cp "$REPO_ROOT/target/release/yangi-klaviyatura-macos" "$BIN_PATH"
chmod +x "$BIN_PATH"

if [ -d "$REPO_ROOT/target/release/data" ] && [ -f "$REPO_ROOT/target/release/data/model.bin" ]; then
    mkdir -p "$DATA_DST"
    cp -f "$REPO_ROOT/target/release/data/"* "$DATA_DST/"
    echo "Copied model + lexicon to $DATA_DST"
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
