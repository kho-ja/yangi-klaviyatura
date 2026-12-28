#!/usr/bin/env bash
set -euo pipefail

TARGET_USER="${SUDO_USER:-$(id -un)}"
if [ "${EUID:-$(id -u)}" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
    UID_NUM="$(id -u "$TARGET_USER")"
    USER_HOME="$(dscl . -read "/Users/$TARGET_USER" NFSHomeDirectory 2>/dev/null | awk '{print $2}' || true)"
    USER_HOME="${USER_HOME:-$HOME}"
else
    UID_NUM="$(id -u)"
    USER_HOME="$HOME"
fi

USER_PLISTS=(
    "$USER_HOME/Library/LaunchAgents/uz.yangi-klaviyatura.user.plist"
    "$USER_HOME/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
)
SYSTEM_PLIST="/Library/LaunchAgents/uz.yangi-klaviyatura.plist"
USER_APP="$USER_HOME/Applications/Yangi O'zbek Klaviaturasi.app"
SYSTEM_APP="/Applications/Yangi O'zbek Klaviaturasi.app"
APP_SUPPORT="$USER_HOME/Library/Application Support/YangiKlaviyatura"
LOG_DIR="$USER_HOME/Library/Logs/YangiKlaviyatura"

NEEDS_SUDO=()

# 1. Stop and remove per-user LaunchAgents (current + legacy)
for plist in "${USER_PLISTS[@]}"; do
    if [ -f "$plist" ]; then
        launchctl bootout "gui/$UID_NUM" "$plist" 2>/dev/null || launchctl unload "$plist" 2>/dev/null || true
        rm -f "$plist"
    fi
done

# 2. Stop and remove system-wide LaunchAgent (.pkg installs)
if [ -f "$SYSTEM_PLIST" ]; then
    launchctl bootout "gui/$UID_NUM" "$SYSTEM_PLIST" 2>/dev/null || launchctl unload "$SYSTEM_PLIST" 2>/dev/null || true
    if [ "${EUID:-$(id -u)}" -eq 0 ] || [ -w "$(dirname "$SYSTEM_PLIST")" ]; then
        rm -f "$SYSTEM_PLIST"
    else
        NEEDS_SUDO+=("sudo launchctl bootout gui/$UID_NUM \"$SYSTEM_PLIST\" 2>/dev/null || true; sudo rm -f \"$SYSTEM_PLIST\"")
    fi
fi

# 3. Stop any running daemon process
pkill -x yangi-klaviyatura-macos 2>/dev/null || true
pkill -f "Yangi O'zbek Klaviaturasi.app/Contents/MacOS/yangi-klaviyatura-macos" 2>/dev/null || true

# 4. Remove .app bundles (user and system)
if [ -d "$USER_APP" ]; then
    rm -rf "$USER_APP"
fi

if [ -d "$SYSTEM_APP" ]; then
    if [ "${EUID:-$(id -u)}" -eq 0 ] || { [ -w "$SYSTEM_APP" ] && [ -w "$(dirname "$SYSTEM_APP")" ]; }; then
        rm -rf "$SYSTEM_APP"
    else
        NEEDS_SUDO+=("sudo rm -rf \"$SYSTEM_APP\"")
    fi
fi

# 5. Remove Application Support, Logs, and NSUserDefaults preferences
rm -rf "$APP_SUPPORT" "$LOG_DIR"
if [ "${EUID:-$(id -u)}" -eq 0 ] && [ -n "${SUDO_USER:-}" ] && [ "$SUDO_USER" != "root" ]; then
    sudo -u "$TARGET_USER" defaults delete uz.yangi-klaviyatura 2>/dev/null || true
else
    defaults delete uz.yangi-klaviyatura 2>/dev/null || true
fi

if [ "${#NEEDS_SUDO[@]}" -gt 0 ]; then
    echo ""
    echo "Note: Some system-wide files require administrator privileges to remove."
    echo "Re-run with: sudo bash scripts/uninstall-macos.sh"
    echo "Or remove them manually:"
    for cmd in "${NEEDS_SUDO[@]}"; do
        echo "  $cmd"
    done
    echo ""
fi

echo "Uninstalled Yangi O'zbek Klaviaturasi (macOS)."
