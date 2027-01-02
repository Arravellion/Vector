# VECTOR for Windows

A local clipboard manager for 64-bit Windows 10 and 11. It uses Rust and Win32/GDI and is based on the VaultClip functions by awmhathif (MIT). The dark panel uses an orange accent (#FF7733), category icons and monospaced metadata. It does not require a background service, WebView, or .NET.

## VECTOR 1.7.0

- Press F8 on the main panel for tools. Panel behavior lets you lock, center or snap the panel within eight logical pixels of a screen edge. Enable per-monitor placement and drag once on each display. VECTOR remembers up to twelve work areas. A resolution or taskbar change can create a new work area.
- Choose Filter → Properties or Date. Enter a date as YYYY-MM-DD. F8 → Save filter keeps the last five explicitly saved searches for this Windows account using DPAPI. Avoid saving secrets. Open F8 to recall or clear these filters. Select a pin from a named collection to rename or ungroup the collection. Ungrouping keeps the pins.
- Ctrl+Shift+P opens Paste special on eligible items. Choose quotes, Markdown, letter case, a single line, trimmed text or file paths. In F7, F8 shows editing commands. For replacement, type the literal rule old=>new on the first line, followed by the text. Save as clip adds a history entry. Ctrl+Enter pastes your edit.
- New template tokens include {{year}}, {{month}}, {{day}}, {{datetime}} and {{uuid}}. Queue badges show paste order. Drag a queued row onto another to reorder. F8 lets you reverse, pause, skip or end the queue.
- Ctrl+Z holds up to three groups within 4 MiB total for ten seconds after the last deletion. Sensitive, expired and oversized items cannot be restored. Under Privacy, enter an executable name such as example.exe or edit the exclusions file.
- In About → Update options, select 1, 3 or 7 days. A staged installer can wait 24 hours before startup installation. Install now overrides the delay. Preview releases are available manually on GitHub. Automatic updates remain on stable releases.
- Use F5 and copy the diagnostic report for the effective panel DPI, display refresh reading, last paint time and cached drag blits. For a manual comparison run Measure-Vector.ps1 -Mode All -Seconds 20. Follow each five-second cue. Hide the panel for Idle, move the pointer across rows for Hover, then move the header for Drag. Use the same display and history in both builds. The private working set is sampled at the end of each stage. Add -CopyReport to copy the measurements to the clipboard after all stages.

## Existing controls

- Choose Display → Animation → Full, Light or Off. Light keeps control fades and skips panel and list movement. Windows reduced motion takes precedence. Return to Full or Off before downgrading to 1.5.0 so the older settings reader accepts the saved mode.
- Ctrl+Shift+Enter pastes a text clip as plain text. Ctrl+click unpinned clips in order, then press Ctrl+Shift+Q. Press Enter to use the current clip. Open Win+V in the same destination for the next clip. Esc in the panel cancels the manual queue. Changing the target cancels it on reopen. Private sessions, Pause and recognized sensitive clips block this feature. Ctrl+Enter still runs the automatic sequence.
- Right-click or choose ⋯ → History expiry on an unpinned clip. Choose 30 seconds, 1, 5 or 15 minutes, Until exit or Default. A shorter global expiry still applies. Temporary entries stay out of encrypted history. Pinning removes the deadline. Expiry affects VECTOR history only. The Windows clipboard, original files and exports are separate.
- Pin text containing `{{date}}` or `{{time}}` and choose Copy expanded template in the text tools. This uses local time in YYYY-MM-DD and HH:mm format. The template stays unchanged. Open link launches an HTTP or HTTPS address in your default browser.
- Search with #email or #temporary. #sensitive shows recognized items only when masking is disabled. Press F3 to inspect a clip. When source names are enabled, eligible rows can show a live source window icon. A type icon appears if the window no longer supplies an icon. In Favorites, F2 edits the current label. The gear always opens Settings.
- About shows the version and size of a newer release. Hover over Release notes for a summary when available. Cancel requests stop at the next transfer checkpoint. Skip this version removes the staged download after confirmation and suppresses scheduled downloads for that version. A manual check overrides the skip. Transient scheduled check failures get one additional attempt after 15 minutes, deferred while the panel is visible.
- The 0% CPU and 2 MiB private working set goals refer to a hidden, quiet panel with a small history. Use Measure-Vector.ps1 to measure the actual process. Large clipboard payloads, previews and transfers increase resource usage.

- If an older version reports **Check failed**, quit it and install the current release manually once. About checks the stable GitHub release API and displays download progress or a specific failure. If access is limited, wait before retrying. Use Release notes to inspect the published files. Install now requires confirmation. Save important clips first.
- Quick Paste is optional. With the panel hidden, Ctrl+Alt+1 through 4 paste the first matching history entry in these categories — any, favorite, text and image. These shortcuts replace the clipboard and paste directly. Pause, private sessions and recognized sensitive entries prevent this action.
- Combine filters with free text and remove an individual filter from the search field. Right-click for favorite labels, JSON formatting, duplicate-line removal or merging selected text with a separator. Zoom images in Preview.
- List changes animate for about 170 ms at standard display scales. Reduced motion skips them. Dragging uses a cached surface. Diagnostics distinguishes private working set, total working set and committed private memory. An open panel, large clips and active transfers can exceed the 2 MiB idle target.

- Double-click the blank header or logo to center the panel. Native drag uses the last rendered frame. Display lets you hide timestamps and source names or reduce motion.
- F5 opens Diagnostics. Refresh takes a one-second sample while the window is visible. Ctrl+C copies status without clip contents. Reconnect retries the shortcut and a disconnected listener. Release cache drops preview resources. Use the hidden-panel measurement below for idle memory.
- Search with #week (Monday through today), app:chrome, ext:pdf, #duplicate, #large or size:>1mb. Size means the stored text or decoded image payload in binary units. File references are excluded. Duplicate counts last for the current session.
- Shift-click selects a range of unpinned clips. Right-click for Pin selected, Join selected text or Export selection to disk. Ctrl+Z can undo the most recent main-panel clear for up to ten seconds, before another capture or closing the panel.
- Copy as Markdown wraps a link or quotes text. Copy as image reads the first local PNG. Export PNG and bulk export write **unencrypted** files to the data folder under Exports. File selections export path lists. Keep exports private and delete them separately.
- Privacy → Private session clears unpinned history on entry and exit after confirmation. It disables pinning, export, virtual video capture and session saving while enabled. Existing favorites remain available. F4 separately hides the panel content and pauses capture. Neither feature changes Windows clipboard history.
- Clear on lock and 60-second expiry for recognized sensitive text are optional. Both preserve pins. Detection is heuristic. Use Pause or an excluded application for sensitive work.

## Installation and updates

Pin anything important before closing VECTOR via F2 → About → Quit VECTOR. Only pins survive exit by default. Run the same installer version to repair the application files. For the first upgrade from Relay, quit Relay and run the VECTOR installer from https://github.com/Arravellion/Vector/releases/latest. Existing pins and settings stay in the RelayClip profile. Setup installs into `%LOCALAPPDATA%\Programs\Vector`. Uninstall through Windows Settings → Apps. Keep your data unless you want to remove pins and preferences.

Installed copies check GitHub daily by default. Disable this under F2 → About → Auto-update. VECTOR downloads a newer stable setup in the background and checks SHA-256 against SHA256SUMS.txt from the same HTTPS release. This verifies file integrity without a publisher signature. VECTOR verifies the file again and runs setup silently on the next full start. Opening the panel alone does not restart VECTOR. Clipboard contents stay local.

For portable use, extract the ZIP to a permanent folder. Disable startup before moving the portable executable, then re-enable it from its new location.

The setup window combines Win + V, sign-in, desktop shortcut and automatic update preferences. Click the language button to switch languages. Use Tab, Shift+Tab and Space for keyboard navigation. During an upgrade, the left version is installed and the right version is the destination. Setup stages replacement files and restores the previous files if the package verification step fails. This recovery covers installation failures only.

## Panel size and language

The panel uses one layout, about 360 × 400 at 100% scaling. Previous size choices are ignored. Five rows fit above the footer. The panel follows monitor DPI. Choose **F2 → General → Language** to switch between English (default) and Indonesian without restarting.

## Files and videos

VECTOR retains up to 256 paths per copy for local files and folders. Video extensions include MP4, MKV, MOV, AVI, WebM, M4V, WMV, MPEG, MPG, 3GP and TS. Keep the originals in place. Apps that offer a supported virtual video can supply the first matching stream. VECTOR stores temporary videos as unencrypted files under `%LOCALAPPDATA%\RelayClip\VideoCache` with a shared 100 MiB limit. Cleanup removes expired files older than 24 hours on a subsequent sweep. Temporary videos cannot be pinned. A URL stays a link. VECTOR cannot recover video bytes from an app that supplies only a thumbnail or link.

## Search, select and drag

With no selection, Ctrl+Enter uses the highlighted clip and preselects the next non-sensitive clip when you reopen VECTOR in the same target window. A new capture resets this cycle. Right-click text to paste uppercase, lowercase or Markdown.

- Combine filters such as `#video @explorer`. Type `~clpm` for a case-insensitive, ordered match of “Clipboard Manager”. Use the right-click menu to filter by the source program. VECTOR keeps the program name in memory for the session when available. Pins do not persist it.
- Ctrl+click or Ctrl+Space selects an unpinned row. Press Delete to remove the selection or Esc to deselect. Use Ctrl+Z for eligible recent deletions. Undo ends on a new capture, hiding the panel, privacy mode or entering settings. Pinned deletions are permanent.
- Drag a row into an application that accepts the corresponding Windows format. Dragging requests a copy. Drop files from Explorer onto VECTOR to add paths while capture is enabled.
- Press F3 for a larger shell thumbnail when available. With previews enabled, Space opens the selected local video in its default player. VECTOR does not play media in the background or open web links automatically.

## Panel navigation

- Click Search or press Ctrl+F. Use Ctrl+A to select and Ctrl+V to paste a query. Choose a filter or type #video or #file.
- Right-click an item for actions. Press F7 on text to edit a draft. Ctrl+Enter pastes the draft and Esc cancels.

- While VECTOR is open, Ctrl + Shift + V forces plain-text paste of a selected text clip even in copy-only mode. Images are ignored.
- Search with #code or #color for common code prefixes and CSS hex colors. Three, six and eight hex digits are supported. Classification is heuristic.
- Set history capacity and expiration in F2 → Data. Expiry runs at the next due item. Favorites are retained.
- Large PNG-only copies stay compressed when smaller than their bitmap. Thumbnail, preview, paste and pin operations decode on demand. The history budget counts the full bitmap size. VECTOR reads older pin files and backups. Saving converts them to the new format with collection numbers and capture times. Keep a copy of your old pins before downgrading.


- **F3** previews the selected image or the beginning of a text clip. Masked items and disabled thumbnails stay hidden. Press Esc to return.
- **F4** hides the panel contents and pauses capture until you press F4 again or exit VECTOR. The previous pause preference still applies. Windows history remains independent.
- Combine keywords with **#image**, **#text**, **#link** and **#pin**. Tab opens Favorites.
- **F2 → About → Updates** checks immediately. In manual mode, Open takes you to the latest release.
- Panel motion respects Windows animation settings. Full mode uses a 115 ms entrance and an 85 ms fade on dismissal. Paste hides the panel immediately. Choose Display → Animation → Off to skip the transitions.


Pause stops VECTOR from recording new items until you choose Resume. The Favorites tab shows only pinned items. Choose Pin or Unpin to change an item's status. The × on a row deletes the item. The × in the header hides the panel. Open Settings with F2.

An orange line shows keyboard focus. A gray background marks the mouse target. The delete button turns red when the pointer is over it. A click is canceled if the mouse button is released outside the original target.

Test manually at Windows scaling levels of 100%, 125%, and 150%. Move the pointer from Pin to ×, then out of the panel. Drag the title, try releasing a click in the gap, and make sure keyboard navigation still works. The preview uses simulated data and fallback fonts.

## Replace Win + V

1. Choose **Open VECTOR with Win + V** and optionally **Start at sign-in** in setup preferences. Change the shortcut later under F2 → General → Replace Win + V.
2. Close Settings and the panel with Esc twice. In the destination app, press Win + V. The configured backup shortcut remains available.
3. Turn the option off or choose F2 → Tentang (About) → Keluar dari VECTOR (Quit VECTOR) to restore the Windows Win + V shortcut. A saved, enabled option is applied again while VECTOR is running. Enable Mulai bersama Windows (Start with Windows) if you want it to start automatically.

VECTOR does not change Windows history settings, shortcut registry entries, or the Explorer process. Windows Clipboard History may still record copies separately. The Windows Clipboard row in Privacy opens the Windows settings page. Do not enable another Win + V mapping at the same time.

VECTOR first asks Windows for exclusive registration of Win + V. Windows reserves Win shortcuts and may refuse. In that case VECTOR uses its keyboard hook. The two input paths are mutually exclusive. F5 shows the configured route (Hotkey, Hook or Off), working set and a one-second CPU sample. This reports registration state, not proof that another window will pass keystrokes. The time in milliseconds beside the shortcut route measures handling the open message through the first paint request. It excludes input queue time, display latency and the rest of the animation. F6 reconnects on demand. VECTOR also reconnects once after resume.

In hook mode, VECTOR retries registration after focus settles when entering or leaving Task Manager or Argus. The current hook remains available until a replacement succeeds. F5 distinguishes a manager launch via Win + V from the backup shortcut. This uses foreground events. VECTOR runs as the current user. Task Manager, Argus or other elevated windows may still receive the Windows shortcut. Use your configured backup (Ctrl + Alt + V by default) to open VECTOR. If automatic paste is blocked, use Ctrl + C in VECTOR and Ctrl + V in the target window. VECTOR does not request UIAccess or change UAC.

In hook mode a dedicated thread waits for Windows messages without polling. The WH_KEYBOARD_LL hook processes physical Windows-key and V transitions. It does not record typing. The code ignores synthetic input, skips combinations with Ctrl, Shift, or Alt, and holds repeated input until V is released. Like VaultClip, VECTOR sends a pair of virtual 0xE8 key events to avoid opening Start. After a message successfully enters VECTOR's queue, the V key is not passed to Windows, even if sending 0xE8 fails. If the message cannot enter the queue, the shortcut is passed to Windows. Apps with higher privileges or other mapping tools may affect the result.

Test with Notepad, Task Manager, Argus, then Notepad again. Switch directly between managers and test Win + V immediately and again after one second. Press F5 after opening with the backup shortcut if Windows wins. Repeat after sleep and copy a fresh screenshot. Check the left and right Win keys, hold V, release Win before V, and then try Ctrl + V, Win alone, and Win + E. Make sure only one panel appears, Start does not open after the combination, the setting remains saved after restarting, and the built-in Win + V shortcut works again after exiting. Compare Measure-Vector.ps1 with the option both enabled and disabled.

## Position and settings

New profiles open centered on the active monitor. Upgrading keeps the saved position mode. Choose F2 → Display → Panel position → Centered to change it. Drag the VECTOR header to reposition the panel. After releasing, the panel saves its position and uses Terakhir (Last position) mode. Press F2 or click Settings, then Tampilan (Display), to choose Dekat kursor (Near cursor) or Tengah layar (Center screen). Reset position places the panel in the center of the active monitor. If a monitor is disconnected, the position is limited to the available work area. The panel follows monitor DPI.

Click a row to change an option. Tab or the left and right arrow keys move between categories. ↑ and ↓ select a row, Enter changes an option, and Esc goes back. Settings are saved immediately to %LOCALAPPDATA%\RelayClip\settings.dat.

- Umum (General) — four global shortcut options, automatic paste, background startup through the current Windows account's Run entry, system sounds, Pause and language. Shortcuts that are already in use are skipped when you change the option.
- Privasi (Privacy) — open Windows clipboard settings, hide selected previews, choose which formats are recorded, or edit exclude.txt (UTF-8, one executable name per line, save it, then reopen the panel). Clear commands are under Data. Filtering depends on identifying the source app. Masking does not prevent recording or pasting.
- Data — 10, 20, or 25 items; 4, 8, 16 or 48 MiB total, with 1, 4, 8, 16 or 40 MiB per copy; and expiration after 15 minutes, 1 hour, 12 hours, or never. The smallest limit applies. Options that would affect pinned items are skipped.
- Cadangan lokal (Local backup) — save encrypted pins to pins.backup in the data folder. Restore replaces the entire active history. Use the same Windows account on the same computer. Backups remain after Hapus semua item (Clear all items). Delete the backup file too if it is no longer needed.
- Tampilan (Display) — position, behavior when focus changes, always-on-top, RAM samples, and thumbnails. The focus behavior and always-on-top options can be set separately. Settings remain open when focus changes.
- Tentang (About) — version, update checks, automatic updates, release notes, Diagnostics, data folder and exit. Previews are simulations with example data. RAM values shown in images are not measurements.

## Using VECTOR

1. Launch VECTOR from Start. For the portable ZIP, extract it first and open Vector.exe. Close the panel with Esc. VECTOR continues running without a tray icon. Run Vector.exe again to reopen the panel.
2. Copy text, an image or a file. Press Win+V in the destination app or use your configured backup shortcut. If another app uses the shortcut, run Vector.exe --settings to change it.
3. Type to search. Select an item with the arrow keys, mouse wheel, Home, or End. Click the row or press Enter to paste. If VECTOR cannot return focus or the destination app is running as administrator, paste manually with Ctrl+V.
4. Click Pause to stop recording. To quit, press F2 → Tentang (About) → Keluar dari VECTOR (Quit VECTOR) or run Vector.exe --quit. For an installed copy, uninstall via Windows Settings → Apps. To remove a portable copy, disable Mulai bersama Windows (Start with Windows), quit VECTOR, and delete the program folder. Pinned items are stored separately.

| Key | Action |
|---|---|
| Alt+1 through Alt+5 or Ctrl+1 through Ctrl+5 | Use the corresponding visible row in the current list. Auto-paste off means copy only. |
| Ctrl+C | Copy an item without pasting it |
| Ctrl+P | Pin or unpin an item |
| Tab | Switch between history and pins |
| Ctrl+L | Clear the search |
| Delete or × on a row | Delete an item directly, including pinned items |
| Clear history, then confirm | Delete all regular items, including items outside the search results |

## Filter and controls

- Click Filter, select a category on the left and choose a value on the right. The current filter has a check mark. Use arrow keys and Enter or scroll through longer lists. Esc or a click outside dismisses the menu. All clears filters and search text.
- F2 → General → Fuzzy search matches letters in order. The orange highlight marks the first contiguous search term visible on a row.
- Right-click Pause for 5, 15 or 30 minutes. A temporary pause ends on restart. Right-click Clear history to remove unpinned items by type or age. Confirm the same choice again. This affects the full history.
- F2 → Privacy → Pin lock prevents deleting pinned clips and replacing them through a restore. Unpin first to delete one.
- F2 → Display → Reset defaults restores layout, search, sound, auto-paste and history limits. It keeps startup, language, keyboard bindings, privacy choices and update preferences.
- Copy clean URL removes common tracking fields such as utm_source and fbclid only when requested. Confirm that the resulting URL works before sharing.
- Normal copies of identical data move the existing clip to the top and keep its collection. The panel briefly confirms new copies while visible.

## Collections and quick actions

- Right-click a clip and choose **Pin to named collection**. Enter a name using 1–24 ASCII letters, digits, underscores or hyphens. Reuse the name to group more pins. Search **+proj** by prefix or **+=project** for an exact match. Names are saved with the encrypted pins. The last removed pin removes the collection. Versions before 1.2 cannot read archives containing custom names. Adding favorite labels uses the VCP4 pin format. Keep a copy of pins.bin before labeling if you may go back to 1.4.0.
- **Filter → Applications** lists sources available in the current session. **Filter → Collections** lists custom names. Both menus hide masked sources and appear only when populated.
- Press **Space** outside the editor to preview. Press Esc to return. Inside Search, spaces separate search terms.
- Select unpinned items with Ctrl+click in the desired order. Press **Ctrl+Enter** to request consecutive pastes into the previous window. The next paste waits 300 ms and stops if focus or the clipboard changes. Slow applications may miss items. The last copied item stays on the clipboard. Test with non-sensitive data first.


Right-click a row to pin it to Work, Personal or Ideas. Removing a collection keeps the pin. Unpinning removes the collection. Combine **#work**, **#personal** or **#ideas** with **#today**, **#yesterday** or **on:YYYY-MM-DD** in local time. Old pins without dates use their import time. The right-click menu supports plain-text paste and copying trimmed, uppercase or lowercase text.

## Limits and privacy

- **F2 → Data → Encrypted history** is off by default. When enabled, changes schedule a recovery checkpoint after 2.5 seconds of inactivity. An interruption before writing can lose changes. Each checkpoint or normal exit saves up to 4 MiB of unpinned text and bitmap data, newest first, in history.bin using Windows DPAPI. File paths, video items and text flagged sensitive are excluded. Images and unrecognized secrets can still contain private data. Use Pause before copying secrets.
- On launch VECTOR reads the snapshot, applies your size and age limits, and removes the snapshot. Disabling the option removes the snapshot too. Forced termination does not save a new snapshot.

- Monitoring starts when the app opens. The limits are 25 items and 48 MiB of combined raw data. Labels, temporary buffers, and Windows memory are outside these limits. A full pin store can prevent new items from being added.
- VECTOR supports Unicode text up to 65,536 UTF-16 units and static PNG and common 24/32-bit DIB and DIBV5 images. Images take priority over text. VECTOR pastes images as BI_RGB bitmaps. Transparency may change. The default 40 MiB per item fits a 3840 × 2160 screenshot. A lower custom limit still applies. Large images and other formats may be skipped. Pasting uses one format, so rich text formatting is lost.
- Regular history is lost by default when the process exits. Pins are encrypted with Windows DPAPI for the active account and stored in %LOCALAPPDATA%\RelayClip\pins.bin. Delete the data folder while VECTOR is stopped to remove pins. Old VaultClip archives are not migrated.
- VECTOR checks Windows exclusion markers and some password-manager process names. Secrets copied from other sources may still be recorded. Use Pause before copying a secret. Cleanup applies only inside VECTOR. Windows Clipboard, Win+V history, and system sync are separate.
- The panel cannot be locked. Avoid copying sensitive content while capture is enabled.

## Verification

Use stable Rust for Windows x64 and MSVC Build Tools with the Windows SDK. Run the commands from the project directory.

~~~powershell
cargo test --locked
cargo build --release --locked
~~~

The local executable is written to target\release\vector-clip.exe. The Windows workflow includes DPAPI tests. GitHub Actions builds the release with MSVC and tests installation, reinstallation and removal.

Test manually with Notepad, Paint and File Explorer. Copy an MP4, search #video and paste into a different folder. Check Unicode text and image pasting, search, Pause, and cleanup. Pin one item, quit VECTOR, and open it again. Only pinned items should remain.

In the portable ZIP or source repository, run the following script from PowerShell while the panel is hidden, then repeat it while dragging the header continuously for the same interval. Compare AvgCpuPercent and PeakCpuPercent1s. Test images separately. CPU use is normalized against the number of logical processors. The RAM peak comes from samples taken once per second. Compare private working set with the same metric in Task Manager. Total working set includes shared pages and private commit includes nonresident pages. Take a fresh baseline after startup activity settles, then repeat with the same clipboard history and scaling.

~~~powershell
.\Measure-Vector.ps1 -Seconds 30
~~~

## Windows position test

Drag the panel to a second monitor and release it. Press Esc and open the panel again. Quit and restart VECTOR to check whether the position is saved. Disconnect the second monitor and reopen the panel. Also test cursor mode, center-screen mode, focus behavior, backup restore with sample data, and startup at sign-in. Local tests cover position calculations and serialization. Dragging, hotkeys, startup, DPAPI, and actual RAM/CPU use still need direct testing on Windows.

## No-tray controls

Run Vector.exe again to open the active instance. The --settings argument opens Settings, --quit stops VECTOR, and --background starts VECTOR in hidden mode. The older --tray argument is only an alias for --background. Old startup entries continue to work if the executable location is unchanged. Before testing, close VaultClip and older VECTOR versions.

For a portable copy, compare `Get-FileHash .\Vector.exe -Algorithm SHA256` with SHA256SUMS in the extracted folder. For the installer, compare the downloaded setup file with its entry in SHA256SUMS.txt from the same release. The binaries are unsigned.

## License and notices

Both packages include LICENSE for VECTOR and THIRD-PARTY-NOTICES.txt for upstream code and dependencies.
