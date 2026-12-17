# Kiro Web Browser v1.1.0

A **vibe-coded**, pure Rust, privacy-first desktop web browser built for fun — focused on speed, smooth animations, real customization, and staying super lightweight.

> Built with **Rust** (`tao` + `wry`) using your OS's native web engine (**WebKit** on macOS, **WebView2** on Windows, **WebKitGTK** on Linux) — so it doesn't ship a giant bloated Chromium copy.

## What's New in v1.1.0

- **3 Smart Universal Installers** — One download per OS that automatically detects ARM64 vs. x86_64:
  - `Kiro-Web-Browser-v1.1.0-macOS-Universal.dmg` (Apple Silicon M1–M4 + Intel + Hackintosh via `lipo`)
  - `Kiro-Web-Browser-v1.1.0-Windows-Setup.exe` (x64 + ARM64 auto-selected in one Setup wizard)
  - `Kiro-Web-Browser-v1.1.0-Linux.tar.gz` (x86_64 + ARM64 with distro & CPU auto-detecting `install.sh`)
- **Smooth Trackpad Gestures & Magnetic Pinch-to-Zoom (all platforms)** — Silky floating-point two-finger pinch-to-zoom (`requestAnimationFrame`, zero stair-stepping) with a slight deadzone to prevent accidental zoom, magnetic detent snap with release tension & animated zoom pill detents at **100%** and **90%**, and two-finger horizontal swipe left/right for Back/Forward.
- **Simplified Trackpad Haptics (macOS-only)** — Native Force Touch ticks via `NSHapticFeedbackManager` tailored to Apple's public API limits: simple toggle, feel pattern (**Firm Notch**, **Crisp Tick**, **Soft Tap**), tick spacing slider (`20–200px`), and **Test Feel** button. Fires clean single ticks on scroll, pinch-to-zoom snap/edges, and Back/Forward/zoom-reset navigation.
- **Smart Adaptive Refresh Rate (ProMotion / VRR)** — Full 120Hz/144Hz+ smoothness while interacting, and automatically pauses idle decorative CSS animations after 4.5s of inactivity (or in background tabs, while leaving active video playback running) so displays like MacBook Pro ProMotion can drop down to their hardware minimum (10Hz on MacBook Pro; 1Hz is iPhone/Apple Watch Always-On only).
- **Stronger Ad Blocker** — Blocks more ad containers and trackers across the web, hides Wikipedia fundraising/site banners, and uses a live `MutationObserver` + instant mute/fast-forward to neutralize YouTube video ads and anti-adblock prompts.
- **HDR & Wide Color Preference** — Toggle in Settings allowing compatible displays to render HDR media without dimming.
- **Animated Split Screen Drag & Size Preservation** — Dragging a split tab from left to right (or vice versa) physically swaps the panes, updates the `L`/`R` badges, and mirrors the split divider so each tab keeps its custom width percentage.
- **Move Tabs Between Windows** — Right-click any tab to move it to another open Kiro window (or back from a detached window — closing empty detached windows automatically).
- **Safer History Navigation** — Clicking a History item opens it in a new tab instead of overwriting your current page, and History now includes a **← Back** button.
- **Auto-Generated Release Notes** — Every tagged GitHub release automatically lists changes from commits.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Cmd/Ctrl + R` | Reload current page |
| `Cmd/Ctrl + T` | New tab |
| `Cmd/Ctrl + W` | Close current tab |
| `Cmd/Ctrl + L` | Focus address bar |
| `Cmd/Ctrl + [` / `]` | Back / Forward |
| `Cmd/Ctrl + =` or `+` | Zoom in |
| `Cmd/Ctrl + -` | Zoom out |
| `Cmd/Ctrl + 0` | Reset zoom to 100% |

## Why Kiro?

| Feature | Kiro v1.1.0 | Chrome | Firefox | Safari |
| :--- | :---: | :---: | :---: | :---: |
| Built in Pure Rust (tiny universal binary) | ✅ | ❌ | Partial | ❌ |
| Native Split Screen with focus highlight | ✅ | Limited | Add-on needed | ❌ |
| Animation Speed Control (`1x`, `0.5x`, `0.3x`, `0x` instant) | ✅ | ❌ | `about:config` | ❌ |
| Smooth Trackpad Swipe & Pinch-to-Zoom | ✅ | ✅ | ✅ | ✅ |
| Customizable Scroll & Zoom Haptic Feedback (macOS) | ✅ | ❌ | ❌ | ❌ |
| Built-in Theme Studio, OLED Black & Custom Toolbar CSS/GIF | ✅ | Extensions | Limited | ❌ |
| Native KeePassXC (`.kdbx`), Keychain & Custom CLI Autofill | ✅ | Extension | Extension | Apple Passwords only |
| Live Safari-style inline password popover | ✅ | Basic | Basic | ✅ |
| Route downloads & `magnet:` links to your own app (qBittorrent, Folx, aria2c) | ✅ | Manual | Manual | Manual |
| Built-in Smart CPU / RAM / Battery monitor + Idle Tab Sleeping | ✅ | Basic | Partial | Partial |
| Inverted Scrolling toggle | ✅ | OS only | OS only | OS only |
| Built-in Settings Search | ✅ | ✅ | ✅ | Limited |
| Zero telemetry / no account required | ✅ | ❌ | Optional | Optional |

## Key Features

- **Basic Settings (everyday essentials):** Isolated Kiro Accounts/Profiles, Home/New Tab URL, privacy-ranked Web Search (Startpage default), Appearance & Toolbar Background/GIF, **Passwords & Autofill setup** (KeePassXC, OS Keychain, or custom CLI), and Downloads / external download manager routing.
- **Advanced Settings (power-user tweaks):** Tab Bar position (top/bottom/left/right) & shape, UI Scale, Animation Speed (`1x` → `0x` instant), Inverted Scrolling, Trackpad Gestures, HDR & Wide Color preference, macOS Scroll Haptic Feedback, Smart Efficiency & Power modes (`auto` / `performance` / `battery` / `ultra`) with manual **Sleep Idle Tabs Now**, Theme Studio + Custom CSS, and Privacy & Security toggles (Ad/Tracker Shield, Popup Blocker, Tracking-Param Stripping, HTTPS-Only, Clear Cookies/History/Data).
- **Local Network Friendly:** Connects directly to `10.x.x.x`, `192.168.x.x`, `localhost`, and custom ports over HTTP without breaking or getting stuck forcing HTTPS (great for TrueNAS, routers, and home servers).
- **Privacy by Default:** All personal data (bookmarks, config, history, cookies) stays strictly on your machine inside `~/.kiro/`. Nothing is ever bundled into the installer.

## System Requirements (Minimum vs. Recommended)

Because Kiro uses your operating system's native web engine instead of bundling Chromium, the browser shell itself uses very little RAM and disk space. Most memory is used by the websites you open.

| Tier | CPU | RAM | Free Disk | Experience |
| :--- | :--- | :--- | :--- | :--- |
| **Bare Minimum** | Dual-core 64-bit (1.6 GHz+) | **2 GB** (4 GB for heavy sites) | **~50 MB** (+ OS WebView) | Basic browsing, docs, routers, light tabs (use **Eco / Ultra** sleep mode) |
| **Recommended** | Quad-core 64-bit (Apple M-series / modern Intel or AMD) | **8 GB+** | **250 MB+** | Smooth animations, Split Screen, 1080p/4K video, many tabs |
| **Enthusiast / Power** | M1/M2/M3/M4 or 6-core+ CPU | **16 GB+** | **500 MB+** | Heavy multi-profile browsing, Split Screen + video + custom themes |

## OS Support Matrix

| Platform | Lowest Supported | Recommended / Latest | Installer | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **macOS (Universal)** | macOS 12 Monterey | macOS 15+ Sequoia / current | `macOS-Universal.dmg` | Auto-runs native `arm64` (Apple Silicon) or `x86_64` (Intel / Hackintosh) |
| **Windows (Universal)** | **Windows 10** (64-bit, 1809+) | Windows 11 (64-bit / ARM64) | `Windows-Setup.exe` | Auto-installs native `x64` or `arm64`; needs WebView2 Runtime |
| **Linux (Universal)** | Ubuntu 22.04 / Debian 12 / Fedora 38+ | Current LTS / Rolling | `Linux.tar.gz` | Auto-detects `x86_64` vs. `aarch64` and distro via `install.sh` |
| **Android / iOS** | Not yet | — | — | Planned for the future |

> 32-bit desktop OSes and legacy OSes (Windows 95/XP/7, OS X 10.7–10.14) are not supported because modern Rust, `wry`, and HTTPS/TLS sites require up-to-date OS web engines.

## Build from Source

Make sure you have [Rust](https://rustup.rs/) installed.

```bash
cd source
cargo build --release
```

### Linux build dependencies (Ubuntu / Debian)
```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev patchelf
```

## Automated Releases

This repo includes `.github/workflows/release.yml`. Push a version tag like `v1.1.0` and GitHub Actions will automatically compile and publish all 3 smart universal installers with auto-generated release notes:

```bash
git tag v1.1.0
git push origin v1.1.0
```
