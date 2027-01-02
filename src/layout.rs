const BG: u32 = 0x131518;
const INK: u32 = 0x0b0c0e;
const WHITE: u32 = 0xf2f4f6;
const SUB: u32 = 0xa1a9b4;
const ACCENT: u32 = 0xff7733;
const EDGE: u32 = 0x30343a;
const ACTIVE: u32 = 0x1b1e22;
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
        36 => (
            tr("Encrypted history", "Riwayat terenkripsi"),
            tr("Recovery · up to 4 MiB", "Pemulihan · maks. 4 MiB"),
            on(a.p.remember),
        ),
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
        37 => (
            tr("Fuzzy search", "Pencarian samar"),
            tr("Match letters in order", "Cocokkan huruf berurutan"),
            on(a.p.fuzzy),
        ),
        38 => (
            tr("Pin lock", "Kunci pin"),
            tr("Unpin before deleting", "Lepas pin sebelum menghapus"),
            on(a.p.pin_lock),
        ),
        39 => (
            tr("Reset defaults", "Reset pengaturan"),
            tr(
                "Keep privacy and startup",
                "Pertahankan privasi dan startup",
            ),
            tr("Reset", "Reset").into(),
        ),
        0 => (
            tr("Global shortcut", "Shortcut global"),
            tr("Choose a shortcut", "Pilih shortcut yang tersedia"),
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
            on(v[5] != 0),
        ),
        44 => (
            tr("Show timestamps", "Tampilkan waktu"),
            tr("Age of each clip", "Usia setiap item"),
            on(!a.p.hide_age),
        ),
        45 => (
            tr("Show source app", "Tampilkan aplikasi asal"),
            tr("App names in history", "Nama aplikasi di riwayat"),
            on(!a.p.hide_app),
        ),
        43 => (
            tr("Private session", "Sesi privat"),
            tr(
                "Unpinned history clears when toggled",
                "Riwayat tanpa pin dihapus saat beralih",
            ),
            on(a.private_session),
        ),
        40 => (
            tr("Clear on lock", "Hapus saat terkunci"),
            tr("Remove unpinned clips", "Hapus item tanpa pin"),
            on(a.p.clear_lock),
        ),
        41 => (
            tr("Expire sensitive text", "Hapus teks sensitif"),
            tr(
                "Unpinned · after 60 seconds",
                "Tanpa pin · setelah 60 detik",
            ),
            on(a.p.expire_private),
        ),
        42 => (
            tr("Diagnostics", "Diagnostik"),
            tr("Sample CPU and memory", "Ukur CPU dan RAM"),
            "F5".into(),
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
            tr("Animation", "Animasi"),
            tr(
                "Light keeps control transitions",
                "Ringan hanya untuk kontrol",
            ),
            [
                tr("Full", "Penuh"),
                tr("Off", "Nonaktif"),
                tr("Light", "Ringan"),
            ][v[23]]
                .into(),
        ),
        34 => (
            tr("Reset position", "Reset posisi"),
            tr("Center on current display", "Pindah ke tengah layar"),
            tr("Center", "Tengahkan").into(),
        ),
        47 => (
            "Quick Paste",
            tr(
                "Ctrl+Alt+1–4 · Latest, pin, text, image",
                "Ctrl+Alt+1–4 · Terakhir, pin, teks, gambar",
            ),
            on(a.quick),
        ),
        24 => (
            "VECTOR",
            "Rust  /  Win32  /  x64",
            concat!("v", env!("CARGO_PKG_VERSION")).into(),
        ),
        25 => (
            tr("Last checked", "Terakhir dicek"),
            tr("Last successful check", "Pemeriksaan berhasil"),
            a.last_checked
                .map(|n| elapsed_label(now().saturating_sub(n)))
                .unwrap_or_else(|| "—".into()),
        ),
        49 => (
            tr("Panel behavior", "Perilaku panel"),
            tr("Lock, snap, monitors", "Kunci, tepi, monitor"),
            "›".into(),
        ),
        50 => (
            tr("Update options", "Opsi pembaruan"),
            tr("Schedule and reminders", "Jadwal dan pengingat"),
            format!("{} d", a.extras.days()),
        ),
        51 => (tr("Clipboard tools", "Alat clipboard"), "F8", "F8".into()),
        48 => (
            tr("Skip this version", "Lewati versi ini"),
            tr(
                "Manual checks override skip",
                "Cek manual mengabaikan pilihan",
            ),
            a.latest.as_ref().map_or_else(
                || tr("Check", "Cek").to_owned(),
                |(v, _, _)| format!("v{v}"),
            ),
        ),
        46 => (
            tr("Release notes", "Catatan rilis"),
            "GitHub",
            "GitHub ↗".into(),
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
            if let Some(p) = a.download {
                format!("{p}% · {}", tr("Cancel", "Batal"))
            } else if a.checking {
                tr("Cancel", "Batal").into()
            } else if a.ready {
                tr("Install now", "Pasang").into()
            } else if a.update_error != 0 {
                tr("Retry", "Coba lagi").into()
            } else if a.newer {
                tr("Open ↗", "Buka ↗").into()
            } else {
                tr("Check", "Cek").into()
            },
        ),
        28 => (
            tr("Data folder", "Folder data"),
            tr("Pins, settings and backups", "Pin, settings, dan backup"),
            tr("Open  ↗", "Buka  ↗").into(),
        ),
        _ => (
            tr("Quit VECTOR", "Keluar dari VECTOR"),
            tr("Clear temporary history", "Hapus riwayat sementara"),
            tr("Quit", "Keluar").into(),
        ),
    }
}
fn logo(g: &Canvas) {
    unsafe {
        let r = g.physical(16, 11, 30, 30);
        let mut slot = g.7.borrow_mut();
        if slot.is_none() {
            // Match the four solid paths in assets/Vector.svg at the current DPI.
            *slot = Tile::render(g.0, r, INK, |dc, w, h| {
                let mut points = [POINT { x: 0, y: 0 }; 16];
                let mut poly = |path: &[(i32, i32)], shade| {
                    for (p, &(x, y)) in points.iter_mut().zip(path) {
                        p.x = (x * w + 256) / 512;
                        p.y = (y * h + 256) / 512;
                    }
                    SetDCBrushColor(dc, color(shade));
                    Polygon(dc, points.as_ptr(), path.len() as i32);
                };
                poly(
                    &[
                        (12, 93),
                        (137, 93),
                        (262, 308),
                        (291, 256),
                        (461, 140),
                        (265, 483),
                        (201, 483),
                    ],
                    ACCENT,
                );
                poly(
                    &[(201, 483), (262, 308), (291, 256), (461, 140), (265, 483)],
                    0xff5722,
                );
                poly(
                    &[
                        (274, 222),
                        (368, 84),
                        (320, 104),
                        (357, 37),
                        (416, 37),
                        (443, 69),
                        (392, 133),
                    ],
                    ACCENT,
                );
                poly(
                    &[(431, 37), (475, 37), (500, 67), (408, 144), (456, 69)],
                    WHITE,
                );
            });
        }
        if let Some(tile) = slot.as_ref() {
            tile.show(g.0, r)
        }
    }
}
fn layout(g: &Canvas, a: &App) {
    panel(g, a);
    if let Some(f) = a.fly.as_ref().filter(|_| !a.privacy && !a.preview) {
        let reveal = a.level(Effect::Reveal, 1.);
        if reveal >= 1. {
            f.paint(g, a)
        } else {
            unsafe {
                let saved = SaveDC(g.0);
                if saved != 0 {
                    let clip =
                        g.physical(0, 136, WIDTH, ((FOOT - 136) as f32 * reveal).round() as i32);
                    IntersectClipRect(g.0, clip.left, clip.top, clip.right, clip.bottom);
                    f.paint(g, a);
                    RestoreDC(g.0, saved);
                }
            }
        }
    }
}
fn panel(g: &Canvas, a: &App) {
    let tr = |en, id| a.p.tr(en, id);
    let hot = a.pointer.hot;
    let fill = |h: Hit, c: u32| g.rounded(h.area(a.page), 5, c);
    let button = |h: Hit, size: i32, text: &str, normal: u32| {
        let mut color = normal;
        let hover_t = a.heat(h);
        if hover_t > 0. {
            let danger = matches!(h, Hit::Close | Hit::Delete(_) | Hit::Clear);
            let down = a.pointer.pressed == h;
            let base = if h.area(a.page).1 < 52 { INK } else { BG };
            fill(
                h,
                match (danger, down) {
                    (true, true) => 0x903729,
                    (true, false) => shade_between(base, 0x502a28, hover_t),
                    (false, true) => 0x454842,
                    _ => shade_between(base, 0x2b3036, hover_t),
                },
            );
            color = shade_between(normal, if danger { 0xffb39e } else { WHITE }, hover_t)
        }
        g.center(h.area(a.page), size, color, text);
    };
    g.rect(0, 0, WIDTH, HEIGHT, BG);
    if a.privacy {
        g.center(
            Area(16, 214, 384, 36),
            21,
            ACCENT,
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
    if a.naming.is_some() {
        g.text(
            18,
            22,
            380,
            18,
            WHITE,
            match a.name_mode {
                101 => tr("Date  /  YYYY-MM-DD", "Tanggal  /  YYYY-MM-DD"),
                102 => tr("Exclude app  /  name.exe", "Abaikan aplikasi  /  nama.exe"),
                103 => tr("Rename collection", "Ganti nama koleksi"),

                75 => tr("Custom separator", "Pemisah kustom"),
                76 => tr("Favorite label", "Label favorit"),
                _ => tr("Collection name", "Nama koleksi"),
            },
        );
        g.rounded(Area(16, 80, 384, 44), 6, ACTIVE);
        g.text(
            18,
            139,
            380,
            14,
            SUB,
            if a.name_mode >= 100 {
                "Enter   /   Esc"
            } else {
                tr("Up to 24 characters", "Maksimal 24 karakter")
            },
        );
        g.text(
            18,
            172,
            380,
            14,
            ACCENT,
            tr(
                "Enter  Apply    Esc  Cancel",
                "Enter  Terapkan    Esc  Batal",
            ),
        );
        return;
    }
    if a.draft {
        g.text(
            19,
            17,
            380,
            18,
            ACCENT,
            tr("Edit before paste", "Edit sebelum tempel"),
        );
        g.rounded(Area(15, 66, 386, 336), 6, ACTIVE);
        g.text(18, 448, 382, 13, SUB, &a.draft_stats);
        g.center(
            Area(0, 413, 416, 32),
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
            g.text(16, 14, 114, 16, ACCENT, tr("Inspector", "Inspektur"));
            let data = if hex_color(&c.label).is_some() {
                transform(&c.label, 85).unwrap_or_default()
                    + "  ·  "
                    + &transform(&c.label, 87).unwrap_or_default()
            } else if c.format == FILES {
                a.file_info(c)
                    .map(|v| v.detail.clone())
                    .unwrap_or_else(|| inspection(c))
            } else {
                inspection(c)
            };
            g.draw(Area(118, 15, 280, 22), 13, SUB, &data, DT_RIGHT);
            let mut video = false;
            if let Some(paths) = c.paths() {
                video = playable(&paths[0]) && a.p.v[22] == 0;
                if let Some(t) = a
                    .file_info(c)
                    .and_then(|d| d.thumb.as_ref())
                    .filter(|_| video)
                {
                    g.preview(t, a.zoom);
                    g.rect(0, 375, WIDTH, 45, BG);
                    g.text(18, 384, 380, 15, WHITE, &c.label);
                } else {
                    for (n, path) in paths.iter().take(10).enumerate() {
                        g.text(18, 78 + 29 * n as i32, 380, 15, WHITE, path);
                    }
                }
            } else {
                g.preview(c, a.zoom);
            }

            g.center(
                Area(0, FOOT, WIDTH, 40),
                14,
                SUB,
                if video {
                    tr(
                        "Space  Play in default player    Esc  Back",
                        "Spasi  Putar video    Esc  Kembali",
                    )
                } else {
                    if c.format == 8 {
                        tr(
                            "± Zoom   0 Fit   1 Actual   ← →   Esc",
                            "± Zoom   0 Pas   1 Asli   ← →   Esc",
                        )
                    } else {
                        tr("← →   Esc  Back", "← →   Esc  Kembali")
                    }
                },
            );
            return;
        }
    }
    if g.visible(0, 52) {
        g.rect(0, 0, WIDTH, 52, INK);
        logo(g);
        if !a.settings_open {
            g.center(
                Area(56, 9, 76, 34),
                12,
                SUB,
                &format!("{:02} / {:02}", a.h.0.len(), a.p.count()),
            );
        }
        g.rect(0, 51, WIDTH, 1, EDGE);
        if a.settings_open {
            g.text(
                58,
                13,
                202,
                18,
                WHITE,
                if a.diag {
                    tr("Diagnostics", "Diagnostik")
                } else {
                    tr("Settings", "Setelan")
                },
            );
            button(Hit::Back, 14, "", WHITE);
        } else {
            button(
                Hit::Pause,
                17,
                if a.paused { "" } else { "" },
                if a.paused { ACCENT } else { WHITE },
            );
            button(Hit::Settings, 17, "", WHITE);
            if a.ready || a.newer {
                g.rounded(Area(346, 11, 6, 6), 3, ACCENT);
            }
        }
        button(Hit::Close, 17, "", SUB);
    }
    if !g.visible(52, HEIGHT - 52) {
        return;
    }
    if a.diag && a.settings_open {
        a.draw_diag(g);
        return;
    }
    if a.settings_open {
        if g.visible(52, 84) {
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
                    let offset = a.level(Effect::Tabs(true), a.page as f32);
                    g.rect(16 + (79. * offset).round() as i32, 93, 68, 2, ACCENT);
                    g.center(h.area(a.page), 14, ACCENT, name)
                } else {
                    button(h, 14, name, SUB)
                }
            }
            g.text(
                20,
                106,
                375,
                13,
                SUB,
                [
                    tr("Shortcuts and startup", "Pintasan dan startup"),
                    tr("Privacy and capture", "Privasi dan clipboard"),
                    tr("History and backup", "Riwayat dan backup"),
                    tr("Display and position", "Tampilan dan posisi"),
                    "VECTOR   /   Windows x64",
                ][a.page],
            );
        }
        let height = menu_height(a.page);
        for (j, &i) in menu_items(a.page).iter().enumerate() {
            let y = 136 + height * j as i32;
            if !g.visible(y, height)
                || unsafe { RectVisible(g.0, &g.physical(0, y, WIDTH, height)) == 0 }
            {
                continue;
            }
            let mid = y + (height - 60) / 2;
            let (title, _, val) = rows(a, i);
            let on = a.pointer.keyboard && j == a.cursor;
            let hover_t = a.heat(Hit::Setting(j));
            let hovered = hover_t > 0.;
            let passive = (24..28).contains(&i);
            let group = |n: usize| {
                if a.page == 4 {
                    (n >= 2) as usize + (n >= 5) as usize
                } else {
                    n / 4
                }
            };
            let first = j == 0 || group(j - 1) != group(j);
            let last = j + 1 == menu_items(a.page).len() || group(j + 1) != group(j);
            g.rounded(Area(14, y + 2, 388, height - 4), 6, ACTIVE);
            if !first {
                g.rect(14, y, 388, 9, ACTIVE);
            }
            if !last {
                g.rect(14, y + height - 9, 388, 9, ACTIVE);
            }
            if hovered || on {
                fill(
                    Hit::Setting(j),
                    if hovered {
                        if a.pointer.pressed == hot && hot.clickable() {
                            0x404444
                        } else {
                            shade_between(ACTIVE, 0x272c32, hover_t)
                        }
                    } else {
                        0x202225
                    },
                )
            }
            if on && !passive {
                g.rect(14, y, 3, height - 1, ACCENT)
            }
            if i == 33 && a.latest.is_some() {
                let (v, n, _) = a.latest.as_ref().unwrap();
                g.text(
                    22,
                    mid + 19,
                    218,
                    14,
                    WHITE,
                    &format!("{title}  v{v} · {} KiB", n.div_ceil(1024)),
                );
            } else {
                g.text(22, mid + 19, 218, 15, WHITE, title);
            }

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
                ACCENT
            };
            let right = if passive { 391 } else { 366 };
            if i != 23 && !passive && (value == tr("On", "Aktif") || value == tr("Off", "Nonaktif"))
            {
                let enabled = value == tr("On", "Aktif");
                let cy = y + height / 2;
                let bg = if hovered {
                    if a.pointer.pressed == hot && hot.clickable() {
                        0x404444
                    } else {
                        shade_between(ACTIVE, 0x272c32, hover_t)
                    }
                } else if on {
                    ACTIVE
                } else {
                    ACTIVE
                };
                let t = a.level(Effect::Switch(a.page, j), enabled as u8 as f32);
                g.slider(
                    Area(348, cy - 10, 40, 20),
                    bg,
                    Some(enabled),
                    (t != enabled as u8 as f32).then_some(t),
                );
            } else {
                g.right(right, mid + 19, col, value);
                if !passive && !matches!(i, 28 | 29 | 33 | 42 | 46) {
                    g.center(
                        Area(368, y, 34, height - 1),
                        18,
                        if hovered { ACCENT } else { SUB },
                        "›",
                    )
                }
            }
            if !last {
                g.rect(24, y + height - 1, 368, 1, EDGE)
            }
        }
    } else {
        if g.visible(52, 84) {
            let focus = !a.edit.is_null();
            g.rounded(
                Area(16, 62, 384, 36),
                6,
                if focus {
                    shade_between(EDGE, ACCENT, a.level(Effect::Focus, 1.))
                } else {
                    shade_between(EDGE, 0x80868f, a.heat(Hit::Search))
                },
            );
            g.rounded(
                Area(17, 63, 382, 34),
                5,
                if focus {
                    ACTIVE
                } else {
                    shade_between(ACTIVE, 0x32383e, a.heat(Hit::Search))
                },
            );
            g.center(Area(20, 62, 26, 36), 17, SUB, "");
            if !focus {
                if a.query.is_empty() {
                    g.text(49, 69, 260, 15, SUB, tr("Search history", "Cari riwayat"));
                } else {
                    let q = String::from_utf16_lossy(&a.query);
                    let mut count = 0;
                    for (i, tag) in q.split_whitespace().take(3).enumerate() {
                        if facet(&tag.to_lowercase()) == 0 {
                            break;
                        }
                        let h = Hit::Chip(i);
                        let Area(x, y, w, dy) = h.area(0);
                        g.rounded(
                            Area(x, y, w, dy),
                            4,
                            shade_between(EDGE, 0x493124, a.heat(h)),
                        );
                        g.text(
                            x + 5,
                            y + 4,
                            w - 24,
                            13,
                            WHITE,
                            tag.trim_start_matches(['#', '@', '=', '+']),
                        );
                        g.center(Area(x + w - 22, y, 22, dy), 14, ACCENT, "×");
                        count += 1;
                    }
                    if count < 3 {
                        g.text(
                            49 + count * 102,
                            69,
                            304 - count * 102,
                            15,
                            WHITE,
                            &q.split_whitespace()
                                .skip(count as usize)
                                .collect::<Vec<_>>()
                                .join(" "),
                        )
                    } else if q.split_whitespace().count() > 3 {
                        g.text(350, 69, 14, 13, SUB, "…");
                    }
                }
            }
            if !a.query.is_empty() {
                button(Hit::ResetQuery, 18, "×", SUB)
            } else if !focus {
                g.rounded(Area(334, 68, 56, 24), 4, EDGE);
                g.center(Area(334, 68, 56, 24), 12, WHITE, "Ctrl F");
            }
            button(
                Hit::Filter,
                14,
                if a.fly.as_ref().is_some_and(|f| f.kind == PanelMenu::Filter) {
                    "Filter  ▴"
                } else {
                    "Filter  ▾"
                },
                if a.fly.as_ref().is_some_and(|f| f.kind == PanelMenu::Filter)
                    || matches!(a.query.first(), Some(35 | 43 | 64))
                {
                    ACCENT
                } else {
                    SUB
                },
            );
            let filtering = a.fly.as_ref().is_some_and(|f| f.kind == PanelMenu::Filter);
            if filtering {
                g.rect(182, 132, 86, 2, ACCENT)
            }
            for (h, t, on) in [
                (Hit::History, tr("History", "Riwayat"), !a.only),
                (Hit::Pinned, tr("Favorites", "Favorit"), a.only),
            ] {
                button(h, 14, t, if on { WHITE } else { SUB });
                if on && !filtering {
                    let t = a.level(Effect::Tabs(false), a.only as u8 as f32);
                    g.rect(16 + (84. * t).round() as i32, 132, 76, 2, ACCENT)
                }
            }
            if !a.confirm && !a.search.folded.is_empty() {
                g.center(
                    Area(272, 102, 80, 30),
                    12,
                    SUB,
                    &format!("{} / {}", a.list().len(), a.h.0.len()),
                );
            }
            if a.viewport().clear {
                button(
                    Hit::Clear,
                    17,
                    if a.confirm { "✓" } else { "" },
                    if a.confirm { ACCENT } else { SUB },
                );
                if a.confirm {
                    g.text(272, 108, 83, 13, ACCENT, tr("Confirm?", "Yakin?"));
                }
            }
        }
        if g.visible(136, FOOT - 136) {
            let list = a.list();
            if list.is_empty() {
                let (title, detail) = if !a.query.is_empty() {
                    (
                        if matches!(a.query.first(), Some(35 | 43 | 64)) {
                            tr("No clips match this filter", "Filter tanpa hasil")
                        } else {
                            tr("No matching clips", "Tidak ada hasil")
                        },
                        tr("Ctrl + L to clear search", "Ctrl + L untuk reset pencarian"),
                    )
                } else if a.only {
                    (
                        tr("No favorites yet", "Belum ada favorit"),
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
                        tr("Clipboard is empty", "Riwayat kosong"),
                        tr(
                            "Press Ctrl + C to copy an item",
                            "Tekan Ctrl + C untuk menyalin",
                        ),
                    )
                };
                g.rounded(Area(185, 203, 46, 53), 7, SUB);
                g.rounded(Area(187, 205, 42, 49), 6, BG);
                g.rounded(Area(196, 198, 24, 12), 4, ACCENT);
                g.rounded(Area(198, 200, 20, 8), 3, BG);
                for i in 0..3 {
                    g.rect(195, 219 + i * 11, if i == 2 { 15 } else { 26 }, 2, SUB);
                }
                g.center(Area(16, 271, 384, 30), 21, WHITE, title);
                g.center(Area(16, 306, 384, 24), 15, SUB, detail)
            }
            let term = a
                .search
                .folded
                .split_whitespace()
                .find(|t| !t.starts_with(['#', '+', '@', '~']) && !t.starts_with("on:"));
            for (row, &i) in list.iter().skip(a.top).take(ROWS).enumerate() {
                let y = 136 + row as i32 * ROW_H;
                if !g.visible(y, ROW_H)
                    || unsafe { RectVisible(g.0, &g.physical(0, y, WIDTH, ROW_H)) == 0 }
                {
                    continue;
                }

                let c = &a.h.0[i];
                let selected = a.selection.selected(c);
                let on = a.pos == a.top + row;
                let hover = hot.row() == Some(row);
                let heat = a
                    .heat(Hit::Paste(row))
                    .max(a.heat(Hit::Delete(row)))
                    .max(a.heat(Hit::Pin(row)))
                    .max(a.heat(Hit::More(row)));
                let mut shade = if hover && a.pointer.pressed == hot {
                    0x373d44
                } else {
                    shade_between(if on { 0x252a30 } else { ACTIVE }, 0x272c32, heat)
                };
                if row == 0
                    && a.flash
                        .as_ref()
                        .is_some_and(|(k, _)| k.as_ptr() == Arc::as_ptr(&c.data))
                {
                    if let Some((_, t)) = &a.flash {
                        shade = shade_between(
                            shade,
                            ACCENT,
                            0.14 * (1. - ease(t.elapsed().as_secs_f32() / 0.25)),
                        );
                    }
                }
                g.rounded(Area(14, y + 2, 388, ROW_H - 4), 6, shade);
                if selected {
                    g.rounded(Area(14, y + 1, 388, ROW_H - 3), 6, 0x33251d);
                    g.rect(14, y + 5, 3, 48, ACCENT);
                }
                if on {
                    g.rounded(Area(14, y + 4, 3, 51), 1, ACCENT);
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
                    g.thumb(thumb, y, false);
                    81
                } else if c.format == FILES && c.video() && details.is_none() && a.p.v[22] == 0 {
                    g.rounded(Area(22, y + 11, 46, 38), 4, EDGE);
                    81
                } else if let Some(rgb) = swatch {
                    g.rounded(Area(26, y + 11, 38, 38), 5, rgb);
                    81
                } else if c.format == 8 && a.p.v[22] == 0 {
                    if !a.defer_thumbs {
                        g.thumb(c, y, true);
                    } else {
                        g.rounded(Area(22, y + 11, 46, 38), 4, EDGE);
                    }
                    81
                } else {
                    let glyph = if hide {
                        ""
                    } else if c.video() {
                        ""
                    } else if c.format == FILES {
                        ""
                    } else if c.format == 8 {
                        ""
                    } else if is_link(&c.label) {
                        ""
                    } else if is_code(&c.label) {
                        ""
                    } else {
                        ""
                    };
                    g.rounded(Area(26, y + 11, 38, 38), 5, INK);
                    if hide
                        || a.p.hide_app
                        || a.extras.no_icons
                        || a.defer_thumbs
                        || c.source.is_none()
                        || !g.source_icon(c, y)
                    {
                        g.center(Area(26, y + 11, 38, 38), 17, WHITE, glyph);
                    }
                    81
                };
                if !hide && !a.manual.items.is_empty() {
                    if let Some(j) = a
                        .manual
                        .items
                        .iter()
                        .position(|k| k.as_ptr() == Arc::as_ptr(&c.data))
                    {
                        g.rounded(Area(52, y + 35, 22, 19), 4, ACCENT);
                        g.center(Area(52, y + 35, 22, 19), 12, INK, &(j + 1).to_string());
                    }
                }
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
                let age = if a.p.hide_age {
                    String::new()
                } else {
                    format!("  ·  {}", elapsed_label(now().saturating_sub(c.created)))
                };
                let mut info = if let Some(d) = details {
                    format!("{kind}  ·  {}{age}", d.detail)
                } else {
                    format!("{kind}{age}")
                };
                if !hide {
                    if let Some(tag) = &c.custom {
                        info = format!("{kind} / +{tag}{age}");
                    } else if let Some(source) = c.source.as_ref().filter(|_| !a.p.hide_app) {
                        info = format!("{kind} / {}{age}", source.to_uppercase());
                        if let Some(d) = details {
                            info.push_str("  ·  ");
                            info.push_str(&d.detail);
                        }
                    }
                }
                if c.until.is_some() && !hide {
                    info = format!("{} · {info}", tr("Temp", "Sementara"));
                }
                if c.copies > 1 && !hide {
                    info = format!("×{}  ·  {info}", c.copies);
                }
                g.text(
                    x,
                    y + 30,
                    304 - x,
                    12,
                    if details.is_some_and(|d| d.missing) {
                        0xff997d
                    } else if c.pin {
                        ACCENT
                    } else {
                        SUB
                    },
                    &info,
                );
                let text = if hide {
                    "•••• ••••"
                } else if let Some(label) = c.alias.as_deref() {
                    label
                } else {
                    &c.label[..c
                        .label
                        .char_indices()
                        .nth(120)
                        .map_or(c.label.len(), |z| z.0)]
                };
                g.text(x, y + 6, 300 - x, 16, WHITE, text);
                if !hide {
                    if let Some(term) = term {
                        g.highlight(x, y + 6, 300 - x, text, term)
                    }
                }
                if c.pin || heat > 0. || hover || on {
                    button(
                        Hit::Pin(row),
                        14,
                        if c.pin { "" } else { "" },
                        if c.pin {
                            ACCENT
                        } else if on {
                            SUB
                        } else {
                            shade_between(shade, SUB, heat)
                        },
                    );
                }
                if heat > 0. || hover || on {
                    button(
                        Hit::More(row),
                        16,
                        "⋯",
                        if on {
                            SUB
                        } else {
                            shade_between(shade, SUB, heat)
                        },
                    );
                    button(
                        Hit::Delete(row),
                        18,
                        "×",
                        if on {
                            SUB
                        } else {
                            shade_between(shade, SUB, heat)
                        },
                    );
                }
            }
            if list.len() > ROWS && (a.scroll || hot.row().is_some()) {
                g.rect(
                    407,
                    136 + (FOOT - 136) * a.top as i32 / list.len() as i32,
                    3,
                    (FOOT - 136) * ROWS as i32 / list.len() as i32,
                    SUB,
                )
            }
        }
    }
    if a.hint && !a.settings_open {
        let hint = match hot {
            Hit::Filter => tr("Filter clips", "Filter salinan"),
            Hit::More(_) => tr("More actions", "Tindakan lain"),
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
                if y > FOOT - 48 {
                    y - 30
                } else {
                    y + height + 1
                },
                124,
                27,
            );
            g.rounded(r, 5, EDGE);
            g.center(r, 14, WHITE, hint);
        }
    }
    if !g.visible(FOOT, HEIGHT - FOOT) {
        return;
    }
    g.rect(0, FOOT, WIDTH, HEIGHT - FOOT, INK);
    if a.manual.items.is_empty()
        && !a.settings_open
        && !a.private_session
        && !a.copied
        && !a.paused
        && !a.ready
        && a.status.is_empty()
        && a.selection.keys.is_empty()
        && a.selection.undo.is_empty()
        && a.job.is_none()
        && a.fly.is_none()
        && hot == Hit::None
        && a.query.is_empty()
    {
        if a.list().is_empty() {
            g.control(Area(18, FOOT + 9, 74, 24), INK, None);
            g.center(Area(18, FOOT + 9, 74, 24), 12, WHITE, "Ctrl+C");
            g.text(102, FOOT + 10, 180, 14, SUB, tr("Copy", "Salin"));
            g.control(Area(284, FOOT + 9, 32, 24), INK, None);
            g.center(Area(284, FOOT + 9, 32, 24), 12, WHITE, "F2");
            g.text(323, FOOT + 10, 79, 14, SUB, tr("Settings", "Setelan"));
            return;
        }
        for (x, dx, key, label) in [
            (18, 54, "Enter", tr("Paste", "Tempel")),
            (142, 58, "Space", tr("Preview", "Pratinjau")),
            (293, 34, "F2", tr("Settings", "Setelan")),
        ] {
            g.control(Area(x, FOOT + 9, dx, 24), INK, None);
            g.center(Area(x, FOOT + 9, dx, 24), 12, WHITE, key);
            g.text(x + dx + 9, FOOT + 10, 85, 14, WHITE, label);
        }
        return;
    }
    if !a.settings_open
        && a.fly.is_none()
        && !a.selection.undo.is_empty()
        && a.selection.keys.is_empty()
    {
        g.text(18, FOOT + 10, 238, 14, SUB, tr("Removed", "Dihapus"));
        button(
            Hit::Undo,
            14,
            tr("Undo   Ctrl+Z", "Batalkan   Ctrl+Z"),
            ACCENT,
        );
        return;
    }
    if a.settings_open
        && a.page == 4
        && a.ask.is_none()
        && (hot == Hit::Setting(4) || a.pointer.keyboard && a.cursor == 4)
    {
        if let Some((_, _, text)) = &a.latest {
            if !text.is_empty() {
                g.text(16, FOOT + 10, 384, 13, SUB, text);
                return;
            }
        }
    }
    let selected;
    let info =
        if !a.manual.items.is_empty() && !a.settings_open && a.status.is_empty() && !a.privacy {
            selected = format!(
                "{} {}/{}    Enter  ·  Win+V    Esc",
                if a.manual.paused {
                    tr("Paused", "Dijeda")
                } else {
                    tr("Queue", "Antrean")
                },
                a.manual.total - a.manual.items.len() + 1,
                a.manual.total
            );
            &selected
        } else if a.private_session && !a.settings_open && a.status.is_empty() {
            tr(
                "Private session · History stays temporary",
                "Sesi privat · Riwayat sementara",
            )
        } else if a.copied {
            tr("✓  Copied", "✓  Disalin")
        } else if a.fly.is_some() {
            tr(
                "← → Category    ↑ ↓ Item    Enter    Esc",
                "← → Kategori    ↑ ↓ Item    Enter    Esc",
            )
        } else if a.job.is_some() {
            tr("Saving…", "Menyimpan…")
        } else if !a.selection.keys.is_empty() {
            selected = format!(
                "{}   {}   ·   Ctrl+Enter  /  Ctrl+Shift+Q",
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
                "Update ready   F2  About   /   Restart VECTOR",
                "Update siap   F2  Tentang   /   Buka ulang",
            )
        } else {
            match hot {
                Hit::Close => tr("Esc  Hide panel", "Esc  Sembunyikan panel"),
                Hit::Pause if a.paused => tr("Resume history", "Lanjutkan riwayat"),
                Hit::Pause => tr(
                    "Right-click for 5, 15 or 30 minutes",
                    "Klik kanan untuk jeda 5, 15, 30 menit",
                ),
                Hit::Settings => tr("F2  Open Settings", "F2  Buka Settings"),
                Hit::More(_) => tr("More actions", "Tindakan lain"),
                Hit::Delete(_) => tr("Delete  Remove this clip", "Delete  Hapus item ini"),
                Hit::Pin(j) => {
                    if a.list().get(a.top + j).is_some_and(|&i| a.h.0[i].pin) {
                        tr("Ctrl+P  Unpin", "Ctrl+P  Lepas pin")
                    } else {
                        tr("Ctrl+P  Keep after quitting VECTOR", "Ctrl+P  Pin item ini")
                    }
                }
                Hit::Clear => tr(
                    "Right-click to clear by type or age",
                    "Klik kanan untuk hapus per jenis atau usia",
                ),
                Hit::ResetQuery => tr("Ctrl+L  Clear search", "Ctrl+L  Reset pencarian"),
                Hit::History | Hit::Pinned => tr("Tab  Switch history and pins", "Tab  Ganti tab"),
                Hit::Paste(_) => tr(
                    "Enter  Use     Ctrl+Shift+V  Plain text",
                    "Enter  Pakai     Ctrl+Shift+V  Teks biasa",
                ),
                Hit::Setting(j) => menu_items(a.page).get(j).map_or("", |&id| rows(a, id).1),
                Hit::Filter => tr(
                    "Filter by type, date, collection or app",
                    "Filter jenis, tanggal, koleksi atau aplikasi",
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
                    "Ctrl+1–5   F3 Preview   F4 Privacy   F2 Menu",
                    "Ctrl+1–5   F3 Lihat   F4 Privasi   F2 Menu",
                ),
            }
        };
    g.text(
        18,
        FOOT + 12,
        if a.p.v[21] == 1 && !a.settings_open {
            308
        } else {
            378
        },
        12,
        if a.status.is_empty() { SUB } else { ACCENT },
        info,
    );
    if a.p.v[21] == 1 && !a.settings_open {
        g.text(
            332,
            FOOT + 12,
            74,
            12,
            ACCENT,
            &format!("{:.1} MiB", a.ram as f64 / 1024.),
        )
    }
}
