# Kiro Web Browser v1.2

The biggest update in Kiro's history — adding an encrypted built-in password vault, live tab hover previews, pinned Notes & Tasks, smart downloads, a faster Privacy Shield, cross-platform hardware efficiency, atomic macOS self-updates, and unified v1.2 installers.

## Highlights Since v1.1

### New Features
- **Built-In Encrypted Password Vault (Argon2 + AES-GCM):** Real local encryption (`argon2`, `aes-gcm`, `zeroize`, `getrandom`) stored with private file permissions in `~/.kiro/`, featuring master password unlock/lock, brute-force lockout, optional Touch ID / biometric unlock, legacy vault migration, and vault import/export dialogs. Also supports **KeePassXC** (`.kdbx` file picker) and custom CLI password managers, with a non-blocking inline save/update card.
- **Live Tab Hover Previews & Smooth Animations:** Hovering any non-sleeping tab displays a floating, unclipped mini preview powered by native macOS `WKWebView` snapshots, refreshing live every `650ms` so playing videos and livestreams stay visible while hovering. Smooth reveal (`tpReveal`), sliding position/arrow transitions (`sliding`), and content-swap animations (`tpContentSwap`) when gliding between tabs.
- **Pinned Notes & Tasks (`🗒️`):** Pin Notes open with `📌` while freely switching tabs, opening new tabs (`+`), and using the toolbar. Includes **Tasks Only** / **Notes Only** / **Both** modes, auto-named tabs, right-click rename/duplicate/delete, and per-profile local storage (never saved in Private Windows).
- **Permanent Mini Scrollbars (Notes Lists, Tabs & Bookmarks):** Custom `.kiro-hscroll` and `.nt-hscroll` horizontal scrollbars appear automatically when lists, tabs, or bookmarks overflow and disappear when they fit — supporting thumb dragging, track clicking, and wheel scrolling. The `+` add-list button stays pinned beside `📌`.
- **Smart Downloads & Animations:**
  - **Ask Every Time** prompt by default (with a clear risk warning if you enable Auto-Allow in Settings).
  - Pause, resume, clear, delete, or re-download corrupted files, plus an optional **Keep downloading when Kiro is closed** setting.
  - Animated Downloads button with a spinning progress ring, shake on start, green completion pulse, and live active-download badge count.
  - Route downloads and magnet/torrent links to external download managers (qBittorrent, Folx, Downie 4, Free Download Manager, `aria2c`, etc.) with a native file picker and persistent selection.
  - Automatic network fallback across Wi-Fi / Ethernet when one link is offline.
- **Generic VPN Hookup & Live Status:** Hook up any installed VPN app, persist your choice across restarts, and poll live tunnel status automatically without reloading pages.
- **Dedicated Customize Toolbar Tab (`kiro://customize`):** Drag-and-drop tools between the **Active Toolbar** and **More Tools** (inside `≡`). Right-click the toolbar for **Customize Toolbar…**.
- **Locked 3-Line Menu (`≡`):** Permanently anchored on the far right with New Tab, New Window, Private Window, Print (`⌘P` / `Ctrl+P`), inline Zoom controls, Settings, and Customize Toolbar.
- **Profiles & Curated Emoji Picker:** Isolated profiles (`config`, `history`, `notes`, `tabs`, `web-data`) with custom emoji picker and full data-wipe confirmation when deleting non-default profiles.
- **Atomic In-App Updater (`kiro://update`):** Stages macOS updates cleanly before swapping bundles, rolls back on error, preserves `~/.kiro/`, and surfaces a blue **Update Available** pill inside `≡` when a newer release exists.
- **In-Tab PDF Viewer & Print Support:** `.pdf` links open directly inside Kiro tabs with native viewing and `⌘P` / `Ctrl+P` printing.
- **Custom Default Search Engine URL:** Add any search engine using a `?q=` prefix or `{query}` template with `http://`/`https://` validation, **Use Custom**, **Test Search**, and dropdown persistence.
- **Auto-Detected Camera, Mic & Speakers with Live Tests:** Auto-detects connected devices via `enumerateDevices()` with inline **Test Speakers** chime, **Test Mic** live volume bar, and **Test Camera** video preview. Both macOS bundles and CI builds now include `NSCameraUsageDescription` and `NSMicrophoneUsageDescription` in `Info.plist`.
- **Dedicated `🍎 Trackpad & Haptics` Section (For MacBook Only):** Moved to the bottom of the Settings sidebar (wrapping cleanly on narrow windows), automatically enabled on macOS and disabled on Windows/Linux. Hover, zoom, and scroll haptics all honor your **Feel Pattern** and **Haptic Strength** slider (`1–5`) with crisp multi-pulse bursts at levels `4–5`.
- **Expanded Default Window Sizes:** Added **900 × 640 (Small)**, **1024 × 700 (Compact)**, **Fullscreen**, and **Custom Size…** (inline width × height inputs).

### Fixes & Hardening
- **Cross-Platform Build Fix:** Added missing macOS `#[cfg]` guard on native content blocker attachment so Windows & Linux build cleanly.
- **Faster Privacy Shield:** Replaced 70+ substring loop with precompiled regex matching and throttled the YouTube ad-skipper observer to `250ms`.
- **Live Windows Hardware Detection:** Replaced hardcoded RAM/CPU/battery stubs with real `Get-CimInstance` queries.
- **Pinned Notes Persistence & Click-Through Fix:** Fixed `#overlayBackdrop` blocking tabs/toolbar and `chrome_overlay` resetting on tab switch, new tab, or navigate when Notes is pinned.
- **Notes & Popover Resize Stability:** Widened Notes popover (`380px`) and anchored menus to their toolbar button so resizing never clips text or breaks layout.
- **Crisper Text & Emoji Rendering:** Applied `-webkit-font-smoothing: antialiased` and `text-rendering: optimizeLegibility` across the chrome UI and restored crisp emoji icons (including Downloads `📥`).
- **Zoom & Homepage Fixes:** Added horizontal scrollbars when zoomed past `100%` and fixed background gradient tiling on the Start Page at `50%` zoom.
- **Download Save Reliability:** Fixed downloads reporting "Complete" without saving to `~/Downloads` (`curl -L -f --retry 2 -sS` on macOS/Linux, `Invoke-WebRequest` on Windows), and stopped popup blocking from swallowing download clicks.
- **Downloads Clear Menu Jump Fixed:** Clearing downloads no longer jumps the popover to the top-left corner.
- **Dark Cold-Launch Background:** Applies your theme background before the first frame paints to prevent white startup flashes.
- **Benchmark Compatibility (Speedometer 3.1):** Bypasses Kiro's JS wrappers, ad-blocking stylesheet, and idle-animation timer on `browserbench.org`.
- **Security Hardening:** Explicit IPC command allowlist for untrusted web tabs, download filename sanitization, URL scheme checks, hardened updater URL/path handling via environment variables, PowerShell escaping on Windows, and `no-referrer` in strict privacy mode.
- **Windows & Linux Launch Stability:** Stored WebView2 child data inside `~/.kiro/`, added `windows_subsystem = "windows"`, enabled `WEBKIT_DISABLE_DMABUF_RENDERER=1` on Linux/Wayland, and added `~/.kiro/crash.log` diagnostics.
- **`≡` Menu Deduplication:** Filtered duplicate `Zoom` and `Private` items out of **More Tools**.
- **Smart Dark Mode, Invert Scroll, Haptics & Gestures Fixed:** Fixed a stray `+` JS `SyntaxError` inside `applySmartDark` that broke the entire injected tab user script.
- **Zero-Flash Bottom Taskbar & Tab Hover Previews:** Bottom-mode tab hover previews render inside the active tab webview so `chrome_webview` never jumps `origin.y`. Clicking the Shield icon again toggles the tracker popup closed, and closing it on bottom mode waits for the frame to clear before releasing the overlay.
- **Consistent Taskbar Naming & Live Window Size Preservation:** Renamed *Tab Bar Position* → **Taskbar Position** and *UI & Toolbar Size* → **Taskbar Size**. Changing layout or scale settings no longer resizes your live window.
- **Factory Reset Modal & Freeze Fix:** Replaced WKWebView's silent `confirm()` dialog on **Reset Settings to Default** with an in-page confirmation modal, flushed modal removal before IPC, switched chrome reset to live `sync_chrome_ui_bw`, restored active tab focus, and triggered redraw so Kiro never freezes after resetting.
- **Settings Cleanup:** Removed redundant *Show Private/History Button* checkboxes and the non-functional *HDR & Wide Color* toggle (WKWebView lacks reliable CSS `dynamic-range-limit` support).

### Release Assets (3 Installers — Online-Only, Internet Required)
- **macOS (`Kiro-v1.2-macOS.dmg`):** Styled Kiro Gold Universal DMG (`arm64` + `x86_64`) with pre-flight signature verification. Uses macOS's built-in `WKWebView` so Kiro opens immediately with zero extra downloads.
- **Windows (`Kiro-v1.2-Windows.exe`):** Small Inno Setup wizard (x64 + ARM64) with native **Browse…** picker that automatically checks for **Microsoft Edge WebView2 Runtime** and fetches/installs the official Evergreen Bootstrapper over the internet if missing.
- **Linux & Steam Deck (`Kiro-v1.2-Linux.tar.gz`):** Universal `x86_64` + `aarch64` bundle with `kdialog` / `zenity` GUI wizard (plus CLI fallback) supporting **Arch/CachyOS/SteamOS (`pacman`)**, **Debian/Ubuntu (`apt`)**, **Fedora (`dnf`)**, and **openSUSE (`zypper`)** — auto-installs `webkit2gtk-4.1`, `gtk3`, `libayatana-appindicator`, `librsvg`, `curl`, `tar`, and `ca-certificates`, plus runs an `ldd` check.

### Roadmap (Coming Next)
- **v1.3.0:** Extensions / WebExtension compatibility layer & native Bookmark Sync export/import (HTML/JSON)
- **v1.4.0:** Vertical Tab Groups, Find-in-Page bar (`⌘F`), and Reader Mode
- **v1.5.0:** Dedicated Download Manager tab & Hardware Video Decoding controls
- **v2.0.0:** Optional encrypted P2P/local-folder sync & automated installer code signing

> **A quick honest note:** Kiro is still actively evolving, so there may be occasional bugs or rough edges — not everything is perfect yet. With more feedback and updates over time, things will keep getting fixed and improved.
