#!/usr/bin/env bash
set -euo pipefail

# Stop systemd user service and any running daemon instance
systemctl --user disable --now yangi-klaviyatura.service 2>/dev/null || true
pkill -x yangi-klaviyatura-linux 2>/dev/null || true

rm -f "$HOME/.config/systemd/user/yangi-klaviyatura.service"
systemctl --user daemon-reload 2>/dev/null || true

# Remove autostart, desktop entry, config, data/assets, and binary
rm -f "$HOME/.config/autostart/yangi-klaviyatura.desktop"
rm -f "$HOME/.local/share/applications/yangi-klaviyatura.desktop"
rm -f "$HOME/.local/share/icons/hicolor/scalable/apps/yangi-klaviyatura.svg"
rm -f "$HOME/.local/share/pixmaps/yangi-klaviyatura.png"
rm -rf "$HOME/.config/yangi-klaviyatura"
rm -rf "$HOME/.local/share/yangi-klaviyatura"
rm -f "$HOME/.local/bin/yangi-klaviyatura-linux"

if [ -f /etc/udev/rules.d/99-yangi-klaviyatura.rules ]; then
    sudo rm -f /etc/udev/rules.d/99-yangi-klaviyatura.rules
    sudo udevadm control --reload-rules || true
fi

echo "Uninstalled Yangi O'zbek Klaviaturasi (Linux)."
