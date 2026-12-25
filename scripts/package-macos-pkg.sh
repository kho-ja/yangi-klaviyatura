#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-0.3.1}"
ARCH="${2:-aarch64}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
BIN="$REPO_ROOT/target/release/yangi-klaviyatura-macos"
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

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

PAYLOAD="$WORK/payload"
SCRIPTS="$WORK/scripts"
APP="$PAYLOAD/Applications/Yangi O'zbek Klaviaturasi.app"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources/data" "$PAYLOAD/Library/LaunchAgents" "$SCRIPTS" "$OUT_DIR"

cp "$BIN" "$APP/Contents/MacOS/yangi-klaviyatura-macos"
chmod +x "$APP/Contents/MacOS/yangi-klaviyatura-macos"
DEST="$APP/Contents/Resources/data"
cd "$REPO_ROOT"
for name in lexicon.bin english_reject.txt uz_UZ.aff; do
    cp "$DATA_DIR/$name" "$DEST/"
done
cargo run --locked --release -p yangi-klaviyatura-engine --bin build_mapped -- "$DATA_DIR/model.bin" "$DEST/model.ykmm"
cargo run --locked --release -p yangi-klaviyatura-engine --bin build_suggestions -- "$DEST"
result="$("$APP/Contents/MacOS/yangi-klaviyatura-macos" --selftest "G'isht o'zbekcha ")"
[[ "$result" == *"model: yuklangan"* && "$result" == *"Ğişt özbekça"* ]] || {
    echo "Desktop selftest failed: $result" >&2
    exit 1
}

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

cat > "$PAYLOAD/Library/LaunchAgents/uz.yangi-klaviyatura.plist" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>uz.yangi-klaviyatura</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Applications/Yangi O'zbek Klaviaturasi.app/Contents/MacOS/yangi-klaviyatura-macos</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict><key>SuccessfulExit</key><false/></dict>
    <key>StandardOutPath</key>
    <string>/tmp/yangi-klaviyatura.log</string>
    <key>StandardErrorPath</key>
    <string>/tmp/yangi-klaviyatura.err</string>
</dict>
</plist>
EOF

cat > "$SCRIPTS/postinstall" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail

CONSOLE_USER="$(stat -f%Su /dev/console || true)"
if [ -n "$CONSOLE_USER" ] && [ "$CONSOLE_USER" != "root" ]; then
    UID_NUM="$(id -u "$CONSOLE_USER")"
    # Remove any old per-user plist from earlier script installs so there is no duplicate instance.
    USER_HOME="$(dscl . -read "/Users/$CONSOLE_USER" NFSHomeDirectory | awk '{print $2}')"
    OLD_PLIST="$USER_HOME/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
    if [ -f "$OLD_PLIST" ]; then
        launchctl bootout "gui/$UID_NUM" "$OLD_PLIST" 2>/dev/null || true
        rm -f "$OLD_PLIST"
    fi
    launchctl bootout "gui/$UID_NUM" /Library/LaunchAgents/uz.yangi-klaviyatura.plist 2>/dev/null || true
    launchctl bootstrap "gui/$UID_NUM" /Library/LaunchAgents/uz.yangi-klaviyatura.plist 2>/dev/null || true
fi
exit 0
EOF
chmod +x "$SCRIPTS/postinstall"

COMP_PKG="$WORK/component.pkg"
FINAL_PKG="$OUT_DIR/Yangi-Ozbek-Klaviaturasi-${VERSION}-macos-${ARCH}.pkg"

pkgbuild \
    --root "$PAYLOAD" \
    --scripts "$SCRIPTS" \
    --identifier "uz.yangi-klaviyatura" \
    --version "$VERSION" \
    --install-location "/" \
    "$COMP_PKG"

productbuild \
    --package "$COMP_PKG" \
    "$FINAL_PKG"

(cd "$OUT_DIR" && shasum -a 256 "$(basename "$FINAL_PKG")" > "$(basename "$FINAL_PKG").sha256.txt")
echo "Built macOS installer: $FINAL_PKG"
