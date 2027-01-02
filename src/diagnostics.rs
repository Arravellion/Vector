thread_local! {static LISTENING:std::cell::Cell<bool>=const{std::cell::Cell::new(true)};}
impl App {
    fn hit_at(&self, x: i32, y: i32) -> Hit {
        if !self.settings_open && self.edit.is_null() && (66..94).contains(&y) {
            for (i, tag) in self.search.folded.split_whitespace().take(3).enumerate() {
                if facet(tag) == 0 {
                    break;
                }
                if Hit::Chip(i).area(0).has(x, y) {
                    return Hit::Chip(i);
                }
            }
        }
        if !self.settings_open && !self.selection.undo.is_empty() && Hit::Undo.area(0).has(x, y) {
            return Hit::Undo;
        }
        if self.diag && y >= 52 {
            return (0..4)
                .map(Hit::Diagnostic)
                .find(|h| h.area(4).has(x, y))
                .unwrap_or_default();
        }
        self.viewport().hit(x, y)
    }
    fn metrics(&self) -> [(&'static str, String); 9] {
        let t = |en, id| self.p.tr(en, id);
        [
            (
                t("Clipboard listener", "Pemantau clipboard"),
                if LISTENING.get() {
                    t("Connected", "Tersambung")
                } else {
                    t("Disconnected", "Terputus")
                }
                .into(),
            ),
            (
                "Win + V",
                if self.p.v[5] == 0 {
                    t("Disabled", "Nonaktif")
                } else {
                    shortcut::mode()
                }
                .to_owned()
                    + &self
                        .open_ms
                        .map(|n| format!(" / {n} ms"))
                        .unwrap_or_default(),
            ),
            (
                t("History", "Riwayat"),
                format!("{:02} / {:02}", self.h.0.len(), self.p.count()),
            ),
            (
                t("Clipboard data", "Data clipboard"),
                format!(
                    "{:.2} MiB",
                    self.h.0.iter().map(|c| c.data.len()).sum::<usize>() as f64 / MB as f64
                ),
            ),
            (
                t("Private working set", "RAM privat"),
                self.sample
                    .private
                    .map_or_else(|| "—".into(), |n| format!("{:.2} MiB", n as f64 / 1024.)),
            ),
            (
                t("Private bytes", "Komit privat"),
                format!("{:.2} MiB", self.sample.commit as f64 / 1024.),
            ),
            (
                "GDI / Handles",
                format!("{} / {}", self.sample.gdi, self.sample.handles),
            ),
            (
                t("Total working set", "Total working set"),
                format!("{:.2} MiB", self.ram as f64 / 1024.),
            ),
            (
                "CPU",
                self.cpu.map_or_else(
                    || {
                        if self.cpu_start.is_some() {
                            "…".into()
                        } else {
                            "—".into()
                        }
                    },
                    |n| format!("{n:.2}%"),
                ),
            ),
        ]
    }
    fn cache_kib(&self) -> usize {
        let bytes = SURFACE.with(|s| {
            s.try_borrow()
                .ok()
                .and_then(|slot| {
                    slot.as_ref()
                        .map(|c| c.6.borrow().0.iter().map(|t| t.bgra.len()).sum::<usize>())
                })
                .unwrap_or(0)
        });
        (bytes
            + self
                .file_details
                .iter()
                .filter_map(|f| f.thumb.as_ref())
                .map(|c| c.data.len())
                .sum::<usize>())
        .div_ceil(1024)
    }
    fn draw_diag(&self, g: &Canvas) {
        let t = |en, id| self.p.tr(en, id);
        g.text(20, 61, 380, 12, SUB, t("SYSTEM STATUS", "STATUS SISTEM"));
        g.text(20, 174, 158, 12, SUB, t("RESOURCES", "SUMBER DAYA"));
        let cache = (g.6.borrow().0.iter().map(|t| t.bgra.len()).sum::<usize>()
            + self
                .file_details
                .iter()
                .filter_map(|f| f.thumb.as_ref())
                .map(|c| c.data.len())
                .sum::<usize>())
        .div_ceil(1024);
        g.draw(
            Area(178, 174, 215, 19),
            12,
            SUB,
            &format!(
                "{} KiB  /  {}",
                cache,
                if !self.animate || self.p.v[23] == 1 {
                    "Off"
                } else if self.p.v[23] == 2 {
                    "Light"
                } else {
                    "Full"
                }
            ),
            DT_RIGHT,
        );
        let live;
        let data = if let Some(rows) = &self.diag_data {
            rows
        } else {
            live = self.metrics();
            &live
        };
        for (j, (label, val)) in data.iter().enumerate() {
            let y = if j < 4 {
                81 + j as i32 * 23
            } else {
                195 + (j as i32 - 4) * 24
            };
            g.rounded(Area(16, y, 384, 22), 4, ACTIVE);
            g.text(25, y + 1, 208, 14, WHITE, label);
            g.right(
                389,
                y + 1,
                if j == 0 && LISTENING.get() {
                    0x65c98a
                } else {
                    WHITE
                },
                val,
            );
        }
        for (i, label) in [
            t("Refresh", "Ukur ulang"),
            t("Copy diagnostics", "Salin diagnostik"),
            t("Reconnect", "Sambung ulang"),
            t("Release cache", "Lepas cache"),
        ]
        .iter()
        .enumerate()
        {
            let h = Hit::Diagnostic(i);
            g.rounded(h.area(4), 6, shade_between(ACTIVE, 0x393f46, self.heat(h)));
            g.center(h.area(4), 14, WHITE, label);
        }
        g.rect(0, FOOT, WIDTH, HEIGHT - FOOT, INK);
        g.center(
            Area(8, FOOT, 400, 40),
            13,
            SUB,
            if !self.status.is_empty() {
                self.status
            } else {
                t(
                    "F5  Refresh     F6  Reconnect     Esc  Back",
                    "F5  Ukur     F6  Sambung     Esc  Kembali",
                )
            },
        );
    }
    unsafe fn diagnostic_action(&mut self, w: HWND, i: usize) {
        match i {
            0 => {
                PostMessageW(w, WM_KEYDOWN, VK_F5 as _, 0);
            }
            1 => {
                let mut s = format!("VECTOR v{}", env!("CARGO_PKG_VERSION"));
                for (label, value) in self.metrics() {
                    s.push_str(&format!("\r\n{label}: {value}"));
                }
                s.push_str("\r\n");
                s.push_str(shortcut::diagnostic(false));
                s.push_str(&format!(
                    "\r\nPanel DPI: {} / {} Hz\r\nLast paint: {} us / drag blits: {}",
                    client_scale(w),
                    self.hz,
                    FRAME_US.get(),
                    DRAG_BLITS.get()
                ));
                s.push_str(&format!("\r\nPreview KiB: {}\r\nMotion: {}\r\nUpdate error: {}\r\nLast successful check (Unix): {}",self.cache_kib(),self.animate && self.p.v[23]!=1,self.update_error,self.last_checked.unwrap_or_default()));
                self.status = if Clip::new(
                    13,
                    wide(&s).into_iter().flat_map(u16::to_le_bytes).collect(),
                )
                .is_some_and(|c| write(w, &c))
                {
                    self.own = GetClipboardSequenceNumber();
                    self.p.tr("Copied", "Disalin")
                } else {
                    self.p.tr("Copy failed", "Gagal menyalin")
                };
            }
            2 => {
                if !LISTENING.get() {
                    LISTENER_RETRIES.set(3);
                    reconnect_listener(w);
                }
                PostMessageW(w, RECONNECT, 0, 0);
            }
            _ => {
                self.file_details = Vec::new();
                release_surface();
                self.status = self
                    .p
                    .tr("Preview cache released", "Cache pratinjau dilepas");
            }
        }
    }
}
#[test]
fn diagnostics_routes_never_activate_hidden_settings() {
    let mut a = App::default();
    a.settings(true);
    a.page = 4;
    a.diag = true;
    assert_eq!(a.hit_at(93, 170), Hit::None);
    assert_eq!(a.hit_at(120, 330), Hit::Diagnostic(0));
    assert_eq!(a.hit_at(280, 380), Hit::Diagnostic(3));
    assert_eq!(a.hit_at(300, 20), Hit::Back);
    a.settings(false);
    assert!(!a.diag);
}

#[derive(Default)]
struct Sample {
    working: usize,
    private: Option<usize>,
    commit: usize,
    handles: u32,
    gdi: u32,
}
unsafe fn sample_process() -> Sample {
    let process = GetCurrentProcess();
    let mut info: PROCESS_MEMORY_COUNTERS_EX2 = zeroed();
    info.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
    let extended = GetProcessMemoryInfo(
        process,
        (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
        info.cb,
    ) != 0;
    if !extended {
        info.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        GetProcessMemoryInfo(
            process,
            (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
            info.cb,
        );
    }
    let mut handles = 0;
    GetProcessHandleCount(process, &mut handles);
    Sample {
        working: info.WorkingSetSize / 1024,
        private: extended.then_some(info.PrivateWorkingSetSize / 1024),
        commit: info.PrivateUsage / 1024,
        handles,
        gdi: GetGuiResources(process, GR_GDIOBJECTS),
    }
}
