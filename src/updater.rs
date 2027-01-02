static AVAILABLE: std::sync::Mutex<Option<(String, usize, String)>> = std::sync::Mutex::new(None);
fn cancelled() -> bool {
    auxiliary("updates.cancel").is_some_and(|p| p.exists())
}
fn discard_package() {
    for name in [
        "upgrade.ready",
        "upgrade.bin",
        "upgrade.tmp",
        "upgrade.marker.tmp",
    ] {
        if let Some(p) = auxiliary(name) {
            let _ = fs::remove_file(p);
        }
    }
}
const UPDATE_PROGRESS: u32 = WM_APP + 23;
use windows_sys::Win32::Networking::WinInet::*;
const AUTO_CHECK: u32 = WM_APP + 16;
const MAX_SETUP: usize = 8 * MB;
fn installed() -> bool {
    let Some(root) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return false;
    };
    let dir = root.join("Programs").join("Vector");
    std::env::current_exe().is_ok_and(|p| p == dir.join("Vector.exe"))
        && dir.join("Uninstall.exe").is_file()
}
fn auto_enabled() -> bool {
    installed() && auxiliary("updates.off").is_some_and(|f| !f.exists())
}
struct Internet(*mut std::ffi::c_void);
impl Drop for Internet {
    fn drop(&mut self) {
        unsafe {
            InternetCloseHandle(self.0);
        }
    }
}
fn report(value: u32) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout().lock(), "{value}");
}
unsafe fn network_failure() -> UpdateError {
    if GetLastError() == 12002 {
        UpdateError::Timeout
    } else {
        UpdateError::Network
    }
}
unsafe fn fetch(url: &str, cap: usize, expected: usize) -> Result<Vec<u8>, UpdateError> {
    match request(url, cap, expected) {
        Err(UpdateError::Network | UpdateError::Timeout | UpdateError::Server) => {
            std::thread::sleep(std::time::Duration::from_millis(750));
            request(url, cap, expected)
        }
        result => result,
    }
}
unsafe fn request(url: &str, cap: usize, expected: usize) -> Result<Vec<u8>, UpdateError> {
    use UpdateError::*;
    let h = InternetOpenW(
        wide(concat!("VECTOR/", env!("CARGO_PKG_VERSION"))).as_ptr(),
        INTERNET_OPEN_TYPE_PRECONFIG,
        nil(),
        nil(),
        0,
    );
    if h.is_null() {
        return Err(network_failure());
    }
    let _session = Internet(h);
    for opt in [
        INTERNET_OPTION_CONNECT_TIMEOUT,
        INTERNET_OPTION_RECEIVE_TIMEOUT,
        INTERNET_OPTION_SEND_TIMEOUT,
    ] {
        let mut ms = 15000u32;
        InternetSetOptionW(h, opt, (&mut ms as *mut u32).cast(), 4);
    }
    let request = InternetOpenUrlW(
        h,
        wide(url).as_ptr(),
        nil(),
        0,
        INTERNET_FLAG_NO_COOKIES
            | INTERNET_FLAG_NO_AUTH
            | INTERNET_FLAG_RELOAD
            | INTERNET_FLAG_NO_CACHE_WRITE
            | INTERNET_FLAG_NO_UI,
        0,
    );
    if request.is_null() {
        return Err(network_failure());
    }
    let _req = Internet(request);
    let mut code = 0u32;
    let mut n = 4;
    if HttpQueryInfoW(
        request,
        HTTP_QUERY_STATUS_CODE | HTTP_QUERY_FLAG_NUMBER,
        (&mut code as *mut u32).cast(),
        &mut n,
        nil(),
    ) == 0
    {
        return Err(network_failure());
    }
    match code {
        200 => {}
        403 | 429 => return Err(Rate),
        500..=599 => return Err(Server),
        _ => return Err(Http(code)),
    }
    let mut address = [0u16; 4096];
    let mut len = 8192;
    if InternetQueryOptionW(
        request,
        INTERNET_OPTION_URL,
        address.as_mut_ptr().cast(),
        &mut len,
    ) == 0
    {
        return Err(network_failure());
    }
    let end = address.iter().position(|&c| c == 0).ok_or(Redirect)?;
    let final_url = String::from_utf16(&address[..end]).map_err(|_| Redirect)?;
    if !permitted_redirect(url, &final_url) {
        return Err(Redirect);
    }
    let mut out = Vec::with_capacity(expected);
    let mut progress = 0;
    if cap != 0 {
        let mut chunk = [0u8; 32768];
        loop {
            if expected != 0 && cancelled() {
                return Err(Cancelled);
            }
            let mut count = 0;
            if InternetReadFile(
                request,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut count,
            ) == 0
            {
                return Err(network_failure());
            }
            if count == 0 {
                break;
            }
            if out.len() + count as usize > cap {
                return Err(Integrity);
            }
            out.extend_from_slice(&chunk[..count as usize]);
            if expected != 0 {
                let percent = out.len() * 100 / expected;
                if percent >= progress + 5 || percent == 100 {
                    progress = percent;
                    report(percent as u32);
                }
            }
        }
    }
    Ok(out)
}
unsafe fn matches_setup(data: &[u8], digest: &str) -> bool {
    if !data.starts_with(b"MZ") || data.len() > MAX_SETUP {
        return false;
    }
    let mut hash = [0u8; 32];
    BCryptHash(
        BCRYPT_SHA256_ALG_HANDLE,
        nil(),
        0,
        data.as_ptr(),
        data.len() as u32,
        hash.as_mut_ptr(),
        32,
    ) == 0
        && digest.eq_ignore_ascii_case(&hash.iter().map(|b| format!("{b:02x}")).collect::<String>())
}
unsafe fn check_version(auto: bool, manual: bool) -> Result<usize, UpdateError> {
    use UpdateError::*;
    let release = stable_release(&fetch(&release_api(), 256 * 1024, 0)?)?;
    let ver = release.version;
    if !newer_release(&ver) {
        return Ok(1);
    }
    use std::io::Write;
    let _ = writeln!(
        std::io::stdout().lock(),
        "release {} {} {}",
        ver,
        release.bytes,
        release.summary
    );
    if !manual
        && auxiliary("updates.skip")
            .and_then(|p| fs::read_to_string(p).ok())
            .as_deref()
            == Some(&ver)
    {
        return Ok(5);
    }
    if cancelled() {
        return Err(Cancelled);
    }
    if !auto || !auto_enabled() {
        return Ok(2);
    }
    if release.bytes > MAX_SETUP {
        return Err(Integrity);
    }
    let name = format!("Vector-Setup-{ver}-x64.exe");
    let manifest = fetch(&release.checks, 8192, 0)?;
    let digest = checksum_line(
        std::str::from_utf8(&manifest).map_err(|_| Integrity)?,
        &name,
    )
    .ok_or(Integrity)?;
    report(0);
    let setup = fetch(&release.installer, release.bytes, release.bytes)?;
    if setup.len() != release.bytes || !matches_setup(&setup, digest) {
        return Err(Integrity);
    }
    if !auto_enabled() {
        return Ok(2);
    }
    if cancelled() {
        return Err(Cancelled);
    }
    let result = stage(&ver, digest, setup).ok_or(Storage);
    if result.is_err() {
        discard_package();
    }
    result
}
fn worker_result(result: Result<usize, UpdateError>) -> i32 {
    use UpdateError::*;
    match result {
        Ok(n) => n as i32,
        Err(Cancelled) => 4,
        Err(Network) => 10,
        Err(Timeout) => 11,
        Err(Rate) => 12,
        Err(Server) => 13,
        Err(Metadata) => 14,
        Err(Missing | Http(404)) => 15,
        Err(Integrity) => 16,
        Err(Storage) => 17,
        Err(Redirect) => 18,
        Err(Http(_)) => 19,
    }
}
unsafe fn stage(ver: &str, digest: &str, setup: Vec<u8>) -> Option<usize> {
    let pkg = auxiliary("upgrade.bin")?;
    fs::create_dir_all(pkg.parent()?).ok()?;
    let tmp = auxiliary("upgrade.tmp")?;
    fs::write(&tmp, setup).ok()?;
    fs::rename(&tmp, &pkg).ok()?;
    let marker = crypt(format!("{ver}\n{digest}").as_bytes(), true)?;
    let ready = auxiliary("upgrade.ready")?;
    let tmp = auxiliary("upgrade.marker.tmp")?;
    fs::write(&tmp, marker).ok()?;
    if !auto_enabled() {
        let _ = fs::remove_file(tmp);
        return None;
    }
    fs::rename(tmp, ready).ok()?;
    Some(3)
}
unsafe fn apply_pending(background: bool) -> Option<()> {
    use std::os::windows::fs::OpenOptionsExt;
    if !auto_enabled() {
        return None;
    }
    if auxiliary("defer.update")
        .and_then(|p| fs::metadata(p).ok()?.modified().ok()?.elapsed().ok())
        .is_some_and(|d| d.as_secs() < 86400)
    {
        return None;
    }
    let marker = auxiliary("upgrade.ready")?;
    let settings = auxiliary("settings.dat")?;
    if settings.exists() {
        if fs::metadata(&settings).ok()?.len() > 4096 {
            return None;
        }
        Prefs::parse(&fs::read(settings).ok()?)?;
    }
    if fs::metadata(&marker).ok()?.len() > 4096 {
        return None;
    }
    let txt = String::from_utf8(crypt(&fs::read(&marker).ok()?, false)?).ok()?;
    let (ver, digest) = txt.split_once('\n')?;
    let pkg = auxiliary("upgrade.bin")?;
    if !newer_release(ver) || fs::metadata(&pkg).ok()?.len() > MAX_SETUP as u64 {
        let _ = fs::remove_file(marker);
        return None;
    }
    let exe = auxiliary("Vector-upgrade.exe")?;
    fs::rename(&pkg, &exe).ok()?;
    let Ok(_lock) = fs::OpenOptions::new().read(true).share_mode(1).open(&exe) else {
        let _ = fs::rename(&exe, &pkg);
        return None;
    };
    let Ok(data) = fs::read(&exe) else {
        drop(_lock);
        let _ = fs::rename(&exe, &pkg);
        return None;
    };
    if !matches_setup(&data, digest) {
        drop(_lock);
        let _ = fs::remove_file(&exe);
        let _ = fs::remove_file(&marker);
        return None;
    }
    drop(data);
    let mut cmd = std::process::Command::new(&exe);
    cmd.args(["/S", "/RELAYUPDATE=1"]);
    if background {
        cmd.arg("/RELAYHIDDEN=1");
    }
    if cmd.spawn().is_err() {
        drop(_lock);
        let _ = fs::rename(&exe, &pkg);
        return None;
    }
    let _ = fs::remove_file(marker);
    Some(())
}
impl App {
    unsafe fn check_updates(&mut self, w: HWND, manual: bool) {
        if self.checking {
            return;
        }
        let auto = auto_enabled();
        if !manual {
            if auto && IsWindowVisible(w) != 0 {
                SetTimer(w, 10, 60000, None);
                return;
            }
            if !auto {
                return;
            }
            let interval = 86400u64 * self.extras.days();
            let elapsed = auxiliary("updates.last")
                .and_then(|p| fs::metadata(p).ok()?.modified().ok()?.elapsed().ok())
                .map_or(interval, |d| d.as_secs());
            let remaining = interval.saturating_sub(elapsed);
            SetTimer(
                w,
                10,
                if remaining > 0 {
                    (remaining * 1000) as u32
                } else {
                    (interval * 1000) as u32
                },
                None,
            );
            if remaining > 0 {
                return;
            }
        }
        self.download = None;
        if let Some(p) = auxiliary("updates.cancel") {
            let _ = fs::remove_file(p);
        }
        if let Ok(mut info) = AVAILABLE.lock() {
            *info = None;
        }
        self.latest = None;
        self.update_error = 0;
        self.status = if manual {
            self.p.tr("Checking GitHub…", "Memeriksa GitHub…")
        } else {
            ""
        };
        let dest = w as usize;
        self.checking = std::thread::Builder::new()
            .spawn(move || {
                // Keep WinINet, TLS and download buffers out of the resident process.
                use std::io::BufRead;
                let result = (|| {
                    let mut child = std::process::Command::new(std::env::current_exe().ok()?)
                        .arg(if auto && manual {
                            "--fetch-manual"
                        } else if auto {
                            "--fetch-release"
                        } else {
                            "--probe-release"
                        })
                        .stdout(std::process::Stdio::piped())
                        .spawn()
                        .ok()?;
                    if let Some(out) = child.stdout.take() {
                        for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                            if let Some(msg) = line.strip_prefix("release ") {
                                let mut fields = msg.splitn(3, ' ');
                                if let (Some(ver), Some(bytes), Some(summary)) = (
                                    fields.next(),
                                    fields.next().and_then(|s| s.parse::<usize>().ok()),
                                    fields.next(),
                                ) {
                                    if newer_release(ver) {
                                        if let Ok(mut info) = AVAILABLE.lock() {
                                            *info =
                                                Some((ver.to_owned(), bytes, summary.to_owned()));
                                        }
                                        PostMessageW(dest as HWND, UPDATE_PROGRESS, 101, 0);
                                    }
                                }
                            } else if let Ok(n @ 0..=100) = line.parse::<usize>() {
                                PostMessageW(dest as HWND, UPDATE_PROGRESS, n, 0);
                            }
                        }
                    }
                    Some(child.wait().ok()?.code()? as usize)
                })()
                .unwrap_or(0);
                let result = if cancelled() {
                    if result == 3 {
                        discard_package();
                    }
                    4
                } else {
                    result
                };
                if matches!(result, 1..=3 | 5) && installed() {
                    if let Some(p) = auxiliary("updates.last") {
                        let _ = fs::write(p, []);
                    }
                }
                PostMessageW(dest as HWND, UPDATE_DONE, result, manual as isize);
            })
            .is_ok();
        if !self.checking {
            self.status = self.p.tr("Cannot start updater", "Updater gagal dimulai");
        }
    }
}
