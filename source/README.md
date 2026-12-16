# Kiro Web Browser — Cross-Platform Build Guide

Kiro is written in pure Rust (`tao` + `wry`) and supports **macOS**, **Windows 10/11**, and **Linux** (Arch, Debian/Ubuntu, Fedora, etc.).

## macOS
```bash
cargo build --release
```
Copy `target/release/kiro` into `Kiro.app/Contents/MacOS/kiro` and run `codesign --force --deep --sign - Kiro.app`.

## Windows (10 / 11)
Uses the built-in Microsoft Edge WebView2 runtime:
```powershell
cargo build --release
```
Output binary: `target\release\kiro.exe`.

## Linux — Arch Linux / Manjaro / EndeavourOS
```bash
sudo pacman -S webkit2gtk-4.1 gtk3 libayatana-appindicator libsecret
cargo build --release
```

## Linux — Debian / Ubuntu / Pop!_OS
```bash
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev libsecret-tools
cargo build --release
```
Output binary: `target/release/kiro`.
