#!/usr/bin/env bash
# Kiro Web Browser v1.2 — Smart Universal Linux & Steam Deck Installer
# Auto-detects CPU architecture (x86_64 / aarch64) and distro/package manager
# (Arch/CachyOS/SteamOS, Debian/Ubuntu, Fedora, openSUSE).
# Renders a Kiro Gold dark GTK3 wizard matching Installer-Preview.html when
# Python 3 + PyGObject (GTK 3) are available, with fallback to kdialog / zenity / CLI.
set -euo pipefail

VERSION="1.2"
APP_TITLE="Kiro Web Browser v${VERSION}"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DEFAULT_DIR="${HOME}/.local/bin"
DESKTOP_DIR="${HOME}/.local/share/applications"
ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
ICON_PATH="${SCRIPT_DIR}/kiro.png"

# --- Detect CPU architecture ---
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
    echo "Error: Unsupported CPU architecture: $RAW_ARCH" >&2
    exit 1
    ;;
esac

# --- Detect Linux distribution & package manager ---
PM="unknown"
DISTRO_ID=""
DISTRO_LIKE=""
DISTRO_NAME="Linux"
if [[ -f /etc/os-release ]]; then
  # shellcheck disable=SC1091
  source /etc/os-release
  DISTRO_NAME="${PRETTY_NAME:-${NAME:-Linux}}"
  DISTRO_ID="${ID:-}"
  DISTRO_LIKE="${ID_LIKE:-}"
fi

if [[ "$DISTRO_ID" == "steamos" || "$DISTRO_ID" == "arch" || "$DISTRO_ID" == "cachyos" || "$DISTRO_ID" == "endeavouros" || "$DISTRO_ID" == "manjaro" || "$DISTRO_LIKE" == *arch* ]]; then
  PM="pacman"
elif [[ "$DISTRO_ID" == "ubuntu" || "$DISTRO_ID" == "debian" || "$DISTRO_ID" == "linuxmint" || "$DISTRO_ID" == "pop" || "$DISTRO_LIKE" == *debian* || "$DISTRO_LIKE" == *ubuntu* ]]; then
  PM="apt"
elif [[ "$DISTRO_ID" == "fedora" || "$DISTRO_ID" == "nobara" || "$DISTRO_ID" == "bazzite" || "$DISTRO_LIKE" == *fedora* || "$DISTRO_LIKE" == *rhel* ]]; then
  PM="dnf"
elif [[ "$DISTRO_ID" == *opensuse* || "$DISTRO_ID" == *suse* || "$DISTRO_LIKE" == *suse* ]]; then
  PM="zypper"
elif command -v pacman >/dev/null 2>&1; then
  PM="pacman"
elif command -v apt-get >/dev/null 2>&1; then
  PM="apt"
elif command -v dnf >/dev/null 2>&1; then
  PM="dnf"
elif command -v zypper >/dev/null 2>&1; then
  PM="zypper"
fi

# --- Check for GTK3 + Python3 GUI support (Kiro Gold dark wizard) ---
HAS_GTK_GUI=0
if [[ "${1:-}" != "--cli" && -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]] && command -v python3 >/dev/null 2>&1; then
  if python3 -c "import gi; gi.require_version('Gtk','3.0'); from gi.repository import Gtk" >/dev/null 2>&1; then
    HAS_GTK_GUI=1
  fi
fi

# Export metadata for embedded GTK wizard
export KIRO_VERSION="$VERSION"
export KIRO_APP_TITLE="$APP_TITLE"
export KIRO_SCRIPT_DIR="$SCRIPT_DIR"
export KIRO_DEFAULT_DIR="$DEFAULT_DIR"
export KIRO_DESKTOP_DIR="$DESKTOP_DIR"
export KIRO_ICON_DIR="$ICON_DIR"
export KIRO_ICON_PATH="$ICON_PATH"
export KIRO_BIN_NAME="$BIN_NAME"
export KIRO_ARCH_LABEL="$ARCH_LABEL"
export KIRO_DISTRO_NAME="$DISTRO_NAME"
export KIRO_PM="$PM"

if [[ "$HAS_GTK_GUI" -eq 1 ]]; then
  exec python3 - << 'PYEOF'
import os
import shlex
import shutil
import subprocess
import threading
import gi

gi.require_version("Gtk", "3.0")
from gi.repository import Gdk, GdkPixbuf, GLib, Gtk

VERSION = os.environ["KIRO_VERSION"]
APP_TITLE = os.environ["KIRO_APP_TITLE"]
SCRIPT_DIR = os.environ["KIRO_SCRIPT_DIR"]
DEFAULT_DIR = os.environ["KIRO_DEFAULT_DIR"]
DESKTOP_DIR = os.environ["KIRO_DESKTOP_DIR"]
ICON_DIR = os.environ["KIRO_ICON_DIR"]
ICON_PATH = os.environ["KIRO_ICON_PATH"]
BIN_NAME = os.environ["KIRO_BIN_NAME"]
ARCH_LABEL = os.environ["KIRO_ARCH_LABEL"]
DISTRO_NAME = os.environ["KIRO_DISTRO_NAME"]
PM = os.environ["KIRO_PM"]

CSS = b"""
window, .main-bg {
    background-color: #171a23;
    color: #f4f5f8;
    font-family: sans-serif;
}
.title-gold {
    color: #F2CC66;
    font-weight: bold;
    font-size: 16px;
}
.muted {
    color: #9da4b5;
    font-size: 12px;
}
.chip {
    background-color: rgba(212, 175, 55, 0.16);
    border: 1px solid rgba(212, 175, 55, 0.52);
    border-radius: 12px;
    color: #F2CC66;
    font-size: 11px;
    font-weight: bold;
    padding: 3px 10px;
}
.opt-card {
    background-color: rgba(12, 14, 20, 0.58);
    border: 1px solid rgba(255, 255, 255, 0.14);
    border-radius: 8px;
    padding: 10px 12px;
}
.opt-card:checked, .opt-selected {
    background-color: rgba(212, 175, 55, 0.16);
    border: 1px solid #D4AF37;
    border-radius: 8px;
    padding: 10px 12px;
}
.feat-card {
    background-color: rgba(255, 255, 255, 0.045);
    border: 1px solid rgba(212, 175, 55, 0.24);
    border-radius: 8px;
    padding: 8px 10px;
}
.feat-title {
    color: #F2CC66;
    font-weight: bold;
    font-size: 12px;
}
.feat-desc {
    color: #cfd3de;
    font-size: 11px;
}
.path-entry {
    background-color: #10121a;
    color: #f4f5f8;
    border: 1px solid rgba(255, 255, 255, 0.22);
    border-radius: 6px;
    padding: 6px 8px;
}
.btn-browse {
    background-image: none;
    background-color: rgba(212, 175, 55, 0.14);
    color: #F2CC66;
    border: 1px solid rgba(212, 175, 55, 0.55);
    border-radius: 6px;
    font-weight: bold;
    padding: 6px 12px;
}
.btn-primary {
    background-image: none;
    background-color: #D4AF37;
    color: #111318;
    border: 1px solid #F2CC66;
    border-radius: 7px;
    font-weight: bold;
    padding: 7px 18px;
}
.btn-primary:hover {
    background-color: #F2CC66;
}
.btn-secondary {
    background-image: none;
    background-color: rgba(255, 255, 255, 0.08);
    color: #f4f5f8;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 7px;
    font-weight: bold;
    padding: 7px 16px;
}
.footer-bar {
    background-color: #13161f;
    border-top: 1px solid rgba(212, 175, 55, 0.22);
    padding: 10px 18px;
}
.log-view, .log-view text {
    background-color: #0d0f15;
    color: #cbd5e1;
    font-family: monospace;
    font-size: 11px;
}
progressbar trough {
    background-color: rgba(255, 255, 255, 0.12);
    border-radius: 6px;
    min-height: 10px;
}
progressbar progress {
    background-color: #D4AF37;
    border-radius: 6px;
    min-height: 10px;
}
.info-panel {
    background-color: rgba(12, 14, 20, 0.62);
    border: 1px solid rgba(212, 175, 55, 0.26);
    border-radius: 8px;
    padding: 12px 14px;
}
.ok-title {
    color: #34d399;
    font-weight: bold;
    font-size: 16px;
}
.err-title {
    color: #f87171;
    font-weight: bold;
    font-size: 16px;
}
"""

def pkg_command():
    if PM == "pacman":
        return ["pacman", "-S", "--needed", "--noconfirm",
                "webkit2gtk-4.1", "gtk3", "libayatana-appindicator", "librsvg",
                "curl", "tar", "ca-certificates"]
    if PM == "apt":
        return ["bash", "-c",
                "apt-get update && apt-get install -y "
                "libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 "
                "librsvg2-2 curl tar ca-certificates"]
    if PM == "dnf":
        return ["dnf", "install", "-y",
                "webkit2gtk4.1", "gtk3", "libayatana-appindicator-gtk3",
                "librsvg2", "curl", "tar", "ca-certificates"]
    if PM == "zypper":
        return ["zypper", "--non-interactive", "install",
                "libwebkit2gtk-4_1-0", "libgtk-3-0", "libayatana-appindicator3-1",
                "librsvg-2-2", "curl", "tar", "ca-certificates"]
    return None

class KiroInstaller(Gtk.Window):
    def __init__(self):
        super().__init__(title=f"{APP_TITLE} Installer")
        self.set_default_size(620, 470)
        self.set_resizable(False)
        self.set_position(Gtk.WindowPosition.CENTER)

        if os.path.isfile(ICON_PATH):
            try:
                self.set_icon_from_file(ICON_PATH)
            except Exception:
                pass

        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION
        )

        self.install_dir = DEFAULT_DIR
        self.use_custom = False
        self.installing = False
        self.finished = False

        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        self.add(outer)

        self.stack = Gtk.Stack()
        self.stack.set_transition_type(Gtk.StackTransitionType.CROSSFADE)
        self.stack.set_transition_duration(180)
        outer.pack_start(self.stack, True, True, 0)

        self._build_welcome_page()
        self._build_progress_page()
        self._build_done_page()

        # Footer
        footer = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        footer.get_style_context().add_class("footer-bar")
        self.btn_cancel = Gtk.Button(label="Cancel")
        self.btn_cancel.get_style_context().add_class("btn-secondary")
        self.btn_cancel.connect("clicked", lambda *_: Gtk.main_quit())
        footer.pack_end(self.btn_cancel, False, False, 0)

        self.btn_action = Gtk.Button(label="Install")
        self.btn_action.get_style_context().add_class("btn-primary")
        self.btn_action.connect("clicked", self.on_action_clicked)
        footer.pack_end(self.btn_action, False, False, 0)

        outer.pack_end(footer, False, False, 0)
        self.stack.set_visible_child_name("welcome")

    def _make_header(self, title_text, subtitle_text, title_class="title-gold"):
        hdr = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=14)
        if os.path.isfile(ICON_PATH):
            try:
                pb = GdkPixbuf.Pixbuf.new_from_file_at_scale(ICON_PATH, 50, 50, True)
                hdr.pack_start(Gtk.Image.new_from_pixbuf(pb), False, False, 0)
            except Exception:
                pass
        vbox = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=3)
        trow = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        t = Gtk.Label(label=title_text, xalign=0)
        t.get_style_context().add_class(title_class)
        trow.pack_start(t, False, False, 0)
        chip = Gtk.Label(label=f"{ARCH_LABEL} · {PM if PM != 'unknown' else 'generic'}")
        chip.get_style_context().add_class("chip")
        trow.pack_start(chip, False, False, 0)
        vbox.pack_start(trow, False, False, 0)

        sub = Gtk.Label(label=subtitle_text, xalign=0)
        sub.get_style_context().add_class("muted")
        vbox.pack_start(sub, False, False, 0)
        hdr.pack_start(vbox, True, True, 0)
        return hdr

    def _build_welcome_page(self):
        page = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        page.set_margin_top(20)
        page.set_margin_bottom(16)
        page.set_margin_start(22)
        page.set_margin_end(22)

        page.pack_start(
            self._make_header(APP_TITLE, f"Detected {DISTRO_NAME} ({ARCH_LABEL})"),
            False, False, 0
        )

        prompt = Gtk.Label(label="Where would you like to install Kiro Web Browser?", xalign=0)
        prompt.set_margin_top(4)
        page.pack_start(prompt, False, False, 0)

        self.radio_default = Gtk.RadioButton.new_with_label(
            None, "Default  —  ~/.local/bin (Recommended location)"
        )
        self.radio_default.set_active(True)
        self.radio_default.get_style_context().add_class("opt-selected")
        self.radio_default.connect("toggled", self.on_mode_toggled)
        page.pack_start(self.radio_default, False, False, 0)

        self.radio_custom = Gtk.RadioButton.new_with_label_from_widget(
            self.radio_default, "Custom  —  Choose your own folder, SD card, or external drive"
        )
        self.radio_custom.get_style_context().add_class("opt-card")
        page.pack_start(self.radio_custom, False, False, 0)

        self.custom_row = Gtk.Box(orientation=Gtk.Orientation.HORIZONTAL, spacing=8)
        self.path_entry = Gtk.Entry()
        self.path_entry.set_text(os.path.join(os.path.expanduser("~"), "Applications", "Kiro"))
        self.path_entry.get_style_context().add_class("path-entry")
        self.custom_row.pack_start(self.path_entry, True, True, 0)

        browse_btn = Gtk.Button(label="Browse…")
        browse_btn.get_style_context().add_class("btn-browse")
        browse_btn.connect("clicked", self.on_browse)
        self.custom_row.pack_start(browse_btn, False, False, 0)
        self.custom_row.set_no_show_all(True)
        self.custom_row.hide()
        page.pack_start(self.custom_row, False, False, 0)

        grid = Gtk.Grid(column_spacing=8, row_spacing=8, column_homogeneous=True)
        grid.set_margin_top(6)
        feats = [
            ("Pure Rust Speed", "Lightweight native WebKitGTK engine."),
            ("Ad & Tracker Shield", "Built-in blocker, zero extensions needed."),
            ("Split Screen & Previews", "Multitask cleanly in one window."),
            ("Smart Efficiency", "Tuned for Steam Deck, laptops & desktops."),
        ]
        for idx, (ft, fd) in enumerate(feats):
            card = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
            card.get_style_context().add_class("feat-card")
            lt = Gtk.Label(label=ft, xalign=0)
            lt.get_style_context().add_class("feat-title")
            ld = Gtk.Label(label=fd, xalign=0, wrap=True)
            ld.get_style_context().add_class("feat-desc")
            card.pack_start(lt, False, False, 0)
            card.pack_start(ld, False, False, 0)
            grid.attach(card, idx % 2, idx // 2, 1, 1)
        page.pack_start(grid, False, False, 0)

        self.stack.add_named(page, "welcome")

    def _build_progress_page(self):
        page = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=12)
        page.set_margin_top(20)
        page.set_margin_bottom(16)
        page.set_margin_start(22)
        page.set_margin_end(22)

        self.prog_status_lbl = Gtk.Label(label="Preparing installation…", xalign=0)
        self.prog_status_lbl.get_style_context().add_class("muted")

        page.pack_start(
            self._make_header(f"Installing for {DISTRO_NAME}…", f"Binary: {BIN_NAME}"),
            False, False, 0
        )
        page.pack_start(self.prog_status_lbl, False, False, 0)

        self.progress = Gtk.ProgressBar()
        page.pack_start(self.progress, False, False, 0)

        scroller = Gtk.ScrolledWindow()
        scroller.set_vexpand(True)
        self.log_view = Gtk.TextView()
        self.log_view.set_editable(False)
        self.log_view.set_wrap_mode(Gtk.WrapMode.WORD_CHAR)
        self.log_view.set_left_margin(10)
        self.log_view.set_right_margin(10)
        self.log_view.set_top_margin(8)
        self.log_view.set_bottom_margin(8)
        self.log_view.get_style_context().add_class("log-view")
        scroller.add(self.log_view)
        page.pack_start(scroller, True, True, 0)

        self.stack.add_named(page, "progress")

    def _build_done_page(self):
        self.done_page = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=14)
        self.done_page.set_margin_top(24)
        self.done_page.set_margin_bottom(16)
        self.done_page.set_margin_start(22)
        self.done_page.set_margin_end(22)
        self.stack.add_named(self.done_page, "done")

    def on_mode_toggled(self, widget):
        self.use_custom = not self.radio_default.get_active()
        ctx_d = self.radio_default.get_style_context()
        ctx_c = self.radio_custom.get_style_context()
        if self.use_custom:
            ctx_d.remove_class("opt-selected")
            ctx_d.add_class("opt-card")
            ctx_c.remove_class("opt-card")
            ctx_c.add_class("opt-selected")
            self.custom_row.show_all()
        else:
            ctx_c.remove_class("opt-selected")
            ctx_c.add_class("opt-card")
            ctx_d.remove_class("opt-card")
            ctx_d.add_class("opt-selected")
            self.custom_row.hide()

    def on_browse(self, *_):
        dlg = Gtk.FileChooserDialog(
            title="Select Install Folder",
            parent=self,
            action=Gtk.FileChooserAction.SELECT_FOLDER,
        )
        dlg.add_buttons(
            Gtk.STOCK_CANCEL, Gtk.ResponseType.CANCEL,
            "Select", Gtk.ResponseType.OK,
        )
        if dlg.run() == Gtk.ResponseType.OK:
            self.path_entry.set_text(dlg.get_filename())
        dlg.destroy()

    def log(self, text):
        def _append():
            buf = self.log_view.get_buffer()
            buf.insert(buf.get_end_iter(), text + "\n")
            mark = buf.create_mark(None, buf.get_end_iter(), False)
            self.log_view.scroll_to_mark(mark, 0.0, False, 0.0, 1.0)
        GLib.idle_add(_append)

    def set_progress(self, frac, status):
        def _upd():
            self.progress.set_fraction(frac)
            self.prog_status_lbl.set_text(status)
        GLib.idle_add(_upd)

    def finish_ui(self, ok, message):
        def _show():
            self.finished = True
            self.btn_cancel.set_label("Close")
            self.btn_cancel.set_sensitive(True)
            self.btn_action.set_label("Done")
            self.btn_action.set_sensitive(False)
            for child in self.done_page.get_children():
                self.done_page.remove(child)
            title = f"{APP_TITLE} Installed!" if ok else "Installation Hit an Issue"
            sub = "Ready to launch from your app menu" if ok else "Review the error details below"
            self.done_page.pack_start(
                self._make_header(title, sub, "ok-title" if ok else "err-title"),
                False, False, 0
            )
            box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
            box.get_style_context().add_class("info-panel")
            lbl = Gtk.Label(label=message, xalign=0, wrap=True)
            lbl.set_selectable(True)
            box.pack_start(lbl, False, False, 0)
            self.done_page.pack_start(box, False, False, 0)
            self.done_page.show_all()
            self.stack.set_visible_child_name("done")
        GLib.idle_add(_show)

    def on_action_clicked(self, *_):
        if self.installing:
            return
        if self.use_custom:
            chosen = os.path.expanduser(self.path_entry.get_text().strip())
            if not chosen:
                return
            self.install_dir = chosen
        else:
            self.install_dir = DEFAULT_DIR

        self.installing = True
        self.btn_action.set_sensitive(False)
        self.btn_action.set_label("Installing…")
        self.btn_cancel.set_sensitive(False)
        self.stack.set_visible_child_name("progress")
        threading.Thread(target=self.run_install, daemon=True).start()

    def run_install(self):
        try:
            self.set_progress(0.15, "Detecting distro & CPU…")
            self.log(f"[detect] {DISTRO_NAME} ({PM}) · {ARCH_LABEL} -> {BIN_NAME}")

            # 1. Install system dependencies
            cmd = pkg_command()
            if cmd:
                self.set_progress(0.32, "Installing system libraries…")
                sudo = []
                if os.geteuid() != 0:
                    if shutil.which("pkexec"):
                        sudo = ["pkexec"]
                    elif shutil.which("sudo"):
                        sudo = ["sudo"]
                full_cmd = sudo + cmd
                self.log(f"[deps] {' '.join(shlex.quote(c) for c in full_cmd)}")
                res = subprocess.run(full_cmd, capture_output=True, text=True)
                if res.returncode != 0:
                    err = (res.stderr or res.stdout or "Package manager returned an error").strip()
                    self.log(f"[error] {err}")
                    self.finish_ui(
                        False,
                        f"Could not install required system libraries using {PM}.\n\n"
                        f"Details:\n{err[:500]}\n\n"
                        f"You can install them manually and re-run this installer."
                    )
                    return
                self.log("[ok] System libraries verified.")
            else:
                self.log("[warn] Unknown package manager — skipping automatic dependency install.")

            # 2. Copy binary
            self.set_progress(0.62, "Copying executable & icon…")
            src_bin = os.path.join(SCRIPT_DIR, BIN_NAME)
            if not os.path.isfile(src_bin):
                alt = os.path.join(SCRIPT_DIR, "kiro")
                if os.path.isfile(alt):
                    src_bin = alt
                else:
                    self.finish_ui(False, f"Could not find {BIN_NAME} next to install.sh.")
                    return

            os.makedirs(self.install_dir, exist_ok=True)
            os.makedirs(DESKTOP_DIR, exist_ok=True)
            os.makedirs(ICON_DIR, exist_ok=True)

            dest_bin = os.path.join(self.install_dir, "kiro-bin")
            shutil.copy2(src_bin, dest_bin)
            os.chmod(dest_bin, 0o755)
            self.log(f"[copy] {os.path.basename(src_bin)} -> {dest_bin}")

            # 3. Write Wayland / Steam Deck wrapper launcher
            self.set_progress(0.80, "Writing Wayland / Steam Deck launcher…")
            launcher = os.path.join(self.install_dir, "kiro")
            with open(launcher, "w", encoding="utf-8") as f:
                f.write(
                    "#!/usr/bin/env bash\n"
                    "export WEBKIT_DISABLE_DMABUF_RENDERER=1\n"
                    'mkdir -p "${HOME}/.kiro"\n'
                    f'exec "{dest_bin}" "$@" 2>>"${{HOME}}/.kiro/crash.log"\n'
                )
            os.chmod(launcher, 0o755)
            self.log(f"[launcher] {launcher}")

            # 4. Icon & desktop entry
            self.set_progress(0.92, "Adding app menu entry…")
            if os.path.isfile(ICON_PATH):
                shutil.copy2(ICON_PATH, os.path.join(ICON_DIR, "kiro.png"))

            desktop_file = os.path.join(DESKTOP_DIR, "kiro-browser.desktop")
            with open(desktop_file, "w", encoding="utf-8") as f:
                f.write(
                    "[Desktop Entry]\n"
                    "Type=Application\n"
                    "Name=Kiro Web Browser\n"
                    "Comment=Pure Rust Web Browser with Ad & Tracker Shield, Split Screen & Smart Efficiency\n"
                    f'Exec="{launcher}" %u\n'
                    "Icon=kiro\n"
                    "Terminal=false\n"
                    "Categories=Network;WebBrowser;\n"
                    "MimeType=text/html;text/xml;application/xhtml+xml;x-scheme-handler/http;x-scheme-handler/https;\n"
                    "StartupWMClass=kiro\n"
                )
            if shutil.which("update-desktop-database"):
                subprocess.run(["update-desktop-database", DESKTOP_DIR],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            if shutil.which("gtk-update-icon-cache"):
                subprocess.run(["gtk-update-icon-cache", "-f",
                                os.path.expanduser("~/.local/share/icons/hicolor")],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

            # 5. Verify shared libraries
            missing = ""
            if shutil.which("ldd"):
                ldd = subprocess.run(["ldd", dest_bin], capture_output=True, text=True)
                miss_lines = [l.strip() for l in ldd.stdout.splitlines() if "not found" in l]
                missing = "\n".join(miss_lines)

            self.set_progress(1.0, "Installation complete!")
            if missing:
                self.log(f"[warn] Missing libraries:\n{missing}")
                self.finish_ui(
                    False,
                    f"Kiro was copied to {launcher}, but some shared libraries are missing:\n\n{missing}"
                )
                return

            self.log("[done] Installed desktop shortcut & preserved ~/.kiro.")
            self.finish_ui(
                True,
                f"✓  Distro:   {DISTRO_NAME}\n"
                f"✓  Binary:   {BIN_NAME} ({ARCH_LABEL})\n"
                f"✓  Location: {launcher}\n"
                f"✓  Data:     Bookmarks, history & profiles safe in ~/.kiro"
            )
        except Exception as exc:
            self.log(f"[error] {exc}")
            self.finish_ui(False, str(exc))

win = KiroInstaller()
win.connect("destroy", Gtk.main_quit)
win.show_all()
Gtk.main()
PYEOF
fi

# --- Fallback: kdialog / zenity / CLI (when Python3 + GTK3 aren't available) ---
UI_MODE="cli"
if [[ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]]; then
  if command -v kdialog >/dev/null 2>&1; then
    UI_MODE="kdialog"
  elif command -v zenity >/dev/null 2>&1; then
    UI_MODE="zenity"
  fi
fi

show_error() {
  local msg="$1"
  echo "Error: $msg" >&2
  if [[ "$UI_MODE" == "kdialog" ]]; then
    kdialog --title "$APP_TITLE" --error "$msg" 2>/dev/null || true
  elif [[ "$UI_MODE" == "zenity" ]]; then
    zenity --error --title="$APP_TITLE" --text="$msg" --width=440 2>/dev/null || true
  fi
  exit 1
}

choose_install_dir() {
  local choice=""
  if [[ "$UI_MODE" == "kdialog" ]]; then
    choice="$(kdialog --title "$APP_TITLE Installer" \
      --radiolist "Detected ${DISTRO_NAME} (${ARCH_LABEL})\n\nWhere would you like to install Kiro Web Browser?" \
      default "Default — ~/.local/bin (Recommended location)" on \
      custom "Custom — Choose your own folder, SD card, or external drive" off 2>/dev/null || true)"
    [[ -z "$choice" ]] && exit 0
    if [[ "$choice" == "custom" ]]; then
      INSTALL_DIR="$(kdialog --title "Select Install Folder" --getexistingdirectory "$HOME" 2>/dev/null || true)"
      [[ -z "$INSTALL_DIR" ]] && exit 0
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
    [[ -z "$choice" ]] && exit 0
    if [[ "$choice" == "custom" ]]; then
      INSTALL_DIR="$(zenity --file-selection --directory --title="Select Install Folder" 2>/dev/null || true)"
      [[ -z "$INSTALL_DIR" ]] && exit 0
    else
      INSTALL_DIR="$DEFAULT_DIR"
    fi
  else
    echo "========================================"
    echo "  ${APP_TITLE} Installer"
    echo "  Detected: ${DISTRO_NAME} (${ARCH_LABEL} · ${PM})"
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
  echo "[deps] Installing system libraries for ${DISTRO_NAME} (${PM})..."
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
      $sudo_cmd pacman -S --needed --noconfirm webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg curl tar ca-certificates \
        || show_error "Failed to install required packages via pacman."
      ;;
    apt)
      $sudo_cmd bash -c "apt-get update && apt-get install -y libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2 curl tar ca-certificates" \
        || show_error "Failed to install required packages via apt."
      ;;
    dnf)
      $sudo_cmd dnf install -y webkit2gtk4.1 gtk3 libayatana-appindicator-gtk3 librsvg2 curl tar ca-certificates \
        || show_error "Failed to install required packages via dnf."
      ;;
    zypper)
      $sudo_cmd zypper --non-interactive install libwebkit2gtk-4_1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg-2-2 curl tar ca-certificates \
        || show_error "Failed to install required packages via zypper."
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
    show_error "Could not find ${BIN_NAME} next to install.sh."
  fi
fi

mkdir -p "$INSTALL_DIR" "$DESKTOP_DIR" "$ICON_DIR"
cp -f "$SRC_BIN" "${INSTALL_DIR}/kiro-bin"
chmod +x "${INSTALL_DIR}/kiro-bin"

cat > "${INSTALL_DIR}/kiro" <<EOF
#!/usr/bin/env bash
export WEBKIT_DISABLE_DMABUF_RENDERER=1
mkdir -p "\${HOME}/.kiro"
exec "${INSTALL_DIR}/kiro-bin" "\$@" 2>>"\${HOME}/.kiro/crash.log"
EOF
chmod +x "${INSTALL_DIR}/kiro"

if [[ -f "$ICON_PATH" ]]; then
  cp -f "$ICON_PATH" "${ICON_DIR}/kiro.png"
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

if command -v ldd >/dev/null 2>&1; then
  MISSING="$(ldd "${INSTALL_DIR}/kiro-bin" | grep "not found" || true)"
  if [[ -n "$MISSING" ]]; then
    show_error "Kiro was copied, but missing shared libraries were detected:\n${MISSING}"
  fi
fi

SUMMARY="Kiro Web Browser v${VERSION} installed!\n\n• Distro: ${DISTRO_NAME}\n• Binary: ${BIN_NAME} (${ARCH_LABEL})\n• Location: ${INSTALL_DIR}/kiro\n• Bookmarks, history & profiles preserved in ~/.kiro"

if [[ "$UI_MODE" == "kdialog" ]]; then
  kdialog --title "$APP_TITLE" --msgbox "$SUMMARY" 2>/dev/null || true
elif [[ "$UI_MODE" == "zenity" ]]; then
  zenity --info --title="$APP_TITLE" --text="$SUMMARY" --width=420 2>/dev/null || true
else
  echo ""
  echo -e "$SUMMARY"
fi
