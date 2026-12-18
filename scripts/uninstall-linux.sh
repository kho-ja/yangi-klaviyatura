#!/usr/bin/env bash
set -euo pipefail

systemctl --user disable --now yangi-klaviyatura.service 2>/dev/null || true
rm -f "$HOME/.config/systemd/user/yangi-klaviyatura.service"
systemctl --user daemon-reload 2>/dev/null || true

rm -f "$HOME/.local/bin/yangi-klaviyatura-linux"
rm -rf "$HOME/.local/share/yangi-klaviyatura"

if [ -f /etc/udev/rules.d/99-yangi-klaviyatura.rules ]; then
    sudo rm -f /etc/udev/rules.d/99-yangi-klaviyatura.rules
    sudo udevadm control --reload-rules || true
fi

echo "Uninstalled Yangi O'zbek Klaviaturasi (Linux)."
