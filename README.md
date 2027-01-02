[![VECTOR — Download the latest stable release for Windows x64](docs/Vector-header.svg)](https://github.com/Arravellion/Vector/releases/latest)

[![GitHub Actions](https://img.shields.io/github/actions/workflow/status/Arravellion/Vector/windows.yml?branch=main&style=flat-square&label=build&labelColor=25282d)](https://github.com/Arravellion/Vector/actions/workflows/windows.yml)
[![Latest stable version](https://img.shields.io/github/v/release/Arravellion/Vector?style=flat-square&label=release&labelColor=25282d&color=C34F17)](https://github.com/Arravellion/Vector/releases/latest)
[![Total release asset downloads](https://img.shields.io/github/downloads/Arravellion/Vector/total?style=flat-square&label=asset%20downloads&labelColor=25282d&color=38414a)](https://github.com/Arravellion/Vector/releases)
[![MIT license](https://img.shields.io/badge/license-MIT-38414a?style=flat-square&labelColor=25282d)](LICENSE)

# VECTOR

**v1.7.0** · Press **F8** for clipboard tools, panel controls and saved filters. Try **Ctrl+Shift+P** for Paste special. Choose **Display → Animation → Light** for control fades without panel or list motion. Use **⋯** to set a history deadline or expand a template. See [what changed](CHANGELOG.md).

Double-click the logo area to center the panel. Press **F5** to inspect clipboard and shortcut status. Use **Shift+click** for a range or **Ctrl+Z** to restore a recent clear.

The panel opens centered on new profiles and follows display scaling. Filter by type, date, collection or source without leaving the panel. Right-click Pause to set a timer or Clear history to choose what to remove. Drag the header to move the panel. Filter clips by application, or right-click a clip and choose **Pin to named collection**. Find your collection with **+project**.

Right-click a clip to pin it to Work, Personal or Ideas. Search with **#work #today**, **#yesterday** or **on:2027-01-01**. Text actions copy a trimmed, uppercase or lowercase version without changing the original.

Try **#week app:chrome**, **ext:pdf**, **#duplicate** or **size:>1mb**. See the [guide](docs/GUIDE.md) for export formats and privacy controls.

**Win + V** opens your clipboard history on Windows 10 and 11 x64. Type to search, select a match and press **Enter** to paste it into the previous app.

[Download for Windows](https://github.com/Arravellion/Vector/releases/latest) · [User guide](docs/GUIDE.md) · [Changelog](CHANGELOG.md)

- **General → Fuzzy search** enables ordered matching. **Privacy → Pin lock** protects favorites from deletion.
- Right-click a web address and choose **Copy clean URL** to remove common tracking parameters. The original clip stays unchanged.

## 01 // Install

**Moving from Relay?** Pin important clips, quit Relay, then run the [Vector x64 installer](https://github.com/Arravellion/Vector/releases/latest). Setup recognizes the standard per-user installation. It shares the existing `RelayClip` profile for encrypted pins, backups and preferences. Older portable copies need to be closed before opening VECTOR.

1. Download the x64 setup and `SHA256SUMS.txt` from the same release. Verify the installer before opening it.
2. If VECTOR is running, pin important clips and choose **F2 → About → Quit VECTOR**. By default, unpinned history ends with the session. Run the same installer again to repair installed files.
3. Run setup. Choose **Open with Win + V**, sign-in behavior and desktop shortcut. Setup installs under `%LOCALAPPDATA%\Programs\Vector` for the current user.

| Package | Updates |
| --- | --- |
| Installer | Checks GitHub every 1, 3 or 7 days. The default is daily. A verified update installs the next time VECTOR starts after a full exit. |
| Portable ZIP | Extract to a permanent folder. Quit VECTOR before replacing files manually. |

Manage updates under **F2 → About → Auto-update**. If Relay or VECTOR 1.4.0 reports **Check failed**, quit it and run the latest installer manually once. The old updater can reject the new GitHub address. The SHA-256 file verifies integrity against the same release. The binaries are unsigned.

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

## 02 // Search and paste

| Filter | What VECTOR keeps |
| --- | --- |
| `#text` · `#link` · `#code` · `#color` | Plain text, links, code snippets and hex colors |
| `#image` | Screenshots and supported PNG, DIB and DIBV5 images |
| `#file` | References to files and folders. Keep originals in place. |
| `#video` | Recognized video paths, supported temporary video streams and links with video extensions |

Try `@explorer #video` for Explorer videos or `~clpm` to find “Clipboard Manager” by letters in order. Use `#video capture` to narrow the results. If a browser or chat app shares only a link or thumbnail, VECTOR retains the available data. It cannot retrieve the video from that link.

## 03 // Keyboard controls

| Keys | Action |
| --- | --- |
| **Ctrl + Alt + V** | Default backup shortcut for elevated windows or shortcut conflicts |
| **↑ / ↓** · **Enter** | Select an item and paste it |
| **Alt + 1–5** · **Ctrl + 1–5** | Use a visible row, counting from the top of the panel |
| **Ctrl + C** | Copy the selected item without pasting |
| **F3** · **F4** | Preview a clip or toggle privacy mode |
| **Ctrl + P** · **Tab** | Toggle a pin or switch between history and pinned items |
| **Ctrl + F** · **F7** | Search with #video or #file · edit text before pasting |
| **Ctrl + L** · **Esc** | Clear the search or dismiss the panel |
| **Ctrl + click** · **Ctrl + Space** | Select unpinned rows |
| **Delete** · **Ctrl + Z** | Remove selected rows · undo up to three recent deletions within 10 seconds (4 MiB total, excludes sensitive items) |
| **Space** or **F3** | Preview a clip outside the search field |
| **Ctrl + Enter** | Paste selected clips in selection order |
| **F3** then **Space** | Play a local video using its associated Windows player |
| **Ctrl + Shift + Enter** | Paste plain text |
| **Ctrl + Shift + Q** | Queue selected items, then press Enter and reopen with Win + V for the next item |
| **F2** | Rename a selected favorite in Favorites, otherwise open Settings |
| **F5** · **F6** | Open Diagnostics and sample CPU and RAM · reconnect shortcuts |
| **Ctrl + Enter** · **Esc** | Paste an edited draft · cancel editing |

**Win + V** is enabled on fresh profiles. For existing profiles, select the Win + V option in Setup or enable **F2 → General → Replace Win + V**. Turn it off or quit VECTOR to restore the Windows shortcut. If Windows handles the shortcut in an elevated app, use **Ctrl + Alt + V** and press **F5** to check the input route. Automatic paste into elevated windows may also be blocked.

Drag a clip to a compatible window to copy it. Drop files onto the open panel to add their paths. Drag the header to save a position. The panel uses one size, approximately 360 × 400 at 100% scaling, with five visible rows. **F2 → General → Language** switches between English and Bahasa Indonesia immediately.

## 04 // Local storage

- **Session history** holds up to 25 items or 48 MiB of clipboard data. Unpinned items disappear on exit by default. **F2 → Data → Encrypted history** optionally restores up to 4 MiB of eligible text and images after a clean exit or from the last recovery checkpoint. Review [privacy limits](docs/GUIDE.md#limits-and-privacy) before enabling it.
- **Pins and backups** use Windows DPAPI under your Windows account. VECTOR stores them in `%LOCALAPPDATA%\RelayClip`.
- **Temporary videos** share a separate 100 MiB disk cache in `%LOCALAPPDATA%\RelayClip\VideoCache`. These files are unencrypted. Cleanup removes files older than 24 hours on a subsequent sweep.
- **History limits** cover clipboard data only. Use F5 to sample actual process memory. Windows clipboard history and sync have separate settings.
- **Pause** stops new captures in VECTOR. Use it before copying sensitive information. Preview masking alone does not prevent storage.

## 05 // Build

Use stable Rust with the x64 MSVC toolchain, Visual Studio C++ Build Tools, and the Windows SDK. The installer additionally uses MinGW-w64 and NSIS. The setup window runs only during installation and removal.

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\vector-clip.exe
```

[GitHub Actions](.github/workflows/windows.yml) tests and builds VECTOR on Windows. Pushing a version tag such as `v1.2.3` publishes a per-user installer, portable ZIP and SHA-256 checksums. Tags such as `v1.2.3-rc.1` publish prereleases.

## 06 // License and credits

VECTOR is distributed under the [MIT License](LICENSE). Clipboard functionality builds on VaultClip by awmhathif. Both packages include [third-party notices](THIRD-PARTY-NOTICES.txt).

---

**VECTOR** · [Arravellion](https://github.com/Arravellion) · [MIT License](LICENSE)
