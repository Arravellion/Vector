[![Relay — Download the latest stable release for Windows x64](docs/relay-header.svg)](https://github.com/VFadhila97/Relay/releases/latest)

[![GitHub Actions](https://img.shields.io/github/actions/workflow/status/VFadhila97/Relay/windows.yml?branch=main&style=flat-square&label=build&labelColor=25282d)](https://github.com/VFadhila97/Relay/actions/workflows/windows.yml)
[![Latest stable version](https://img.shields.io/github/v/release/VFadhila97/Relay?style=flat-square&label=release&labelColor=25282d&color=615d00)](https://github.com/VFadhila97/Relay/releases/latest)
[![Total release asset downloads](https://img.shields.io/github/downloads/VFadhila97/Relay/total?style=flat-square&label=asset%20downloads&labelColor=25282d&color=38414a)](https://github.com/VFadhila97/Relay/releases)
[![MIT license](https://img.shields.io/badge/license-MIT-38414a?style=flat-square&labelColor=25282d)](LICENSE)

**Relay** keeps copied text and images within reach. Press **Ctrl + Alt + V**, type to search, then press **Enter** to paste into the app you were using.

![Relay history and settings panels with sample clipboard entries](docs/Panel.png)

[View all panels](docs/Preview.png) · [User guide (Indonesian)](docs/GUIDE.md) · [Release notes](https://github.com/VFadhila97/Relay/releases)

## 01 // Quick start

1. Open the [latest stable release](https://github.com/VFadhila97/Relay/releases/latest). Download the **win64 ZIP** and **SHA256SUMS.txt** under **Assets**.
2. Verify the ZIP, extract it to a permanent folder, then run **Relay.exe**.
3. Copy text or an image. Switch to the destination app and open Relay with **Ctrl + Alt + V**.

Relay runs in the background without a tray icon. Launch **Relay.exe** again to reopen the panel. To quit, choose **F2 → Tentang → Keluar dari Relay**.

<details>
<summary>Verify the portable ZIP in PowerShell</summary>

Run this in the folder containing both downloads.

```powershell
$hash, $zip = (Get-Content .\SHA256SUMS.txt -Raw).Trim() -split '\s+', 2
if ((Get-FileHash -LiteralPath $zip -Algorithm SHA256 -ErrorAction Stop).Hash -ne $hash) {
    throw 'Checksum mismatch. Download the ZIP again.'
}
Write-Output 'SHA-256 verified'
```

</details>

## 02 // Keyboard controls

| Keys | Action |
| --- | --- |
| **Ctrl + Alt + V** | Toggle the clipboard panel |
| **↑ / ↓** · **Enter** | Select an item and paste it |
| **Ctrl + C** | Copy the selected item without pasting |
| **Ctrl + P** · **Tab** | Toggle a pin or switch between history and pinned items |
| **Ctrl + L** · **Esc** | Clear the search or dismiss the panel |
| **F2** | Open settings |

**Prefer Win + V?** Enable **F2 → Umum → Ganti Win + V**. Turn it off or quit Relay to restore the Windows shortcut. Windows clipboard history and sync remain independent.

Drag the header to save a position. Under **Tampilan**, choose the last position, the mouse pointer, or the center of the screen.

## 03 // Local storage

- **Session history** holds up to 25 items or 16 MiB of clipboard data. Unpinned items disappear when Relay exits.
- **Pins and backups** use Windows DPAPI under your Windows account. Relay stores them in `%LOCALAPPDATA%\RelayClip`.
- **Supported formats** include Unicode text and 24/32-bit DIB images. Rich text is captured as plain text when available.
- **Pause** stops new captures in Relay. Use it before copying sensitive information. Preview masking alone does not prevent storage.

## 04 // Build

Use stable Rust with the x64 MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\relay-clip.exe
```

[GitHub Actions](.github/workflows/windows.yml) tests and builds Relay on Windows. Pushing a version tag such as `v1.2.3` publishes a portable ZIP and its SHA-256 checksum. Tags such as `v1.2.3-rc.1` publish prereleases.

---

**RELAY** · [VFadhila97](https://github.com/VFadhila97) · [MIT License](LICENSE)