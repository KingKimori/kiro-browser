<p align="center">
  <img src="installers/linux/kiro.png" width="112" alt="Kiro Web Browser" />
</p>

<h1 align="center">Kiro Web Browser</h1>

<p align="center"><strong>A fast, private, lightweight desktop web browser built in pure Rust — with Split Screen, isolated Profiles, pinned Notes &amp; Tasks, an encrypted Password Vault, and zero tracking.</strong></p>

<p align="center">Built for <strong>macOS</strong>, <strong>Windows</strong>, and <strong>Linux / Steam Deck</strong> using your OS's native web engine instead of bundling Chromium.</p>

<p align="center">
  <a href="#screenshots">Screenshots</a> ·
  <a href="#download--3-universal-online-installers">Download</a> ·
  <a href="#why-pick-kiro">Why Pick Kiro?</a> ·
  <a href="#benchmarks--real-world-tests">Benchmarks</a> ·
  <a href="#how-kiro-compares">Comparison</a> ·
  <a href="#whats-new-in-v12-vs-v11">v1.2 Changes</a>
</p>

## What Is Kiro?

**Kiro** is an open-source, privacy-first desktop browser written in **pure Rust** (`tao` + `wry`). Instead of shipping a multi-gigabyte Chromium bundle, Kiro pairs a native Rust UI shell with your operating system's built-in web engine (**WKWebView** on macOS, **WebView2** on Windows, and **WebKitGTK** on Linux).

All of your data — profiles, history, bookmarks, pinned sites, notes, and encrypted passwords — stays strictly local inside `~/.kiro/`. No account is required, no background updater spyware runs, and zero telemetry is sent anywhere. Fresh installs start completely blank (no pre-filled bookmarks or pinned sites) so you can make it yours from day one.

## Screenshots

| Start Page | Split Screen |
| :---: | :---: |
| ![Kiro Start Page](docs/screenshots/start-page.png) | ![Kiro Split Screen](docs/screenshots/split-screen.png) |

| Settings (v1.2) | Custom Theme &amp; Bottom Bar |
| :---: | :---: |
| ![Kiro Settings](docs/screenshots/settings.png) | ![Kiro Custom Theme &amp; Bottom Bar](docs/screenshots/custom-theme-bottom.png) |

| Downloads &amp; VPN Status | Pinned Notes &amp; Split Screen |
| :---: | :---: |
| ![Kiro Downloads &amp; VPN Status](docs/screenshots/downloads-vpn.png) | ![Kiro Pinned Notes &amp; Split Screen](docs/screenshots/notes-split.png) |

## Download — 3 Universal Online Installers

> **Internet required:** These are **online-only installers** — an active internet connection is needed during installation so they can check for and download any missing runtime dependencies automatically.

Every release ships three universal installers that automatically detect your CPU architecture and install missing runtime dependencies online so Kiro opens ready to use:

| Platform | Architecture | Installer | What It Does |
| :--- | :--- | :--- | :--- |
| **macOS** (12+) | Apple Silicon &amp; Intel Universal | `Kiro-v1.2-macOS.dmg` | Styled Kiro Gold DMG — drag **Kiro.app** to Applications. Uses native `WKWebView` (zero extra downloads). |
| **Windows** (10/11) | x64 &amp; ARM64 Universal | `Kiro-v1.2-Windows.exe` | Online Inno Setup wizard — auto-picks x64/ARM64, supports custom folders, and auto-installs WebView2 if missing. |
| **Linux &amp; Steam Deck** | x86_64 &amp; ARM64 Universal | `Kiro-v1.2-Linux.tar.gz` | Native `kdialog` / `zenity` GUI wizard (with CLI fallback) — auto-detects `pacman`, `apt`, `dnf`, or `zypper` and installs WebKitGTK/GTK deps. |

## Why Pick Kiro?

- **Built in Pure Rust, Not Chromium Bloat:** Instead of eating gigabytes of RAM just to open a few tabs, Kiro stays fast and lightweight by combining a native Rust shell with your OS's built-in web engine.
- **Serious Everyday Power Tools Built In:** Get animated **Split Screen**, **isolated Profiles**, **pinned Notes & Tasks**, **live tab hover previews**, and a **drag-and-drop toolbar** out of the box — no extension hunt needed.
- **Privacy &amp; Encryption Without Friction:** Built-in ad &amp; tracker shield (including YouTube ad skipping), **Startpage** as default search, strict HTTPS-Only (with full local network support for `localhost`, `192.168.x.x`, `10.x.x.x`), popup protection, and a local **Argon2 + AES-GCM** encrypted Password Vault with Touch ID / Windows Hello unlock.
- **Respects Your Hardware:** Smart Efficiency Mode detects your CPU, RAM, and battery status across macOS, Windows, and Linux/Steam Deck, sleeping idle tabs and pausing idle CSS animations automatically.
- **Made to Feel Yours:** Customize your toolbar order, taskbar placement (top/bottom), UI scale, animation speed (`1x` → `0x`), colors, background image/GIF, and Custom CSS.
- **Honest Limitations:** A browser alone cannot hide your IP address or DNS traffic from your ISP — pair Kiro with a trusted VPN (or Tor) for network-level anonymity. On macOS, web pages render through Apple's native `WKWebView`.

## Benchmarks &amp; Real-World Tests

Side-by-side macOS testing on Apple Silicon (Speedometer 3.1 + Activity Monitor):

| Metric | Kiro v1.2 | LibreWolf |
| :--- | :---: | :---: |
| **Speedometer 3.1 (warm)** | **41.27 ± 0.32** (~3.4× faster) | 12.1 ± 0.77 |
| **Speedometer 3.1 (first run)** | **39.7 ± 3.3** | — |
| **RAM — Fresh Window** | **361.4 MB** (~11× less) | 4.02 GB |
| **RAM — During / After Benchmark** | **315.7–339 MB** (~9× less) | 3.01–3.05 GB |

## How Kiro Compares

| Feature | Kiro v1.2 | Chrome | Firefox / LibreWolf | Safari |
| :--- | :---: | :---: | :---: | :---: |
| **App Shell &amp; Engine** | Pure Rust + OS WebView | Heavy Chromium | Heavy Gecko | Native WebKit |
| **Platform Support** | macOS, Windows, Linux | Cross-platform | Cross-platform | macOS / iOS only |
| **Built-In Split Screen** | Yes (animated drag-swap) | Limited | Add-on needed | No |
| **Isolated Profiles** | Yes (tabs, cookies, theme, notes) | Sync-focused | Containers | Profiles |
| **Pinned Notes &amp; Tasks** | Built in (per profile) | Extension | Extension | No |
| **Encrypted Local Vault** | Argon2 + AES-GCM | Cloud-first | Sync-focused | iCloud Keychain |
| **Live Tab Hover Previews** | Yes (native snapshots) | Yes | Partial | Yes |
| **Animation Speed Control** | `1x` → `0x` (instant) | No | No | No |
| **Smart Tab Sleeping &amp; VRR** | Yes + live CPU/RAM monitor | Basic | Partial | Partial |
| **Built-In Telemetry** | None | Yes | None (LibreWolf) | Minimal |

## What's New in v1.2 (vs. v1.1)

### New Features
- **Encrypted Password Vault (Argon2 + AES-GCM):** Local encrypted vault with master password lock/unlock, brute-force lockout, Touch ID / Windows Hello unlock, legacy migration, import/export, and KeePassXC (`.kdbx`) picker.
- **Live Tab Hover Previews &amp; Smooth Animations:** Native macOS `WKWebView` snapshots refreshing live every 650ms with reveal, slide, and content-swap animations.
- **Pinned Notes &amp; Tasks (`🗒️`):** Stays pinned open while switching tabs, opening new tabs, or navigating; permanent mini horizontal list scrollbar with pinned `+`.
- **Smart Downloads &amp; Animations:** Ask Every Time prompt (with Auto-Allow risk warning), pause/resume/re-download, keep downloading when closed, animated icon ring/shake/count badge/completion pulse, and external download manager hookup.
- **Generic VPN Hookup &amp; Live Status:** Hook up any installed VPN app, remember your choice, and update tunnel status live without reloading.
- **Customize Toolbar &amp; Locked `≡` Menu:** Drag-and-drop toolbar tab (`kiro://customize`), isolated Profiles with emoji picker, in-tab PDF viewer &amp; Print, and atomic macOS auto-updater (`kiro://update`).
- **Smart Native Dark Mode:** Automatically detects bright light-themed pages (like Wikipedia anything else) and adapts them to a comfortable dark theme while preserving images, video, and canvas colors — automatically skipping `kiro://` pages and benchmarks.
- **Unified Kiro Gold Online Installers:** Styled macOS DMG, Windows Inno Setup wizard (x64 + ARM64, auto-fetches WebView2), and Linux/Steam Deck GUI wizard (`pacman`, `apt`, `dnf`, `zypper`).
- **Custom Default Search Engine URL:** Use any search engine via `?q=` prefix or `{query}` placeholder with safe `http://`/`https://` validation, live **Test Search**, and persistent dropdown selection.
- **Auto-Detected Camera, Mic &amp; Speakers + Live Tests:** Dropdowns auto-detect connected devices with inline **Test Speakers** chime, **Test Mic** live volume bar, and **Test Camera** video preview (with macOS `Info.plist` camera/microphone usage descriptions included).
- **Dedicated `🍎 Trackpad &amp; Haptics` Section (MacBook Only):** Located at the bottom of the Settings sidebar (responsive across narrow windows), automatically enabled on macOS and cleanly disabled on Windows/Linux. Hover, zoom, and scroll haptics all respect your Feel Pattern and Strength slider (`1–5`).

### Fixed &amp; Hardened (vs. v1.1)
- **Menu &amp; Pinned Notes Overlap Fix:** Reloading, navigating, or exiting split screen no longer lets the webpage cover docked Notes or toolbar menus — `chrome_webview` stays on top during loads and the single-tab webview respects the docked Notes width.
- **Adjacent Tab Focus on Close:** Closing the active tab now focuses the neighbor right next to it (e.g., closing tab 4 moves to tab 3) instead of jumping back to tab 1.
- **Blank Fresh-Install Defaults:** Removed pre-filled default bookmarks and Start Page pins so new installs start completely clean.
- **Pinned Notes Click-Through &amp; Clipping:** Fixed `#overlayBackdrop` blocking tabs and `chrome_overlay` shrinking on tab switches.
- **Download Save Reliability:** Fixed "Complete" without saving, popup-blocking swallowing downloads, and Clear All jumping the popover.
- **Zoom &amp; Start Page Layout:** Added horizontal scrollbars past 100% zoom and fixed Start Page gradient tiling at 50% zoom.
- **Cross-Platform Build &amp; Launch Fixes:** Added macOS `#[cfg]` guards, WebView2 data inside `~/.kiro/`, `windows_subsystem = "windows"`, and Linux `WEBKIT_DISABLE_DMABUF_RENDERER=1` with crash logging.
- **Faster Privacy Shield &amp; Live Stats:** Precompiled regex blocker, 250ms YouTube observer throttle, live Windows `Get-CimInstance` hardware stats, and native Linux/Windows network checks.
- **Redesigned Kiro Gold Installers:** Replaced bare installers with styled dark-and-gold installers that auto-detect distro/CPU and install missing runtime deps automatically.
- **Crisp UI, Benchmark &amp; Security Hardening:** Antialiased text/emoji rendering, dark cold-launch background, Speedometer 3.1 bypass, strict IPC allowlist, filename/URL sanitization, and PowerShell escaping.
- **Smart Dark Mode, Invert Scroll, Haptics &amp; Gestures Fix:** Removed a JS `SyntaxError` in `applySmartDark` that prevented the injected tab script from running.
- **Zero-Flash Bottom Taskbar &amp; Shield Toggle:** Bottom-bar tab hover previews render inside the active tab webview (zero `origin.y` flash), closing the Shield menu delays overlay release so the bottom bar stays locked, and clicking the Shield icon again cleanly toggles the popup closed.
- **No Unwanted Window Resizing &amp; Clean Reset:** Switching Taskbar Position, Taskbar Size, Tab Shape, or Show Bookmarks Bar never resizes your live window; **Default Window Size** adds Small/Compact, **Custom Size…**, and **Fullscreen**. Replaced WKWebView's silent `confirm()` on **Reset Settings to Default** with an in-page modal that syncs cleanly without freezing.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + T` | New tab |
| `Cmd/Ctrl + W` | Close active tab |
| `Cmd/Ctrl + R` | Reload page |
| `Cmd/Ctrl + L` | Focus address bar |
| `Cmd/Ctrl + [` / `]` | Back / Forward |
| `Cmd/Ctrl + P` | Print page |
| `Cmd/Ctrl + =` / `-` / `0` | Zoom in / out / reset to 100% |

## System Requirements

| Tier | CPU | RAM | Free Disk | Experience |
| :--- | :--- | :--- | :--- | :--- |
| **Minimum** | Dual-core 64-bit (1.6 GHz+) | **2 GB** (4 GB for heavy sites) | **~50 MB** (+ OS WebView) | Everyday browsing, docs, local routers |
| **Recommended** | Quad-core 64-bit (Apple M-series / modern Intel or AMD) | **8 GB+** | **250 MB+** | Smooth animations, Split Screen, 1080p/4K video |
| **Enthusiast** | M1–M4 or 6-core+ CPU | **16 GB+** | **500 MB+** | Heavy multi-profile browsing &amp; custom themes |

## Build from Source

```bash
cd source
cargo build --release
```

On Ubuntu/Debian Linux, install build dependencies first:

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

## Feedback &amp; Bug Reports

Kiro is actively developed and evolving quickly, so there may be occasional bugs or rough edges — not everything is perfect yet. If you spot a bug, have a feature idea, or want to share benchmark results on your machine, open an issue on GitHub. Over time, your feedback and ongoing updates will keep fixing issues and making Kiro better.

## License

MIT License — see [LICENSE](LICENSE) for details.
