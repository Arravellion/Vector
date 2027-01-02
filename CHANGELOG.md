# Changelog

## 1.7.0

- Prepare visible image thumbnails off the UI thread. Clip hover repaints, reuse source icons while open and keep Windows in charge of dragging.
- Open F8 for position lock, edge snapping, per-monitor placement, saved filters, manual queue controls and collection management.
- Use Ctrl+Shift+P for Paste special. Open F7 then F8 for text and JSON tools. Expand year, month, day, datetime and UUID templates.
- Restore up to three recent deletion groups within a 4 MiB budget. Exclude sensitive clips from undo and batch paste.
- Choose the update interval and defer startup installation. Copy paint timing from Diagnostics and compare idle, hover and drag with Measure-Vector.ps1.

## 1.6.0

- Keep control fades in Light mode. Reuse the drag surface, bound the thumbnail cache to five rows and keep the panel inside the monitor work area.
- Open More on a row to set a history deadline, expand a date or time template or open a web link. View clip details in Inspector.
- Use Ctrl+Shift+Enter for plain text or Ctrl+Shift+Q for a manual queue. Reopen VECTOR in the same destination to advance one clip at a time.
- Keep Favorites in their chosen order when copying a favorite again. Use F2 in Favorites to rename a selected pin.
- Show release details, cancel an active check or download, retry a failure or skip a version. Improve diagnostics and installer feedback.

## 1.5.0

- Resolve updates from the current GitHub repository. Show progress, specific errors, release notes and an install action for verified packages. If an older version reports Check failed, run the new setup manually once.
- Use a temporary update process, release animation buffers after use and reuse the rendered panel during native dragging.
- Animate list changes and undo, smooth hover transitions and respect reduced motion.
- Combine filters with search, label favorites, zoom image previews, merge selected text and format JSON.
- Add optional Ctrl+Alt+1–4 quick paste and delayed recovery checkpoints when encrypted history is enabled.
- Separate private working set, total working set, private bytes and GDI usage in Diagnostics.

## 1.4.0

- Use a logo-only header, title-first history cards, a compact filter and direct choices in Settings.
- Animate only changing controls. Stop hover work while dragging and reuse the native window surface.
- Open Diagnostics with F5 to sample memory and CPU, copy a summary, reconnect or discard preview resources.
- Search by week, app, file extension, repeat count and payload size. Shift-click to select a range and undo recent clears.
- Copy Markdown, join text, export PNGs, pin a selection or copy file paths. Add private sessions, clear on lock and sensitive-text expiry.
- Display installation stages and payload size. Defer scheduled update checks while the panel is open.

## 1.3.0

- Use a single DPI-aware panel with five visible rows, a centered empty state and a compact settings view.
- Keep Filter inside the panel, separate the drag cursor from clickable controls and reuse rendered switches and keycaps.
- Add Alt+1–5, optional fuzzy search, search highlights, pin protection, timed pauses, filtered clearing and clean URL copying.
- Reconnect clipboard notifications and shortcuts after unlock or an Explorer restart.
- Refine setup visuals, summarize the upgrade and recover more reliably from a failed update.

## 1.2.0

- Restore native Windows dragging, reuse the panel image during movement and center new profiles.
- Align the VECTOR header and empty state, show the history count and sharpen the logo, switches, keycaps and thumbnails.
- Fix the Filter cursor and draw dark menus with application and collection filters.
- Add ordered multi-paste, Space preview and named collections. Older versions cannot read pin archives with custom names.
- Reduce resident clipboard buffers and refresh the setup theme and high-DPI logo.

## 1.1.0

- Coalesce panel movement, scale thumbnails to the display and track peak CPU over one-second intervals.
- Reconnect Win + V on Task Manager and Argus focus changes and restore clipboard monitoring after sleep. Windows may still reserve shortcuts in elevated apps.
- Fix the Search hover and shortcut area, add settings switches, improve the empty view and align the filter menu.
- Organize pins into collections, filter by date, transform text and optionally restore encrypted text and images after a normal exit.
- Add same-version repair, a setup window icon and a simpler completion screen. Exercise rollback on a locked file in Windows CI.

## 1.0.0

- Relay becomes VECTOR. The installer preserves the local clipboard profile and startup preference.
- Add the orange V mark, new clipboard controls, category icons, bilingual setup and updated documentation.
- Keep the existing keyboard route active during task-manager transitions. Retry registration after focus settles and show shortcut diagnostics under F5.
- Use the Vector GitHub release channel. Upgrade from Relay manually once if its update check rejects the renamed repository.

## 0.10.0

- Replace the old wizard with a single dark, DPI-aware setup window in English and Indonesian. Review all preferences and upgrade versions together.
- Select unpinned clips, delete them together and undo the last deletion within 10 seconds. Search by source app and ordered letters.
- Drag clips into compatible apps, drop files into Relay and request a larger video thumbnail with F3. Space uses the default player for local videos.
- Release preview buffers on hide, reconnect the fallback shortcut on task-manager transitions and show first-paint timing in diagnostics.
- Validate staged upgrades before deleting old files. Open release notes from the ready update row.

## 0.9.1

- Refresh the guide and README for search, video storage, shortcuts and automatic updates.
- Show the build version in Windows file properties and use it in the update client.
- Ship the Relay MIT license and separate third-party notices with both Windows packages.
- Resume interrupted GitHub publication after API failures and check existing assets before retrying.

## 0.9.0

- Search with a native text field, selection, caret and filter menu. Edit a text copy before pasting with F7.
- Capture file and folder references, supported video streams and links. Load file previews on demand and limit temporary videos to 100 MiB on disk.
- Choose shortcut and startup preferences in the redesigned English and Indonesian per-user installer.
- Installed copies check stable GitHub releases daily by default. Relay verifies the installer checksum and applies the update at the next full start. Portable copies update manually.

## 0.8.0

- Try system registration for Win + V before using the keyboard hook. Elevated apps can still retain the Windows shortcut. Use Ctrl + Alt + V by default as backup.
- Use F5 for a CPU and RAM sample and F6 to reconnect. Automatically reconnect after resume.
- Prioritize the first panel frame, defer compatible PNG decoding and avoid refreshing hidden search results.
- Add a 140 ms entrance, smoother hover, Reduce motion, color swatches and code filters.
- Use Ctrl + Shift + V inside Relay to paste selected text in copy-only mode.

## 0.7.1

- Copy supported DIB and DIBV5 pixels directly into history storage without allocating a full intermediate bitmap.
- Reuse the most recent image after comparing the complete normalized bitmap. Preserve pin decisions made during pending saves.
- Skip stale search filters when new clipboard items arrive while the panel is hidden.

## 0.7.0

- Capture common screenshots, DIBV5 and static PNG ahead of text. Retry busy clipboard reads and skip duplicate notifications.
- Allow 40 MiB per clip and 48 MiB total by default. Lower limits remain available.
- Enable Win + V on fresh profiles and from the installer. Respect Windows animation settings and fit smaller displays.
- Add F3 preview, F4 privacy, Favorites for pinned items, search filters and a manual GitHub update check.
- Refresh the icon and setup screens. Offer startup at sign-in and retry when Relay is running.

## 0.6.0

### Compact panel and language

- Start in Compact mode (347 × 450 at 100% scaling). Select Medium or Large in **F2 → Display → Panel size**.
- Use English by default or switch to Indonesian under **F2 → General → Language**. Existing preferences and the Win + V setting carry over.
- Move the link to Windows clipboard settings to Privacy.

### Controls and performance

- Release the Settings highlight after a click. Keyboard navigation keeps its own focus marker.
- Press **Ctrl + 1** through **Ctrl + 6** to use a visible item. Turn Auto-paste off for copy only.
- Avoid per-label heap allocations for UTF-16 drawing and sample process memory only when requested.

## 0.5.0

### Setup for Windows x64

- Run **Relay-Setup-0.5.0-x64.exe** once, then open Relay from Start. You can delete the installer after setup.
- Exit the old copy first (F2 → Tentang → Keluar dari Relay). Only pinned clips survive exit.
- Setup keeps preferences and pins, updates an existing startup entry, and adds an uninstall option in Windows Settings.
- The portable ZIP remains available. SHA256SUMS.txt covers both downloads.

### Panel

- Remove the outer border and scale the 10 px corner radius with display DPI.
- Separate keyboard focus from hover with an amber marker and distinct row backgrounds.
- Highlight controls immediately without a hover timer. Keep the draggable header and existing Win + V behavior.

## 0.4.0

### Clipboard and performance

- Queue captured clips during pin saves, backups and restores. The queue follows the history count and byte limits, dropping the oldest pending clips first.
- Reuse duplicate payloads and narrow search results as you type.
- Reload app exclusions only when file metadata changes. Keep the last valid list on read errors.

### Windows integration

- Leave an already held V key with Windows when enabling Win + V. Test repeat, release, failed delivery and injected paste handling.
- Embed the multi-size Relay icon in the executable and window class.

## 0.3.0

### Clipboard and shortcuts

- Press **Win + V** once to open Relay and again to hide it. Enable the shortcut in **F2 → Umum → Ganti Win + V**.
- Place the panel near the text caret. Relay falls back to the mouse pointer when the active app does not expose a caret.
- A single-instance guard prevents two simultaneous launches from registering competing shortcuts.

### Interface and performance

- The narrower 416-unit panel scales per monitor and shows context-sensitive keyboard hints.
- Search results are cached. Relay creates up to six image previews on demand and releases drawing resources when the panel closes.
- Pin saves, backups and restores run in the background so the panel can still respond during disk operations.

### Upgrade

- Quit the previous build before replacing Relay.exe. Existing pins and preferences are retained.

## 0.2.4

- Search copied text and images, pin items for later, and paste into the previous app with **Ctrl + Alt + V**.
- Run Relay without a tray icon. Reopen the panel by launching Relay.exe again.
- Download the portable Windows x64 ZIP and verify it with the accompanying SHA-256 checksum.
- Version tags now trigger automated Windows tests, packaging and publication to GitHub Releases.

## 0.2.3

- Ikon dan menu tray dihapus. Jalankan Relay.exe lagi untuk membuka panel, termasuk jika shortcut lain sedang dipakai.
- Tambahkan --settings, --quit dan --background. Argumen startup lama --tray tetap diterima.
- Pisahkan pengalihan Win + V dari pencegahan menu Start. Jika panel Relay menerima permintaan, tombol V ditahan sampai dilepas.
- Tambahkan uji pemilihan panel dan pemeriksaan proses Windows di GitHub Actions.
