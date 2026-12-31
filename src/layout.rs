const BG: u32 = 0x141619;
const INK: u32 = 0x0b0c0e;
const WHITE: u32 = 0xf3f4f3;
const SUB: u32 = 0xadb1b7;
const YELLOW: u32 = 0xffd633;
const EDGE: u32 = 0x323539;
const ACTIVE: u32 = 0x24292f;
fn rows(a: &App, i: usize) -> (&'static str, &'static str, String) {
    let tr = |en, id| a.p.tr(en, id);
    let v = &a.p.v;
    let on = |b: bool| {
        if b {
            tr("On", "Aktif")
        } else {
            tr("Off", "Nonaktif")
        }
        .to_string()
    };
    match i {
        31 => (
            tr("Language", "Bahasa"),
            tr("Switch instantly", "Langsung berubah"),
            if a.p.indonesian {
                "Indonesia"
            } else {
                "English"
            }
            .into(),
        ),
        32 => (
            tr("Panel size", "Ukuran panel"),
            tr("Click to change size", "Klik untuk ganti ukuran"),
            [
                tr("Compact", "Ringkas"),
                tr("Medium", "Sedang"),
                tr("Large", "Besar"),
            ][a.p.panel_size]
                .into(),
        ),
        0 => (
            tr("Global shortcut", "Shortcut global"),
            tr("Cycle available shortcuts", "Pilih shortcut yang tersedia"),
            SHORTCUTS[v[0]].into(),
        ),
        1 => (
            "Auto-paste",
            tr("Copy only when off", "Saat off, hanya copy"),
            on(v[1] == 0),
        ),
        2 => (
            tr("Start with Windows", "Jalankan saat login"),
            tr("Run in the background", "Aktif di background"),
            on(v[2] == 1),
        ),
        3 => (
            tr("Notification sound", "Suara saat copy"),
            tr("Play on new clips", "Saat item baru masuk"),
            on(v[3] == 1),
        ),
        4 => (
            tr("Pause history", "Jeda riwayat"),
            tr("Ignore new clips", "Abaikan salinan baru"),
            on(a.paused),
        ),
        5 => (
            tr("Replace Win + V", "Ganti Win + V"),
            tr("F6  Reconnect shortcut", "F6  Sambungkan ulang"),
            if v[5] == 0 {
                on(false)
            } else {
                shortcut::mode().into()
            },
        ),
        30 => (
            tr("Windows clipboard", "Clipboard Windows"),
            tr("Manage history and sync", "Atur riwayat dan sinkronisasi"),
            tr("Open  ↗", "Buka  ↗").into(),
        ),
        6 => (
            tr("Mask sensitive text", "Samarkan teks sensitif"),
            tr("Hide codes and tokens", "Sembunyikan kode dan token"),
            on(v[6] == 0),
        ),
        7 => (
            tr("Capture text", "Simpan teks"),
            tr("Include links and code", "Termasuk link dan kode"),
            on(v[7] == 0),
        ),
        8 => (
            tr("Capture images", "Simpan gambar"),
            tr("24-bit and 32-bit bitmaps", "Bitmap 24 dan 32 bit"),
            on(v[8] == 0),
        ),
        9 => (
            tr("Excluded apps", "Abaikan aplikasi"),
            tr("One .exe name per line", "Satu nama .exe per baris"),
            "Edit  ↗".into(),
        ),
        10 => (
            tr("Clear history", "Bersihkan riwayat"),
            tr("Keep pinned items", "Item yang di-pin tetap ada"),
            tr("Clear", "Bersihkan").into(),
        ),
        11 => (
            tr("Delete all items", "Hapus semua item"),
            tr("Includes pinned items", "Termasuk item yang di-pin"),
            tr("Delete", "Hapus").into(),
        ),
        12 => (
            tr("History limit", "Batas item"),
            tr(
                "Drop oldest unpinned clips first",
                "Hapus item lama tanpa pin dulu",
            ),
            format!("{} {}", a.p.count(), tr("items", "item")),
        ),
        13 => (
            tr("History storage", "Batas ukuran riwayat"),
            tr("Includes pinned clips", "Termasuk item yang di-pin"),
            format!("{} MiB", a.p.limit() / MB),
        ),
        14 => (
            tr("Per-clip limit", "Batas per item"),
            tr("Capped by history storage", "Mengikuti batas riwayat"),
            format!("{} MiB", a.p.single() / MB),
        ),
        15 => (
            tr("Auto-delete", "Hapus otomatis"),
            tr("Unpinned clips only", "Hanya item tanpa pin"),
            [
                tr("Never", "Tidak pernah"),
                tr("15 min", "15 menit"),
                tr("1 hour", "1 jam"),
                tr("12 hours", "12 jam"),
            ][v[15]]
                .into(),
        ),
        16 => (
            tr("Back up pins", "Backup item yang di-pin"),
            tr("Overwrite pins.backup", "Timpa file pins.backup"),
            tr("Save", "Simpan").into(),
        ),
        17 => (
            tr("Restore pins", "Restore backup"),
            tr(
                "Replace all clips with backup",
                "Ganti semua item dari backup",
            ),
            tr("Restore", "Pulihkan").into(),
        ),
        18 => (
            tr("Panel position", "Posisi panel"),
            tr("Drag the header to reposition", "Geser header untuk pindah"),
            [
                tr("Last position", "Terakhir"),
                tr("Near pointer", "Dekat kursor"),
                tr("Centered", "Tengah layar"),
                tr("Near caret", "Dekat teks"),
            ][v[18]]
                .into(),
        ),
        19 => (
            tr("Hide on focus loss", "Tutup saat pindah aplikasi"),
            tr("History panel only", "Hanya untuk panel riwayat"),
            on(v[19] == 0),
        ),
        20 => (
            "Always on top",
            tr("Keep above other windows", "Tetap di atas aplikasi lain"),
            on(v[20] == 0),
        ),
        21 => (
            tr("RAM indicator", "Indikator RAM"),
            tr("Sample when panel opens", "Diukur saat panel dibuka"),
            on(v[21] == 1),
        ),
        22 => (
            tr("Image previews", "Preview gambar"),
            tr("Show thumbnails in history", "Tampilkan thumbnail"),
            on(v[22] == 0),
        ),
        23 => (
            tr("Reduce motion", "Kurangi animasi"),
            tr(
                "Skip panel and hover animation",
                "Matikan animasi panel dan hover",
            ),
            on(v[23] == 1),
        ),
        34 => (
            tr("Reset position", "Reset posisi"),
            tr("Center on current display", "Pindah ke tengah layar"),
            tr("Center", "Tengahkan").into(),
        ),
        24 => (
            "Relay",
            "Rust  /  Win32  /  x64",
            concat!("v", env!("CARGO_PKG_VERSION")).into(),
        ),
        25 => (
            tr("Win + V route", "Jalur Win + V"),
            tr("F6  Reconnect", "F6  Sambungkan ulang"),
            if let Some(ms) = a.open_ms {
                format!("{}  /  {} ms", shortcut::mode(), ms)
            } else {
                shortcut::mode().into()
            },
        ),
        26 => (
            tr("Clipboard data", "Data clipboard"),
            tr("Raw history size", "Ukuran data riwayat"),
            format!(
                "{:.2} MiB",
                a.h.0.iter().map(|c| c.data.len()).sum::<usize>() as f64 / MB as f64
            ),
        ),
        27 => (
            if a.cpu_start.is_some() {
                "CPU  …"
            } else if a.cpu.is_some() {
                "CPU  /  RAM"
            } else {
                tr("Process memory", "Pemakaian RAM")
            },
            tr("F5  Sample CPU and memory", "F5  Ukur CPU dan RAM"),
            if let Some(cpu) = a.cpu {
                format!("{:.1}%  {:.1}M", cpu, a.ram as f64 / 1024.)
            } else {
                format!("{:.1} MiB", a.ram as f64 / 1024.)
            },
        ),
        35 => (
            tr("Auto-update", "Update otomatis"),
            tr("Install on next launch", "Pasang saat dibuka lagi"),
            if a.portable {
                tr("Manual", "Manual").into()
            } else {
                on(a.auto)
            },
        ),
        33 => (
            tr("Updates", "Pembaruan"),
            tr("Check GitHub releases", "Cek rilis di GitHub"),
            if a.checking {
                "…"
            } else if a.ready {
                tr("Ready", "Siap")
            } else if a.newer {
                tr("Open ↗", "Buka ↗")
            } else {
                tr("Check", "Cek")
            }
            .into(),
        ),
        28 => (
            tr("Data folder", "Folder data"),
            tr("Pins, settings and backups", "Pin, settings, dan backup"),
            tr("Open  ↗", "Buka  ↗").into(),
        ),
        _ => (
            tr("Quit Relay", "Keluar dari Relay"),
            tr("Clear temporary history", "Hapus riwayat sementara"),
            tr("Quit", "Keluar").into(),
        ),
    }
}
fn layout(g: &Canvas, a: &App) {
    let tr = |en, id| a.p.tr(en, id);
    let hot = a.pointer.hot;
    let hover_t = a
        .hover_start
        .map_or(1., |t| (t.elapsed().as_secs_f32() / 0.080).min(1.));
    let fill = |h: Hit, c: u32| g.rounded(h.area(a.page), 5, c);
    let button = |h: Hit, size: i32, text: &str, normal: u32| {
        let mut color = normal;
        if h == hot {
            let danger = matches!(h, Hit::Close | Hit::Delete(_) | Hit::Clear);
            let down = a.pointer.pressed == h;
            fill(
                h,
                match (danger, down) {
                    (true, true) => 0x903729,
                    (true, false) => 0x502a28,
                    (false, true) => 0x454842,
                    _ => shade_between(BG, 0x34383d, hover_t),
                },
            );
            color = if danger { 0xffb39e } else { WHITE }
        }
        g.center(h.area(a.page), size, color, text);
    };
    g.rect(0, 0, WIDTH, HEIGHT, BG);
    if a.privacy {
        g.center(
            Area(16, 214, 384, 36),
            21,
            YELLOW,
            tr("Privacy mode", "Mode privasi"),
        );
        g.center(
            Area(16, 258, 384, 28),
            16,
            WHITE,
            tr(
                "Capture paused · History hidden",
                "Perekaman dijeda · Riwayat tersembunyi",
            ),
        );
        g.center(
            Area(16, 314, 384, 28),
            14,
            SUB,
            tr("F4  Resume     Esc  Close", "F4  Lanjutkan     Esc  Tutup"),
        );
        return;
    }
    if a.draft {
        g.text(
            19,
            17,
            380,
            18,
            YELLOW,
            tr("Edit before paste", "Edit sebelum tempel"),
        );
        g.rounded(Area(15, 66, 386, 418), 6, ACTIVE);
        g.center(
            Area(0, 493, 416, 32),
            15,
            WHITE,
            tr(
                "Ctrl+Enter  Paste     Esc  Cancel",
                "Ctrl+Enter  Tempel     Esc  Batal",
            ),
        );
        return;
    }
    if a.preview {
        if let Some(&i) = a.list().get(a.pos) {
            let c = &a.h.0[i];
            g.rect(0, 0, WIDTH, 52, INK);
            g.text(20, 14, 370, 18, YELLOW, tr("Quick preview", "Pratinjau"));
            let mut video = false;
            if let Some(paths) = c.paths() {
                video = playable(&paths[0]) && a.p.v[22] == 0;
                if let Some(t) = a
                    .file_info(c)
                    .and_then(|d| d.thumb.as_ref())
                    .filter(|_| video)
                {
                    g.preview(t);
                    g.rect(0, 452, WIDTH, 45, BG);
                    g.text(18, 461, 380, 15, WHITE, &c.label);
                } else {
                    for (n, path) in paths.iter().take(13).enumerate() {
                        g.text(18, 78 + 29 * n as i32, 380, 15, WHITE, path);
                    }
                }
            } else {
                g.preview(c);
            }

            g.center(
                Area(0, 498, WIDTH, 40),
                14,
                SUB,
                if video {
                    tr(
                        "Space  Play in default player    Esc  Back",
                        "Spasi  Putar video    Esc  Kembali",
                    )
                } else {
                    tr("Esc  Back", "Esc  Kembali")
                },
            );
            return;
        }
    }
    if g.visible(0, 52) {
        g.rect(0, 0, WIDTH, 52, INK);
        for i in 0..3 {
            for y in 0..14 {
                g.rect(18 + 7 * i + (13 - y) / 3, 19 + y, 4, 1, YELLOW)
            }
        }
        g.center(Area(45, 1, 68, 50), 19, WHITE, "RELAY");
        if a.settings_open {
            g.rect(125, 18, 1, 16, EDGE);
            g.center(Area(132, 1, 70, 50), 14, SUB, tr("Settings", "Setelan"));
            button(Hit::Back, 14, tr("‹  Back", "‹  Kembali"), WHITE);
        } else {
            button(
                Hit::Pause,
                14,
                if a.paused {
                    tr("Resume", "Lanjut")
                } else {
                    tr("Pause", "Jeda")
                },
                if a.paused { YELLOW } else { WHITE },
            );

            button(Hit::Settings, 14, tr("Settings", "Setelan"), WHITE)
        }
        if !a.settings_open {
            for col in 0..3 {
                for row in 0..2 {
                    g.rect(131 + col * 7, 22 + row * 6, 3, 3, 0x606771);
                }
            }
        }
        button(Hit::Close, 20, "×", SUB);
    }
    if !g.visible(52, 488) {
        return;
    }
    if a.settings_open {
        for (i, name) in [
            tr("General", "Umum"),
            tr("Privacy", "Privasi"),
            "Data",
            tr("Display", "Tampilan"),
            tr("About", "Tentang"),
        ]
        .iter()
        .enumerate()
        {
            let h = Hit::Tab(i);
            if i == a.page {
                fill(h, ACTIVE);
                g.center(h.area(a.page), 14, YELLOW, name)
            } else {
                button(h, 14, name, SUB)
            }
        }
        g.text(
            19,
            108,
            332,
            12,
            SUB,
            [
                tr(
                    "01   /   SHORTCUTS AND STARTUP",
                    "01   /   SHORTCUT DAN STARTUP",
                ),
                tr(
                    "02   /   PRIVACY AND CAPTURE",
                    "02   /   PRIVASI DAN CLIPBOARD",
                ),
                tr("03   /   HISTORY AND BACKUP", "03   /   RIWAYAT DAN BACKUP"),
                tr(
                    "04   /   DISPLAY AND POSITION",
                    "04   /   TAMPILAN DAN POSISI",
                ),
                tr("05   /   APP INFO", "05   /   INFO APLIKASI"),
            ][a.page],
        );
        let height = menu_height(a.page);
        for (j, &i) in menu_items(a.page).iter().enumerate() {
            let y = 136 + height * j as i32;
            if !g.visible(y, height) {
                continue;
            }
            let mid = y + (height - 60) / 2;
            let (title, desc, val) = rows(a, i);
            let on = a.pointer.keyboard && j == a.cursor;
            let hovered = hot == Hit::Setting(j);
            let passive = (24..28).contains(&i);
            if hovered || on {
                fill(
                    Hit::Setting(j),
                    if hovered {
                        if a.pointer.pressed == hot {
                            0x404444
                        } else {
                            shade_between(BG, 0x303438, hover_t)
                        }
                    } else {
                        0x202225
                    },
                )
            }
            if on && !passive {
                g.rect(14, y, 3, height - 1, YELLOW)
            }
            g.text(22, mid + 8, 218, 15, WHITE, title);
            g.text(22, mid + 29, 218, 13, SUB, desc);
            let warning = matches!(i, 11 | 17 | 29) || a.ask == Some(i);
            let value = if a.ask == Some(i) {
                tr("Confirm", "Konfirmasi")
            } else {
                &val
            };
            let col = if passive || value == tr("Off", "Nonaktif") {
                SUB
            } else if warning {
                0xff997d
            } else {
                YELLOW
            };
            let right = if passive { 391 } else { 366 };
            g.right(right, mid + 19, col, value);
            if !passive {
                g.center(
                    Area(368, y, 34, height - 1),
                    18,
                    if hovered { YELLOW } else { SUB },
                    "›",
                )
            }
            g.rect(19, y + height - 1, 378, 1, EDGE)
        }
    } else {
        let focus = !a.edit.is_null();
        g.rounded(
            Area(16, 62, 384, 36),
            6,
            if focus {
                YELLOW
            } else if hot == Hit::Search {
                0x80868f
            } else {
                EDGE
            },
        );
        g.rounded(
            Area(17, 63, 382, 34),
            5,
            if hot == Hit::Search && !focus {
                0x32383e
            } else {
                ACTIVE
            },
        );
        g.text(26, 69, 17, 15, YELLOW, ">");
        if !focus {
            if a.query.is_empty() {
                g.text(
                    43,
                    69,
                    261,
                    15,
                    SUB,
                    tr("Search clips   Ctrl+F", "Cari salinan   Ctrl+F"),
                );
            } else {
                g.text(43, 69, 310, 15, WHITE, &String::from_utf16_lossy(&a.query));
            }
        }
        if !a.query.is_empty() {
            button(Hit::ResetQuery, 18, "×", SUB)
        } else if !focus {
            g.text(
                327,
                72,
                67,
                12,
                SUB,
                &format!("{:02} / {:02}", a.h.0.len(), a.p.count()),
            )
        }
        button(
            Hit::Filter,
            14,
            "Filter  ▾",
            if a.query.first() == Some(&35) {
                YELLOW
            } else {
                SUB
            },
        );
        for (h, t, on) in [
            (Hit::History, tr("History", "Riwayat"), !a.only),
            (Hit::Pinned, tr("Favorites", "Favorit"), a.only),
        ] {
            button(h, 14, t, if on { WHITE } else { SUB });
            if on {
                let Area(x, _, w, _) = h.area(0);
                g.rect(x, 132, w, 2, YELLOW)
            }
        }
        if a.viewport().clear {
            button(
                Hit::Clear,
                13,
                if !a.selection.keys.is_empty() {
                    tr("Delete selected", "Hapus pilihan")
                } else if a.confirm {
                    tr("Confirm clear?", "Yakin hapus?")
                } else {
                    tr("Clear history", "Hapus riwayat")
                },
                if a.confirm { 0xffaa88 } else { SUB },
            )
        }
        if g.visible(136, 360) {
            let list = a.list();
            if list.is_empty() {
                let (title, detail) = if !a.query.is_empty() {
                    (
                        tr("No matches", "Tidak ada hasil"),
                        tr("Ctrl + L to clear search", "Ctrl + L untuk reset pencarian"),
                    )
                } else if a.only {
                    (
                        tr("No pinned items", "Belum ada item yang di-pin"),
                        tr(
                            "Select a clip and press Ctrl + P",
                            "Pilih item lalu tekan Ctrl + P",
                        ),
                    )
                } else if a.paused {
                    (
                        tr("History paused", "Riwayat dijeda"),
                        tr("Select Resume to capture clips", "Klik Resume untuk lanjut"),
                    )
                } else {
                    (
                        tr("No clips yet", "Riwayat kosong"),
                        tr(
                            "Copy text or an image with Ctrl + C",
                            "Copy teks atau gambar dengan Ctrl + C",
                        ),
                    )
                };
                g.center(Area(16, 259, 384, 30), 21, WHITE, title);
                g.center(Area(16, 294, 384, 24), 15, SUB, detail)
            }
            for (row, &i) in list.iter().skip(a.top).take(6).enumerate() {
                let y = 136 + row as i32 * 60;
                if !g.visible(y, 60) {
                    continue;
                }
                let c = &a.h.0[i];
                let selected = a.selection.selected(c);
                let on = a.pos == a.top + row;
                let hover = hot.row() == Some(row);
                if hover || on {
                    let shade = if hover && hot == Hit::Paste(row) && a.pointer.pressed == hot {
                        0x404344
                    } else if hover {
                        shade_between(if on { 0x1e2126 } else { BG }, 0x2b3038, hover_t)
                    } else {
                        0x1e2126
                    };
                    g.rounded(Area(14, y + 1, 388, 57), 6, shade);
                }
                if selected {
                    g.rounded(Area(14, y + 1, 388, 57), 6, 0x373325);
                    g.rect(14, y + 5, 3, 48, YELLOW);
                }
                if on {
                    g.rect(14, y + 14, 3, 32, YELLOW);
                }
                let hide = c.private && a.p.v[6] == 0;
                let swatch = if hide || c.format != 13 {
                    None
                } else {
                    hex_color(&c.label)
                };
                let details = a.file_info(c);
                let x = if let Some(thumb) = details
                    .and_then(|v| v.thumb.as_ref())
                    .filter(|_| a.p.v[22] == 0)
                {
                    g.thumb(thumb, y);
                    81
                } else if c.format == FILES && c.video() && details.is_none() && a.p.v[22] == 0 {
                    g.rounded(Area(22, y + 11, 46, 38), 4, EDGE);
                    81
                } else if let Some(rgb) = swatch {
                    g.rounded(Area(24, y + 18, 24, 24), 5, SUB);
                    g.rounded(Area(25, y + 19, 22, 22), 4, rgb);
                    58
                } else if c.format == 8 && a.p.v[22] == 0 {
                    if !a.defer_thumbs {
                        g.thumb(c, y);
                    } else {
                        g.rounded(Area(22, y + 11, 46, 38), 4, EDGE);
                    }
                    81
                } else {
                    g.text(
                        24,
                        y + 21,
                        30,
                        12,
                        if on { YELLOW } else { SUB },
                        &format!("{:02}", row + 1),
                    );
                    54
                };
                let kind = if hide {
                    tr("SENSITIVE", "SENSITIF")
                } else if c.format == 8 {
                    tr("IMAGE", "GAMBAR")
                } else if c.format == FILES {
                    if c.video() {
                        "VIDEO"
                    } else {
                        tr("FILE", "BERKAS")
                    }
                } else if c.video() {
                    "VIDEO URL"
                } else if swatch.is_some() {
                    "HEX"
                } else if is_code(&c.label) {
                    tr("CODE", "KODE")
                } else if is_link(&c.label) {
                    "LINK"
                } else {
                    tr("TEXT", "TEKS")
                };
                let age = elapsed_label(now().saturating_sub(c.created));
                let mut info = if let Some(d) = details {
                    format!("{kind}  ·  {}  ·  {age}", d.detail)
                } else {
                    format!("{kind}  ·  {age}")
                };
                if !hide {
                    if let Some(source) = &c.source {
                        info.push_str("  ·  ");
                        info.push_str(source);
                    }
                }
                g.text(
                    x,
                    y + 7,
                    302 - x,
                    12,
                    if details.is_some_and(|d| d.missing) {
                        0xff997d
                    } else if c.pin {
                        YELLOW
                    } else {
                        SUB
                    },
                    &info,
                );
                g.text(
                    x,
                    y + 25,
                    300 - x,
                    16,
                    WHITE,
                    if hide {
                        "•••• ••••"
                    } else {
                        &c.label[..c
                            .label
                            .char_indices()
                            .nth(120)
                            .map_or(c.label.len(), |z| z.0)]
                    },
                );
                button(
                    Hit::Pin(row),
                    14,
                    if c.pin { "Unpin" } else { "Pin" },
                    if c.pin { YELLOW } else { SUB },
                );
                button(Hit::Delete(row), 18, "×", SUB);
                if let Some((t, ref key)) = a.deleting {
                    if key.ptr_eq(&Arc::downgrade(&c.data)) {
                        let n = (386. * (t.elapsed().as_secs_f32() / 0.12).min(1.)) as i32;
                        g.rect(15, y, n, 59, BG);
                        g.rect(15 + n, y + 8, 2, 42, 0xff997d);
                    }
                }
            }
            if list.len() > 6 && (a.scroll || hot.row().is_some()) {
                g.rect(
                    407,
                    136 + 360 * a.top as i32 / list.len() as i32,
                    3,
                    2160 / list.len() as i32,
                    SUB,
                )
            }
        }
    }
    if a.hint {
        let hint = match hot {
            Hit::Filter => tr("Filter clips", "Filter salinan"),
            Hit::Pin(_) => "Ctrl+P",
            Hit::Delete(_) => tr("Delete", "Hapus"),
            Hit::Close => "Esc",
            Hit::Pause => tr("Pause / resume", "Jeda / lanjut"),
            Hit::Settings => "F2",
            Hit::Clear if !a.selection.keys.is_empty() => tr("Delete selected", "Hapus pilihan"),
            Hit::Clear => tr("Clear unpinned", "Hapus tanpa pin"),
            Hit::Pinned | Hit::History => "Tab",
            Hit::ResetQuery => "Ctrl+L",
            _ => "",
        };
        if !hint.is_empty() {
            let Area(x, y, width, height) = hot.area(a.page);
            let r = Area(
                (x + width / 2 - 62).clamp(10, 282),
                if y > 420 { y - 30 } else { y + height + 1 },
                124,
                27,
            );
            g.rounded(r, 5, EDGE);
            g.center(r, 14, WHITE, hint);
        }
    }
    if !g.visible(498, 41) {
        return;
    }
    g.rect(0, 498, WIDTH, HEIGHT - 498, INK);
    let selected;
    let info = if a.job.is_some() {
        tr("Saving…", "Menyimpan…")
    } else if !a.selection.keys.is_empty() {
        selected = format!(
            "{}   {}   ·   Del   /   Esc",
            a.selection.keys.len(),
            tr("selected", "dipilih")
        );
        &selected
    } else if !a.selection.undo.is_empty() {
        tr("Removed    Ctrl+Z  Undo", "Dihapus    Ctrl+Z  Batalkan")
    } else if !a.status.is_empty() {
        a.status
    } else if a.ready && !a.settings_open {
        tr(
            "Update ready   F2  About   /   Restart Relay",
            "Update siap   F2  Tentang   /   Buka ulang",
        )
    } else {
        match hot {
            Hit::Close => tr("Esc  Hide panel", "Esc  Sembunyikan panel"),
            Hit::Pause if a.paused => tr("Resume history", "Lanjutkan riwayat"),
            Hit::Pause => tr("Pause clipboard capture", "Jeda riwayat"),
            Hit::Settings => tr("F2  Open Settings", "F2  Buka Settings"),
            Hit::Delete(_) => tr("Delete  Remove this clip", "Delete  Hapus item ini"),
            Hit::Pin(j) => {
                if a.list().get(a.top + j).is_some_and(|&i| a.h.0[i].pin) {
                    tr("Ctrl+P  Unpin", "Ctrl+P  Lepas pin")
                } else {
                    tr("Ctrl+P  Keep after quitting Relay", "Ctrl+P  Pin item ini")
                }
            }
            Hit::Clear => tr("Clear all unpinned clips", "Hapus semua item tanpa pin"),
            Hit::ResetQuery => tr("Ctrl+L  Clear search", "Ctrl+L  Reset pencarian"),
            Hit::History | Hit::Pinned => tr("Tab  Switch history and pins", "Tab  Ganti tab"),
            Hit::Paste(_) => tr(
                "Enter  Use     Ctrl+Shift+V  Plain text",
                "Enter  Pakai     Ctrl+Shift+V  Teks biasa",
            ),
            Hit::Setting(_) => tr(
                "Click to change   ·   Esc  Back",
                "Klik untuk ubah   ·   Esc  Kembali",
            ),
            _ if a.settings_open && a.page == 4 => tr(
                "F5  CPU / RAM    F6  Reconnect Win + V",
                "F5  CPU / RAM    F6  Sambungkan Win + V",
            ),
            _ if a.settings_open => tr(
                "Tab  Menu   ↑↓  Move   Enter  Change   Esc  Back",
                "Tab  Menu   ↑↓  Pilih   Enter  Ubah   Esc  Kembali",
            ),
            _ if a.paused => tr(
                "PAUSED  //  Ignoring new clips",
                "PAUSED  //  Salinan baru diabaikan",
            ),
            _ if !a.query.is_empty() => tr(
                "Ctrl+L  Reset    ↑↓  Move    Enter  Use",
                "Ctrl+L  Reset    ↑↓  Pilih    Enter  Gunakan",
            ),

            _ => tr(
                "Ctrl+1–6   F3 Preview   F4 Privacy   F2 Menu",
                "Ctrl+1–6   F3 Lihat   F4 Privasi   F2 Menu",
            ),
        }
    };
    g.text(
        18,
        510,
        if a.p.v[21] == 1 && !a.settings_open {
            308
        } else {
            378
        },
        12,
        if a.status.is_empty() { SUB } else { YELLOW },
        info,
    );
    if a.p.v[21] == 1 && !a.settings_open {
        g.text(
            332,
            510,
            74,
            12,
            YELLOW,
            &format!("{:.1} MiB", a.ram as f64 / 1024.),
        )
    }
}
