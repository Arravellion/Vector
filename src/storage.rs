const STORAGE_DONE: u32 = WM_APP + 6;
enum DiskOp {
    Save,
    Backup,
    Restore,
}
type DiskJob = std::thread::JoinHandle<Option<History>>;
// One transaction at a time. A snapshot shares immutable clip buffers with the UI.
unsafe fn transaction(op: DiskOp, h: History, p: Prefs) -> Option<History> {
    match op {
        DiskOp::Save => {
            save(&h)?;
            Some(h)
        }
        DiskOp::Backup => {
            let f = auxiliary("pins.backup")?;
            fs::create_dir_all(f.parent()?).ok()?;
            let tmp = f.with_extension("part");
            fs::write(&tmp, crypt(&h.encode()?, true)?).ok()?;
            fs::rename(tmp, f).ok()?;
            Some(h)
        }
        DiskOp::Restore => {
            let f = auxiliary("pins.backup")?;
            if fs::metadata(&f).ok()?.len() > LIMIT as u64 + 65536 {
                return None;
            }
            let restored = History::decode(&crypt(&fs::read(f).ok()?, false)?)?;
            if restored.0.len() > p.count()
                || restored.0.iter().map(|c| c.data.len()).sum::<usize>() > p.limit()
            {
                return None;
            }
            save(&restored)?;
            Some(restored)
        }
    }
}
impl App {
    unsafe fn begin_io(&mut self, w: HWND, op: DiskOp, h: History) {
        if self.job.is_some() {
            return;
        }
        let dest = w as usize;
        let prefs = self.p.clone();
        self.job = std::thread::Builder::new()
            .name("VECTOR storage".into())
            .stack_size(512 * 1024)
            .spawn(move || {
                let result = transaction(op, h, prefs);
                PostMessageW(dest as HWND, STORAGE_DONE, 0, 0);
                result
            })
            .ok();
        self.status = if self.job.is_some() {
            self.p.tr("Working…", "Memproses…")
        } else {
            self.p.tr("Save failed", "Gagal menyimpan")
        };
    }
    unsafe fn finish_io(&mut self, w: HWND) {
        let Some(job) = self.job.take() else { return };
        if let Ok(Some(h)) = job.join() {
            self.h = h;
            self.search.valid = false;
            self.status = self.p.tr("Saved", "Tersimpan");
        } else {
            self.status = self.p.tr(
                "Failed · Check file and limits",
                "Gagal · Cek file dan batas data",
            )
        }
        self.clamp();
        let queued = std::mem::take(&mut self.inbox.0);
        self.receive(w, queued.into_iter());
    }
}
