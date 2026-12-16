# Kiro Web Browser v1.0.0

A **vibe-coded**, pure Rust, privacy-first desktop web browser built for fun — focused on speed, smooth animations, real customization, and staying super lightweight.

> Built with **Rust** (`tao` + `wry`) using your OS's native web engine (**WebKit** on macOS, **WebView2** on Windows, **WebKitGTK** on Linux) — so it doesn't ship a giant bloated Chromium copy.

## Why Kiro?

| Feature | Kiro v1.0.0 | Chrome | Firefox | Safari |
| :--- | :---: | :---: | :---: | :---: |
| Built in Pure Rust (tiny binary) | ✅ | ❌ | Partial | ❌ |
| Native Split Screen with focus highlight | ✅ | Limited | Add-on needed | ❌ |
| Animation Speed Control (`1x`, `0.5x`, `0.3x`, `0x` instant) | ✅ | ❌ | `about:config` | ❌ |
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
- **Advanced Settings (power-user tweaks):** Tab Bar position (top/bottom/left/right) & shape, UI Scale, Animation Speed (`1x` → `0x` instant), Inverted Scrolling, Smart Efficiency & Power modes (`auto` / `performance` / `battery` / `ultra`) with manual **Sleep Idle Tabs Now**, Theme Studio + Custom CSS, and Privacy & Security toggles (Ad/Tracker Shield, Popup Blocker, Tracking-Param Stripping, HTTPS-Only, Clear Cookies/History/Data).
- **Local Network Friendly:** Connects directly to `10.x.x.x`, `192.168.x.x`, `localhost`, and custom ports over HTTP without breaking or getting stuck forcing HTTPS (great for TrueNAS, routers, and home servers).
- **Privacy by Default:** All personal data (bookmarks, config, history, cookies) stays strictly on your machine inside `~/.kiro/`. Nothing is ever bundled into the installer.

## System Requirements (Minimum vs. Recommended)

Because Kiro uses your operating system's native web engine instead of bundling Chromium, the browser shell itself uses very little RAM and disk space. Most memory is used by the websites you open.

| Tier | CPU | RAM | Free Disk | Experience |
| :--- | :--- | :--- | :--- | :--- |
| **Bare Minimum** | Dual-core 64-bit (1.6 GHz+) | **2 GB** (4 GB for heavy sites) | **~50 MB** (+ OS WebView) | Basic browsing, docs, routers, light tabs (use **Eco / Ultra** sleep mode) |
| **Recommended** | Quad-core 64-bit (Apple M-series / modern Intel or AMD) | **8 GB+** | **250 MB+** | Smooth animations, Split Screen, 1080p/4K video, many tabs |
| **Enthusiast / Power** | M1/M2/M3/M4 or 6-core+ CPU | **16 GB+** | **500 MB+** | Heavy multi-profile browsing, Split Screen + video + custom themes |

## OS Support Matrix (Lowest → Highest)

> **Honest note about retro OSes (Windows 95 / XP / 7 & OS X Lion):**
> Modern Rust, `tao` 0.30, `wry` 0.47, and modern HTTPS/TLS websites require up-to-date OS web engines (**WebView2**, **WKWebView**, **WebKitGTK**). Because of that, **Windows 95, Windows XP, Windows 7, and OS X 10.7 Lion cannot run this build of Kiro**. Supporting XP/95 would require an entirely separate legacy browser engine (which wouldn't load most modern websites securely anyway).

| Platform | Lowest Supported | Recommended / Latest | Architecture | Notes |
| :--- | :--- | :--- | :--- | :--- |
| **macOS (Apple Silicon)** | macOS 11 Big Sur | macOS 15+ Sequoia / current | `arm64` (`aarch64-apple-darwin`) | Native WKWebView, fastest & best battery life |
| **macOS (Intel)** | macOS 11 Big Sur (some crates work on 10.15 Catalina) | macOS 15 Sequoia | `x86_64` (`x86_64-apple-darwin`) | Native WKWebView |
| **Windows** | **Windows 10** (64-bit, 1809+) | Windows 11 (64-bit) | `x86_64` (`x86_64-pc-windows-msvc`) | Requires Microsoft Edge WebView2 Runtime (pre-installed on Windows 11) |
| **Linux** | Ubuntu 22.04 / Debian 12 / Fedora 38+ (WebKitGTK 4.1) | Current LTS / Rolling | `x86_64` (`x86_64-unknown-linux-gnu`) | Requires `libwebkit2gtk-4.1` and `libgtk-3` |
| **Android / iOS** | Not yet | — | — | Planned for the future |

### Explicitly Not Supported
- **Windows 95 / 98 / XP / Vista / 7 / 8 / 8.1:** No modern WebView2 support in current `wry` and dropped by modern Rust toolchains.
- **macOS 10.7 Lion – 10.14 Mojave:** Unsupported by current `objc2` / `wry` / modern WKWebView APIs.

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

## Automated Releases (macOS ARM, macOS Intel, Windows, Linux)

This repo includes `.github/workflows/release.yml`. Push a version tag like `v1.0.0` and GitHub Actions will automatically compile binaries for:
- macOS Apple Silicon (`arm64`)
- macOS Intel (`x86_64`)
- Windows (`x64`)
- Linux (`x86_64`)

```bash
git tag v1.0.0
git push origin v1.0.0
```
