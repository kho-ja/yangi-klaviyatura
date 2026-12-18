#!/usr/bin/env bash
set -euo pipefail

APP_DIR="$HOME/Library/Application Support/YangiKlaviyatura"
PLIST="$HOME/Library/LaunchAgents/uz.yangi-klaviyatura.plist"

if [ -f "$PLIST" ]; then
    launchctl unload "$PLIST" 2>/dev/null || true
    rm -f "$PLIST"
fi

rm -rf "$APP_DIR"
echo "Uninstalled Yangi O'zbek Klaviaturasi (macOS)."
