const BG: u32 = 0x141619;
const INK: u32 = 0x0b0c0e;
const WHITE: u32 = 0xf3f4f3;
const SUB: u32 = 0xadb1b7;
const YELLOW: u32 = 0xfff700;
const EDGE: u32 = 0x323539;
const ACTIVE: u32 = 0x272a2d;
fn rows(a: &App, i: usize) -> (&'static str, &'static str, String) {
    let v = &a.p.v;
    let on = |b: bool| if b { "Aktif" } else { "Nonaktif" }.to_string();
    match i {
        0 => (
            "Shortcut global",
            "Pilih kombinasi yang tersedia",
            SHORTCUTS[v[0]].into(),
        ),
        1 => (
            "Auto-paste",
            "Jika nonaktif, item hanya disalin",
            on(v[1] == 0),
        ),
        2 => (
            "Mulai bersama Windows",
            "Aktif di latar saat login",
            on(v[2] == 1),
        ),
        3 => (
            "Suara notifikasi",
            "Saat salinan baru direkam",
            on(v[3] == 1),
        ),
        4 => ("Jeda riwayat Relay", "Abaikan salinan baru", on(a.paused)),
        5 => ("Ganti Win + V", "Gunakan panel Relay", on(v[5] == 1)),
        30 => (
            "Clipboard Windows",
            "Kelola riwayat dan sinkronisasi",
            "Buka  ↗".into(),
        ),
        6 => (
            "Samarkan teks sensitif",
            "Samarkan kode dan token",
            on(v[6] == 0),
        ),
        7 => ("Rekam teks", "Termasuk tautan dan kode", on(v[7] == 0)),
        8 => ("Rekam gambar", "Bitmap 24 dan 32 bit", on(v[8] == 0)),
        9 => (
            "Abaikan aplikasi",
            "Satu nama .exe per baris",
            "Edit  ↗".into(),
        ),
        10 => (
            "Bersihkan riwayat",
            "Pertahankan semua sematan",
            "Bersihkan".into(),
        ),
        11 => ("Hapus semua item", "Sematan ikut dihapus", "Hapus".into()),
        12 => (
            "Jumlah item",
            "Item lama tanpa pin dihapus dulu",
            format!("{} item", a.p.count()),
        ),
        13 => (
            "Batas data riwayat",
            "Termasuk data sematan",
            format!("{} MiB", a.p.limit() / MB),
        ),
        14 => (
            "Batas per salinan",
            "Maksimal sesuai batas total",
            format!("{} MiB", SINGLE[v[14]]),
        ),
        15 => (
            "Hapus otomatis",
            "Hanya item tanpa pin",
            ["Tidak pernah", "15 menit", "1 jam", "12 jam"][v[15]].into(),
        ),
        16 => (
            "Backup sematan",
            "Timpa pins.backup di folder data",
            "Simpan".into(),
        ),
        17 => (
            "Pulihkan backup",
            "Ganti semua item dengan isi backup",
            "Pulihkan".into(),
        ),
        18 => (
            "Posisi panel",
            "Seret judul untuk simpan posisi",
            ["Terakhir", "Dekat kursor", "Tengah layar", "Dekat teks"][v[18]].into(),
        ),
        19 => (
            "Tutup saat pindah fokus",
            "Berlaku pada panel riwayat",
            on(v[19] == 0),
        ),
        20 => ("Always on top", "Di depan aplikasi lain", on(v[20] == 0)),
        21 => ("Indikator RAM", "Sampel saat membuka panel", on(v[21] == 1)),
        22 => (
            "Pratinjau gambar",
            "Tampilkan miniatur di riwayat",
            on(v[22] == 0),
        ),
        23 => (
            "Atur ulang posisi",
            "Pindahkan ke tengah layar aktif",
            "Tengahkan".into(),
        ),
        24 => (
            "Relay",
            "Rust  /  Win32  /  x64",
            concat!("v", env!("CARGO_PKG_VERSION")).into(),
        ),
        25 => (
            "Sematan lokal",
            "Enkripsi terikat akun Windows",
            "DPAPI".into(),
        ),
        26 => (
            "Data clipboard",
            "Ukuran mentah dalam riwayat",
            format!(
                "{:.2} MiB",
                a.h.0.iter().map(|c| c.data.len()).sum::<usize>() as f64 / MB as f64
            ),
        ),
        27 => (
            "Memori proses",
            "RAM saat panel dibuka",
            format!("{:.1} MiB", a.ram as f64 / 1024.),
        ),
        28 => (
            "Folder data",
            "Sematan, preferensi dan cadangan",
            "Buka  ↗".into(),
        ),
        _ => (
            "Keluar dari Relay",
            "Hapus riwayat sementara",
            "Keluar".into(),
        ),
    }
}
fn layout(g: &Canvas, a: &App) {
    let hot = a.pointer.hot;
    let fade = |color: u32| -> u32 {
        let step = a.fade.min(4);
        let channel =
            |shift: u32| (((BG >> shift) & 255) * (4 - step) + ((color >> shift) & 255) * step) / 4;
        channel(0) | (channel(8) << 8) | (channel(16) << 16)
    };
    let fill = |h: Hit, c: u32| {
        let Area(x, y, w, d) = h.area(a.page);
        g.rect(x, y, w, d, c)
    };
    let button = |h: Hit, size: i32, text: &str, normal: u32| {
        let mut color = normal;
        if h == hot {
            let danger = matches!(h, Hit::Close | Hit::Delete(_) | Hit::Clear);
            let down = a.pointer.pressed == h;
            fill(
                h,
                fade(match (danger, down) {
                    (true, true) => 0x903729,
                    (true, false) => 0x502a28,
                    (false, true) => 0x454842,
                    _ => 0x34383d,
                }),
            );
            color = if danger { 0xffb39e } else { WHITE }
        }
        g.center(h.area(a.page), size, color, text);
    };
    g.rect(0, 0, 416, 540, 0x414449);
    g.rect(1, 1, 414, 538, BG);
    if g.visible(1, 50) {
        g.rect(1, 1, 414, 50, INK);
        for i in 0..3 {
            for y in 0..14 {
                g.rect(18 + 7 * i + (13 - y) / 3, 19 + y, 4, 1, YELLOW)
            }
        }
        g.center(Area(45, 1, 68, 50), 19, WHITE, "RELAY");
        if a.settings_open {
            g.rect(125, 18, 1, 16, EDGE);
            g.center(Area(132, 1, 70, 50), 14, SUB, "Settings");
            button(Hit::Back, 14, "‹  Kembali", WHITE);
        } else {
            button(
                Hit::Pause,
                14,
                if a.paused { "Resume" } else { "Pause" },
                if a.paused { YELLOW } else { WHITE },
            );
            g.rect(269, 18, 1, 16, EDGE);
            button(Hit::Settings, 14, "Settings", WHITE)
        }
        g.rect(362, 18, 1, 16, EDGE);
        button(Hit::Close, 20, "×", SUB);
    }
    if !g.visible(52, 488) {
        return;
    }
    if a.settings_open {
        for (i, name) in ["Umum", "Privasi", "Data", "Tampilan", "Tentang"]
            .iter()
            .enumerate()
        {
            let h = Hit::Tab(i);
            if i == a.page {
                fill(h, YELLOW);
                g.center(h.area(a.page), 14, INK, name)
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
                "01   /   SHORTCUT DAN STARTUP",
                "02   /   KEAMANAN DAN PRIVASI",
                "03   /   RIWAYAT DAN CADANGAN",
                "04   /   TAMPILAN DAN POSISI",
                "05   /   INFORMASI APLIKASI",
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
            let on = j == a.cursor;
            let hovered = hot == Hit::Setting(j);
            let passive = (24..28).contains(&i);
            if hovered || on {
                fill(
                    Hit::Setting(j),
                    if hovered {
                        if a.pointer.pressed == hot {
                            0x404444
                        } else {
                            fade(0x303438)
                        }
                    } else {
                        0x202225
                    },
                )
            }
            if on && !passive {
                g.rect(14, y, 3, height - 1, YELLOW)
            }
            g.text(22, mid + 6, 232, 15, WHITE, title);
            g.text(22, mid + 30, 230, 13, SUB, desc);
            let warning = matches!(i, 11 | 17 | 29) || a.ask == Some(i);
            let value = if a.ask == Some(i) { "Konfirmasi" } else { &val };
            let col = if passive || value == "Nonaktif" {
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
        g.rect(16, 62, 384, 36, ACTIVE);
        g.rect(16, 62, 3, 36, YELLOW);
        g.text(29, 68, 19, 16, YELLOW, ">");
        if a.query.is_empty() {
            g.text(50, 69, 285, 15, SUB, "Cari di riwayat");
            g.text(
                331,
                72,
                63,
                12,
                SUB,
                &format!("{:02} / {:02}", a.h.0.len(), a.p.count()),
            )
        } else {
            g.text(
                50,
                68,
                306,
                16,
                WHITE,
                &String::from_utf16_lossy(&a.query[a.query.len().saturating_sub(34)..]),
            );
            button(Hit::ResetQuery, 18, "×", SUB)
        }
        for (h, t, on) in [
            (Hit::History, "Riwayat", !a.only),
            (Hit::Pinned, "Pinned", a.only),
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
                if a.confirm {
                    "Yakin hapus?"
                } else {
                    "Hapus riwayat"
                },
                if a.confirm { 0xffaa88 } else { SUB },
            )
        }
        if g.visible(136, 360) {
            let list = a.list();
            if list.is_empty() {
                let (title, detail) = if !a.query.is_empty() {
                    ("Tidak ada hasil", "Ctrl + L untuk menghapus pencarian")
                } else if a.only {
                    ("Belum ada sematan", "Pilih item lalu tekan Ctrl + P")
                } else if a.paused {
                    ("Riwayat dijeda", "Klik Resume untuk merekam kembali")
                } else {
                    ("Riwayat kosong", "Salin teks atau gambar dengan Ctrl + C")
                };
                g.text(35, 259, 380, 21, WHITE, title);
                g.text(35, 294, 388, 15, SUB, detail)
            }
            for (row, &i) in list.iter().skip(a.top).take(6).enumerate() {
                let y = 136 + row as i32 * 60;
                if !g.visible(y, 60) {
                    continue;
                }
                let c = &a.h.0[i];
                let on = a.pos == a.top + row;
                if hot.row() == Some(row) {
                    g.rect(
                        14,
                        y,
                        388,
                        59,
                        if hot == Hit::Paste(row) && a.pointer.pressed == hot {
                            0x404344
                        } else {
                            fade(0x2a2e32)
                        },
                    )
                }
                if on {
                    g.rect(14, y, 3, 59, YELLOW)
                }
                let hide = c.private && a.p.v[6] == 0;
                let x = if c.format == 8 && a.p.v[22] == 0 {
                    g.thumb(c, y);
                    81
                } else {
                    g.text(
                        24,
                        y + 21,
                        30,
                        12,
                        if on { YELLOW } else { SUB },
                        &format!("{:02}", a.top + row + 1),
                    );
                    54
                };
                let kind = if hide {
                    "SENSITIF"
                } else if c.format == 8 {
                    "IMAGE"
                } else if c.label.starts_with("https://") || c.label.starts_with("http://") {
                    "LINK"
                } else {
                    "TEXT"
                };
                g.text(x, y + 7, 250, 12, if c.pin { YELLOW } else { SUB }, kind);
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
                g.rect(18, y + 59, 378, 1, EDGE)
            }
            if list.len() > 6 {
                g.rect(
                    409,
                    136 + 360 * a.top as i32 / list.len() as i32,
                    2,
                    2160 / list.len() as i32,
                    SUB,
                )
            }
        }
    }
    if !g.visible(498, 41) {
        return;
    }
    g.rect(1, 498, 414, 41, INK);
    let info = if a.job.is_some() {
        "Menyimpan…"
    } else if !a.status.is_empty() {
        a.status
    } else {
        match hot {
            Hit::Close => "Esc  Sembunyikan panel",
            Hit::Pause if a.paused => "Lanjutkan riwayat Relay",
            Hit::Pause => "Abaikan salinan baru di Relay",
            Hit::Settings => "F2  Buka Settings",
            Hit::Delete(_) => "Delete  Hapus item ini",
            Hit::Pin(j) => {
                if a.list().get(a.top + j).is_some_and(|&i| a.h.0[i].pin) {
                    "Ctrl+P  Lepas sematan"
                } else {
                    "Ctrl+P  Simpan setelah Relay ditutup"
                }
            }
            Hit::Clear => "Hapus semua item tanpa pin",
            Hit::ResetQuery => "Ctrl+L  Kosongkan pencarian",
            Hit::History | Hit::Pinned => "Tab  Beralih antara Riwayat dan Pinned",
            Hit::Setting(_) => "Klik untuk mengubah   ·   Esc  Kembali",
            _ if a.settings_open => "Tab  Menu    ↑↓  Pilih    Enter  Ubah    Esc  Kembali",
            _ if a.paused => "PAUSED  //  Salinan baru diabaikan",
            _ if !a.query.is_empty() => "Ctrl+L  Reset    ↑↓  Pilih    Enter  Gunakan",
            _ if a.p.v[1] == 0 => "Enter  Paste     Ctrl+P  Pin     F2  Settings",
            _ => "Enter  Copy      Ctrl+P  Pin     F2  Settings",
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
