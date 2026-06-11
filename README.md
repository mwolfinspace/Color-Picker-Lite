<div align="center">
  <img src="icon.svg" width="96" height="96" alt="Color Picker Lite logo">
  <h1>Color Picker Lite</h1>
  <p><b>A lightweight Windows color picker — pure Win32 API, sub-200KB, zero dependencies beyond the OS.</b></p>

  <p>
    <a href="https://github.com/mwolfinspace/Color-Picker-Lite/releases/tag/v1.0.0">
      <img src="https://img.shields.io/badge/release-v1.0.0-blue?style=flat-square" alt="Release">
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/license-MIT-green?style=flat-square" alt="License">
    </a>
    <a href="https://github.com/mwolfinspace/Color-Picker-Lite/releases">
      <img src="https://img.shields.io/github/downloads/mwolfinspace/Color-Picker-Lite/total?style=flat-square" alt="Downloads">
    </a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-blue?style=flat-square" alt="Platform">
    <img src="https://img.shields.io/badge/Rust-2021+-orange?style=flat-square" alt="Rust">
    <img src="https://img.shields.io/badge/size-187%20KB-brightgreen?style=flat-square" alt="Size">
  </p>
</div>

---

## Features

- **Global hotkey** — `Win+Shift+C` activates the picker from anywhere
- **GDI loupe** — 10× zoom preview with crosshair reticle and center-pixel highlight
- **Color formats** — Hex (`#FF0000` or `FF0000`), RGB, HSL, CMYK — configurable in Settings
- **Clipboard** — clicked color is instantly copied to your clipboard
- **System tray** — runs quietly in the notification area; right-click for menu
- **Balloon notification** — confirms each pick with a toast bubble
- **Settings dialog** — choose color format, toggle sound, toggle `#` prefix, enable auto-start
- **Auto-start** — optionally launch with Windows via registry `Run` key
- **High-DPI aware** — per-monitor DPI scaling via `DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2`
- **Zero CPU** when idle — timer-based message pump, no busy loops

## Download

Grab the latest executable from the [Releases page](https://github.com/mwolfinspace/Color-Picker-Lite/releases).

> No installer required — just download and run. The `.exe` is ~187 KB and fully self-contained.

## Usage

| Action | Result |
|--------|--------|
| `Win+Shift+C` | Activate the color picker loupe |
| Left-click | Capture color under cursor → copy to clipboard |
| Right-click | Cancel picking |
| `Esc` | Cancel picking |
| Tray icon left-click | Activate the color picker |
| Tray icon right-click | Open context menu (Activate, Settings, Exit) |

### Settings

Right-click the tray icon → **Settings** to configure:

- **Color Format** — Hex, RGB, HSL, or CMYK
- **Include `#` in HEX** — toggle the `#` prefix on HEX output
- **Play sound** — beep on each color pick
- **Auto-start with Windows** — add/remove from startup list

## Build from Source

```powershell
git clone https://github.com/mwolfinspace/Color-Picker-Lite.git
cd Color-Picker-Lite
cargo build --release
```

The compiled binary will be at `target/release/color-picker-lite.exe`.

### Prerequisites

- [Rust](https://www.rust-lang.org/) (edition 2021)
- Windows 10 or 11 (x64)

## Technical Notes

- Built entirely with the [`windows`](https://crates.io/crates/windows) crate — no external UI frameworks
- Sub-200 KB executable, typically ~6–8 MB working set
- GDI resources (HDC, HBITMAP) are released immediately after use
- Settings are stored thread-safe behind a `Mutex<Config>`; only the auto-start preference touches the registry

## License

[MIT](LICENSE) — Copyright &copy; 2026 Phu Nguyen Duong Thanh
