#!/usr/bin/env bash
set -euo pipefail

# Kiro Web Browser v1.1.0 — Universal Linux Installer (x86_64 + ARM64)
# Supports: Arch / CachyOS / Manjaro (pacman), Debian / Ubuntu (apt), Fedora (dnf)

VERSION="1.1.0"
APP_NAME="Kiro Web Browser"
INSTALL_DIR="${HOME}/.local/bin"
DESKTOP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
REPO="${KIRO_REPO:-KingKimori/kiro-browser}"

echo "========================================"
echo "  ${APP_NAME} v${VERSION} Installer"
echo "========================================"
echo "  • Pure Rust & ultra-lightweight"
echo "  • Native Split Screen & fluid animations"
echo "  • KeePassXC / Secret Service / Custom CLI autofill"
echo "  • Smart CPU / RAM / Battery tab sleeping"
echo "  • Zero telemetry — local data stays in ~/.kiro"
echo "========================================"
echo ""

# 1. Detect distro / package manager
if command -v pacman >/dev/null 2>&1; then
  PKG_MGR="pacman"
  DISTRO="Arch / CachyOS"
elif command -v apt-get >/dev/null 2>&1; then
  PKG_MGR="apt"
  DISTRO="Debian / Ubuntu"
elif command -v dnf >/dev/null 2>&1; then
  PKG_MGR="dnf"
  DISTRO="Fedora"
else
  PKG_MGR="unknown"
  DISTRO="Generic Linux"
fi

echo "Detected system: ${DISTRO}"
echo ""
echo "Where would you like to install ${APP_NAME}?"
echo "  1) Default — ${INSTALL_DIR}/kiro (recommended internal SSD location)"
echo "  2) Custom  — choose your own folder or drive"
echo ""

# 2. Default vs Custom install location
read -r -p "Choose [1/2] (Enter for Default): " INSTALL_CHOICE || true
if [ "${INSTALL_CHOICE:-1}" = "2" ]; then
  read -r -p "Enter custom install directory: " CUSTOM_DIR || true
  if [ -n "${CUSTOM_DIR:-}" ]; then
    INSTALL_DIR="${CUSTOM_DIR/#\~/$HOME}"
  fi
fi
echo "Installing to: ${INSTALL_DIR}/kiro"
echo ""

# 3. Install required WebKitGTK 4.1 runtime dependencies
echo "Installing required WebKitGTK runtime dependencies..."
case "${PKG_MGR}" in
  pacman)
    sudo pacman -S --needed --noconfirm webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg
    ;;
  apt)
    sudo apt-get update
    sudo apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2 curl tar
    ;;
  dnf)
    sudo dnf install -y webkit2gtk4.1 gtk3 libayatana-appindicator-gtk3 librsvg2 curl tar
    ;;
  *)
    echo "Warning: Could not auto-detect pacman, apt, or dnf."
    echo "Make sure WebKitGTK 4.1 and GTK 3 are installed manually."
    ;;
esac

# 4. Detect CPU architecture & install matching Kiro binary and icon
ARCH="$(uname -m)"
case "${ARCH}" in
  aarch64|arm64)
    BIN_NAME="kiro-linux-arm64"
    ARCH_LABEL="ARM64 (aarch64)"
    ;;
  x86_64|amd64)
    BIN_NAME="kiro-linux-x64"
    ARCH_LABEL="x86_64 (64-bit)"
    ;;
  *)
    echo "Unsupported CPU architecture: ${ARCH} (Kiro supports x86_64 and ARM64)."
    exit 1
    ;;
esac
echo "Detected CPU architecture: ${ARCH_LABEL}"

mkdir -p "${INSTALL_DIR}" "${DESKTOP_DIR}" "${ICON_DIR}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

if [ -f "${SCRIPT_DIR}/${BIN_NAME}" ]; then
  cp "${SCRIPT_DIR}/${BIN_NAME}" "${INSTALL_DIR}/kiro"
  if [ -f "${SCRIPT_DIR}/kiro.png" ]; then
    cp "${SCRIPT_DIR}/kiro.png" "${ICON_DIR}/kiro-browser.png"
  fi
elif [ -f "${SCRIPT_DIR}/kiro" ]; then
  cp "${SCRIPT_DIR}/kiro" "${INSTALL_DIR}/kiro"
  if [ -f "${SCRIPT_DIR}/kiro.png" ]; then
    cp "${SCRIPT_DIR}/kiro.png" "${ICON_DIR}/kiro-browser.png"
  fi
else
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "${TMP_DIR}"' EXIT
  URL="https://github.com/${REPO}/releases/latest/download/Kiro-Web-Browser-v${VERSION}-Linux.tar.gz"
  echo "Downloading ${URL} ..."
  curl -fL "${URL}" -o "${TMP_DIR}/kiro.tar.gz"
  tar -xzf "${TMP_DIR}/kiro.tar.gz" -C "${TMP_DIR}"
  cp "${TMP_DIR}/${BIN_NAME}" "${INSTALL_DIR}/kiro"
  if [ -f "${TMP_DIR}/kiro.png" ]; then
    cp "${TMP_DIR}/kiro.png" "${ICON_DIR}/kiro-browser.png"
  fi
fi
chmod +x "${INSTALL_DIR}/kiro"

# 5. Create desktop launcher entry with Kiro's exact icon
cat > "${DESKTOP_DIR}/kiro-browser.desktop" << EOF
[Desktop Entry]
Name=Kiro Web Browser
GenericName=Web Browser
Comment=Pure Rust, private, ultra-fast desktop browser
Exec=${INSTALL_DIR}/kiro %U
Icon=kiro-browser
Terminal=false
Type=Application
Categories=Network;WebBrowser;
MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;
StartupWMClass=kiro
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${DESKTOP_DIR}" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

echo ""
echo "Kiro Web Browser v${VERSION} installed!"
echo "Launch it from your application menu or run: ${INSTALL_DIR}/kiro"
