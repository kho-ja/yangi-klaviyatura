#!/usr/bin/env bash
# Universal one-line installer for Linux & macOS:
#   curl -fsSL https://raw.githubusercontent.com/kho-ja/yangi-klaviyatura/main/scripts/get.sh | bash
set -euo pipefail

REPO="kho-ja/yangi-klaviyatura"
OS="$(uname -s)"
ARCH="$(uname -m)"

TAG="$(curl -fsSL "https://api.github.com/repos/${REPO}/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
if [ -z "$TAG" ]; then
    echo "Could not determine latest release tag from GitHub." >&2
    exit 1
fi
VERSION="${TAG#v}"
BASE_URL="https://github.com/${REPO}/releases/download/${TAG}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

case "$OS" in
    Darwin)
        case "$ARCH" in
            arm64|aarch64) ;;
            *)
                echo "Prebuilt macOS packages are currently Apple Silicon (arm64) only (detected: $ARCH)." >&2
                echo "Build from source with: git clone https://github.com/${REPO} && bash yangi-klaviyatura/scripts/install-macos.sh" >&2
                exit 1
                ;;
        esac
        PKG="Yangi-Ozbek-Klaviaturasi-${VERSION}-macos-aarch64.pkg"
        echo "Downloading ${PKG}..."
        curl -fSL "${BASE_URL}/${PKG}" -o "${TMP_DIR}/${PKG}"
        echo "Installing ${PKG} (sudo password required)..."
        sudo installer -pkg "${TMP_DIR}/${PKG}" -target /
        echo ""
        echo "Installed Yangi O'zbek Klaviaturasi ${TAG}!"
        echo "When the Accessibility dialog appears, click 'Open System Settings' and enable it."
        echo "Toggle on/off anytime with: Ctrl+Option+Y (switch script: Ctrl+Option+L)"
        ;;
    Linux)
        if [ "$ARCH" != "x86_64" ]; then
            echo "Prebuilt Linux binaries are currently x86_64 only (detected: $ARCH)." >&2
            echo "Build from source with: git clone https://github.com/${REPO} && bash yangi-klaviyatura/scripts/install-linux.sh" >&2
            exit 1
        fi
        if command -v apt-get >/dev/null 2>&1 && command -v dpkg >/dev/null 2>&1; then
            DEB="yangi-klaviyatura_${VERSION}_amd64.deb"
            echo "Downloading ${DEB}..."
            curl -fSL "${BASE_URL}/${DEB}" -o "${TMP_DIR}/${DEB}"
            echo "Installing ${DEB}..."
            sudo apt-get install -y "${TMP_DIR}/${DEB}" || sudo dpkg -i "${TMP_DIR}/${DEB}"
        else
            TAR="yangi-klaviyatura-${VERSION}-linux-x86_64.tar.gz"
            echo "Downloading ${TAR}..."
            curl -fSL "${BASE_URL}/${TAR}" -o "${TMP_DIR}/${TAR}"
            tar -xzf "${TMP_DIR}/${TAR}" -C "${TMP_DIR}"
            bash "${TMP_DIR}/yangi-klaviyatura-${VERSION}-linux-x86_64/install-linux.sh"
        fi
        echo ""
        echo "Installed Yangi O'zbek Klaviaturasi ${TAG}!"
        echo "Toggle on/off anytime with: Ctrl+Alt+Y (switch script: Ctrl+Alt+L)"
        echo "NOTE: If you were just added to the 'input' group, log out and log back in once so it takes effect."
        ;;
    *)
        echo "Unsupported OS: $OS. See https://github.com/${REPO}/releases/latest" >&2
        exit 1
        ;;
esac
