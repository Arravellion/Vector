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
    // A single delayed write per burst. Explicit removal invalidates older recovery data.
    unsafe fn checkpoint(&self, w: HWND, removed: bool) {
        KillTimer(w, 19);
        if self.p.remember && !self.private_session && !self.privacy {
            if removed {
                let _ = purge_session();
            }
            if !(self.locked && self.p.clear_lock)
                && self.h.0.iter().any(|c| {
                    !c.pin && !c.private && c.until.is_none() && matches!(c.format, 8 | 13)
                })
            {
                SetTimer(w, 19, 2500, None);
            }
        }
    }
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
        let before = self.snapshot(w);
        if let Ok(Some(h)) = job.join() {
            self.h = h;
            self.checkpoint(w, true);
            self.search.valid = false;
            self.status = self.p.tr("Saved", "Tersimpan");
        } else {
            self.status = self.p.tr(
                "Failed · Check file and limits",
                "Gagal · Cek file dan batas data",
            )
        }
        if std::mem::take(&mut self.drop_after_io) {
            self.h.clear_unpinned();
            self.search.valid = false;
        }
        self.clamp();
        self.animate_list(w, before);
        let queued = std::mem::take(&mut self.inbox.0);
        self.receive(w, queued.into_iter());
    }
}

fn purge_session() -> Option<()> {
    for file in ["history.bin", "history.part"] {
        if let Err(e) = fs::remove_file(auxiliary(file)?) {
            if e.kind() != std::io::ErrorKind::NotFound {
                return None;
            }
        }
    }
    Some(())
}
unsafe fn save_session(h: &History) -> Option<()> {
    let b = h.archive(true)?;
    if b.len() == 4 {
        return purge_session();
    }
    let file = auxiliary("history.bin")?;
    let tmp = file.with_extension("part");
    fs::create_dir_all(file.parent()?).ok()?;
    fs::write(&tmp, crypt(&b, true)?).ok()?;
    fs::rename(tmp, file).ok()
}
unsafe fn restore_session(h: &mut History, p: &Prefs) {
    let Some(file) = auxiliary("history.bin") else {
        return;
    };
    let saved = (|| {
        if fs::metadata(&file).ok()?.len() > (4 * MB + 65536) as u64 {
            return None;
        }
        History::unpack(&crypt(&fs::read(&file).ok()?, false)?, true)
    })();
    let _ = purge_session();
    if let Some(mut recent) = saved {
        recent.expire(p, now());
        for clip in recent.0.into_iter().rev() {
            if clip.data.len() <= p.single()
                && !h
                    .0
                    .iter()
                    .any(|c| c.format == clip.format && c.data == clip.data)
            {
                h.insert_clip(clip, p);
            }
        }
    }
}
