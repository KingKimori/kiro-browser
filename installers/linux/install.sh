#!/usr/bin/env bash
# Kiro Web Browser v1.2 — Universal Linux & Steam Deck Installer
# Matches installers/Installer-Preview.html (auto distro + CPU detection, native folder picker)
set -euo pipefail

VERSION="1.2"
APP_TITLE="Kiro Web Browser v${VERSION}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DEFAULT_DIR="${HOME}/.local/bin"
DESKTOP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"

# Detect GUI dialog helper (follows native desktop theme: KDE Breeze, Yaru, Adwaita, etc.)
UI_MODE="cli"
if [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
  if command -v kdialog >/dev/null 2>&1; then
    UI_MODE="kdialog"
  elif command -v zenity >/dev/null 2>&1; then
    UI_MODE="zenity"
  fi
fi

# Detect CPU architecture
RAW_ARCH="$(uname -m)"
case "$RAW_ARCH" in
  x86_64|amd64)
    BIN_NAME="kiro-linux-x64"
    ARCH_LABEL="x86_64"
    ;;
  aarch64|arm64)
    BIN_NAME="kiro-linux-arm64"
    ARCH_LABEL="aarch64"
    ;;
  *)
    echo "Unsupported CPU architecture: $RAW_ARCH" >&2
    exit 1
    ;;
esac

# Detect Linux distribution / package manager
PM="unknown"
DISTRO_NAME="Linux"
if [[ -f /etc/os-release ]]; then
  # shellcheck disable=SC1091
  source /etc/os-release
  DISTRO_NAME="${PRETTY_NAME:-${NAME:-Linux}}"
fi

if command -v pacman >/dev/null 2>&1; then
  PM="pacman"
elif command -v apt-get >/dev/null 2>&1; then
  PM="apt"
elif command -v dnf >/dev/null 2>&1; then
  PM="dnf"
elif command -v zypper >/dev/null 2>&1; then
  PM="zypper"
fi

# Helper: choose install directory (Default ~/.local/bin vs Custom via File Manager)
choose_install_dir() {
  local choice=""
  if [[ "$UI_MODE" == "kdialog" ]]; then
    choice="$(kdialog --title "$APP_TITLE Installer" \
      --radiolist "Detected ${DISTRO_NAME} (${ARCH_LABEL})\n\nWhere would you like to install Kiro Web Browser?\n• Pure Rust Speed · Ad & Tracker Shield · Split Screen · Smart Efficiency" \
      default "Default — ~/.local/bin (Recommended location)" on \
      custom "Custom — Choose your own folder, SD card, or external drive" off 2>/dev/null || true)"
    if [[ -z "$choice" ]]; then exit 0; fi
    if [[ "$choice" == "custom" ]]; then
      INSTALL_DIR="$(kdialog --title "Select Install Folder" --getexistingdirectory "$HOME" 2>/dev/null || true)"
      if [[ -z "$INSTALL_DIR" ]]; then exit 0; fi
    else
      INSTALL_DIR="$DEFAULT_DIR"
    fi
  elif [[ "$UI_MODE" == "zenity" ]]; then
    choice="$(zenity --list --radiolist \
      --title="$APP_TITLE Installer" \
      --text="Detected ${DISTRO_NAME} (${ARCH_LABEL})\nWhere would you like to install Kiro Web Browser?" \
      --column="Pick" --column="Mode" --column="Location" \
      TRUE "default" "~/.local/bin (Recommended location)" \
      FALSE "custom" "Choose your own folder, SD card, or external drive" \
      --hide-column=2 --width=540 --height=280 2>/dev/null || true)"
    if [[ -z "$choice" ]]; then exit 0; fi
    if [[ "$choice" == "custom" ]]; then
      INSTALL_DIR="$(zenity --file-selection --directory --title="Select Install Folder" 2>/dev/null || true)"
      if [[ -z "$INSTALL_DIR" ]]; then exit 0; fi
    else
      INSTALL_DIR="$DEFAULT_DIR"
    fi
  else
    echo "========================================"
    echo "  ${APP_TITLE} Installer"
    echo "  Detected: ${DISTRO_NAME} (${ARCH_LABEL})"
    echo "========================================"
    echo "1) Default — ~/.local/bin (Recommended location)"
    echo "2) Custom  — Enter a folder, SD card, or external drive path"
    read -rp "Choose [1/2]: " choice
    if [[ "$choice" == "2" ]]; then
      read -rp "Enter custom install path: " INSTALL_DIR
      INSTALL_DIR="${INSTALL_DIR/#\~/$HOME}"
    else
      INSTALL_DIR="$DEFAULT_DIR"
    fi
  fi
}

install_dependencies() {
  echo "[deps] Checking system libraries for ${DISTRO_NAME} (${PM})..."
  local sudo_cmd=""
  if [[ "$EUID" -ne 0 ]]; then
    if command -v pkexec >/dev/null 2>&1 && [[ "$UI_MODE" != "cli" ]]; then
      sudo_cmd="pkexec"
    elif command -v sudo >/dev/null 2>&1; then
      sudo_cmd="sudo"
    fi
  fi

  case "$PM" in
    pacman)
      $sudo_cmd pacman -S --needed --noconfirm webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg curl tar ca-certificates || true
      ;;
    apt)
      $sudo_cmd apt-get update && $sudo_cmd apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2 curl tar ca-certificates || true
      ;;
    dnf)
      $sudo_cmd dnf install -y webkit2gtk4.1 gtk3 libayatana-appindicator-gtk3 librsvg2 curl tar ca-certificates || true
      ;;
    zypper)
      $sudo_cmd zypper --non-interactive install libwebkit2gtk-4_1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg-2-2 curl tar ca-certificates || true
      ;;
    *)
      echo "[deps] Unknown package manager — please ensure webkit2gtk-4.1, gtk3, libayatana-appindicator, and librsvg are installed."
      ;;
  esac
}

choose_install_dir
install_dependencies

SRC_BIN="${SCRIPT_DIR}/${BIN_NAME}"
if [[ ! -f "$SRC_BIN" ]]; then
  if [[ -f "${SCRIPT_DIR}/kiro" ]]; then
    SRC_BIN="${SCRIPT_DIR}/kiro"
  else
    echo "Error: Could not find ${BIN_NAME} next to install.sh." >&2
    exit 1
  fi
fi

mkdir -p "$INSTALL_DIR" "$DESKTOP_DIR" "$ICON_DIR"

echo "[copy] Installing ${BIN_NAME} -> ${INSTALL_DIR}/kiro-bin"
cp -f "$SRC_BIN" "${INSTALL_DIR}/kiro-bin"
chmod +x "${INSTALL_DIR}/kiro-bin"

# Wrapper launcher handles Wayland / Steam Deck WebKitGTK stability and crash logging
cat > "${INSTALL_DIR}/kiro" <<EOF
#!/usr/bin/env bash
export WEBKIT_DISABLE_DMABUF_RENDERER=1
mkdir -p "\${HOME}/.kiro"
exec "${INSTALL_DIR}/kiro-bin" "\$@" 2>>"\${HOME}/.kiro/crash.log"
EOF
chmod +x "${INSTALL_DIR}/kiro"

# Icon & desktop menu entry
if [[ -f "${SCRIPT_DIR}/kiro.png" ]]; then
  cp -f "${SCRIPT_DIR}/kiro.png" "${ICON_DIR}/kiro.png"
fi

cat > "${DESKTOP_DIR}/kiro-browser.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Kiro Web Browser
Comment=Pure Rust Web Browser with Ad & Tracker Shield, Split Screen & Smart Efficiency
Exec="${INSTALL_DIR}/kiro" %u
Icon=kiro
Terminal=false
Categories=Network;WebBrowser;
MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;
StartupWMClass=kiro
EOF

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$DESKTOP_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f "${HOME}/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

# Verify shared libraries
if command -v ldd >/dev/null 2>&1; then
  MISSING="$(ldd "${INSTALL_DIR}/kiro-bin" | grep "not found" || true)"
  if [[ -n "$MISSING" ]]; then
    echo "[warn] Missing shared libraries detected:"
    echo "$MISSING"
  fi
fi

SUMMARY="Kiro Web Browser v${VERSION} installed!\n\n• Distro: ${DISTRO_NAME}\n• Binary: ${BIN_NAME}\n• Location: ${INSTALL_DIR}/kiro\n• Bookmarks, history & profiles preserved in ~/.kiro"

if [[ "$UI_MODE" == "kdialog" ]]; then
  kdialog --title "$APP_TITLE" --msgbox "$SUMMARY" 2>/dev/null || true
elif [[ "$UI_MODE" == "zenity" ]]; then
  zenity --info --title="$APP_TITLE" --text="$SUMMARY" --width=420 2>/dev/null || true
else
  echo ""
  echo -e "$SUMMARY"
fi
