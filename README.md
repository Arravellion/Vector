[![Relay — Download the latest stable release for Windows x64](docs/relay-header.svg)](https://github.com/VFadhila97/Relay/releases/latest)

[![GitHub Actions](https://img.shields.io/github/actions/workflow/status/VFadhila97/Relay/windows.yml?branch=main&style=flat-square&label=build&labelColor=25282d)](https://github.com/VFadhila97/Relay/actions/workflows/windows.yml)
[![Latest stable version](https://img.shields.io/github/v/release/VFadhila97/Relay?style=flat-square&label=release&labelColor=25282d&color=615d00)](https://github.com/VFadhila97/Relay/releases/latest)
[![Total release asset downloads](https://img.shields.io/github/downloads/VFadhila97/Relay/total?style=flat-square&label=asset%20downloads&labelColor=25282d&color=38414a)](https://github.com/VFadhila97/Relay/releases)
[![MIT license](https://img.shields.io/badge/license-MIT-38414a?style=flat-square&labelColor=25282d)](LICENSE)

**Relay** keeps copied text, images, files and supported videos within reach. Press **Win + V**, type to search, then press **Enter** to paste into the app you were using.

![Relay history and settings panels with sample clipboard entries](docs/Panel.png)

[View all panels](docs/Preview.png) · [User guide](docs/GUIDE.md) · [Release notes](https://github.com/VFadhila97/Relay/releases)

## 01 // Quick start

1. Exit any running copy using **F2 → About → Quit Relay**. Only pinned items survive exit.
2. Open the [latest stable release](https://github.com/VFadhila97/Relay/releases/latest). Download **Relay-Setup-…-x64.exe** and **SHA256SUMS.txt**. Verify the file, then run setup. Relay installs in `%LOCALAPPDATA%\Programs\Relay`. Launch it from Start and delete the downloaded installer. For portable use, extract the win64 ZIP to a permanent folder and keep it there.
3. Copy text or an image. Switch to the destination app and open Relay with **Ctrl + Alt + V**.

Installed copies check GitHub daily, verify the release checksum and install updates at the next full start. Manage this in **F2 → About → Auto-update**. Portable copies update manually.

Relay runs in the background without a tray icon. Launch **Relay.exe** again to reopen the panel. To quit, choose **F2 → About → Quit Relay**.

<details>
<summary>Verify your download in PowerShell</summary>

Run this in the folder containing both downloads.

```powershell
$file = Read-Host 'Downloaded filename (including extension)'
$hash = Get-Content .\SHA256SUMS.txt | ForEach-Object {
    $digest, $name = $_ -split '\s+', 2
    if ($name -eq $file) { $digest }
}
if (!$hash -or (Get-FileHash -LiteralPath $file -Algorithm SHA256 -ErrorAction Stop).Hash -ne $hash) {
    throw 'Missing or mismatched checksum.'
}
Write-Output 'SHA-256 verified'
```

</details>

## 02 // Keyboard controls

| Keys | Action |
| --- | --- |
| **Ctrl + Alt + V** | Toggle the clipboard panel |
| **↑ / ↓** · **Enter** | Select an item and paste it |
| **Ctrl + 1–6** | Use a visible row, counting from the top of the panel |
| **Ctrl + C** | Copy the selected item without pasting |
| **F3** · **F4** | Preview a clip or toggle privacy mode |
| **Ctrl + P** · **Tab** | Toggle a pin or switch between history and pinned items |
| **Ctrl + F** · **F7** | Search with #video or #file · edit text before pasting |
| **Ctrl + L** · **Esc** | Clear the search or dismiss the panel |
| **F2** | Open settings |

**Win + V** is enabled on fresh profiles. For existing profiles, select the Win + V option in Setup or enable **F2 → General → Replace Win + V**. Turn it off or quit Relay to restore the Windows shortcut. Windows clipboard history and sync remain independent.

Drag the header to save a position. **F2 → Display → Panel size** cycles through Compact (default), Medium and Large. **F2 → General → Language** switches between English and Bahasa Indonesia immediately.

## 03 // Local storage

- **Session history** holds up to 25 items or 48 MiB of clipboard data. Unpinned items disappear when Relay exits.
- **Pins and backups** use Windows DPAPI under your Windows account. Relay stores them in `%LOCALAPPDATA%\RelayClip`.
- **Supported formats** include Unicode text and static PNG and 24/32-bit DIB or DIBV5 images. Rich text is captured as plain text when available.
- **Pause** stops new captures in Relay. Use it before copying sensitive information. Preview masking alone does not prevent storage.

## 04 // Build

Use stable Rust with the x64 MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\relay-clip.exe
```

[GitHub Actions](.github/workflows/windows.yml) tests and builds Relay on Windows. Pushing a version tag such as `v1.2.3` publishes a per-user installer, portable ZIP and SHA-256 checksums. Tags such as `v1.2.3-rc.1` publish prereleases.

---

**RELAY** · [VFadhila97](https://github.com/VFadhila97) · [MIT License](LICENSE)