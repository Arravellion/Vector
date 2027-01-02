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
unsafe fn fetch(url: &str, cap: usize) -> Option<(String, Vec<u8>)> {
    let h = InternetOpenW(
        wide(concat!("VECTOR/", env!("CARGO_PKG_VERSION"))).as_ptr(),
        INTERNET_OPEN_TYPE_PRECONFIG,
        nil(),
        nil(),
        0,
    );
    if h.is_null() {
        return None;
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
        return None;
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
        || code != 200
    {
        return None;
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
        return None;
    }
    let final_url = String::from_utf16(&address[..address.iter().position(|&c| c == 0)?]).ok()?;
    if ![
        "https://github.com/VFadhila97/Vector/releases/",
        "https://release-assets.githubusercontent.com/",
        "https://objects.githubusercontent.com/",
    ]
    .iter()
    .any(|p| final_url.starts_with(p))
    {
        return None;
    }
    let mut out = Vec::new();
    if cap != 0 {
        let mut chunk = [0u8; 32768];
        loop {
            let mut count = 0;
            if InternetReadFile(
                request,
                chunk.as_mut_ptr().cast(),
                chunk.len() as u32,
                &mut count,
            ) == 0
            {
                return None;
            }
            if count == 0 {
                break;
            }
            if out.len() + count as usize > cap {
                return None;
            }
            out.extend_from_slice(&chunk[..count as usize]);
        }
    }
    Some((final_url, out))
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
unsafe fn check_version(auto: bool) -> Option<usize> {
    let (url, _) = fetch(RELEASES, 0)?;
    let ver = url.strip_prefix("https://github.com/VFadhila97/Vector/releases/tag/v")?;
    if !newer_release(ver) {
        return version(ver).map(|_| 1);
    }
    if !auto || !auto_enabled() {
        return Some(2);
    }
    let root = format!("https://github.com/VFadhila97/Vector/releases/download/v{ver}");
    let name = format!("Vector-Setup-{ver}-x64.exe");
    let (_, manifest) = fetch(&format!("{root}/SHA256SUMS.txt"), 8192)?;
    let digest = checksum_line(std::str::from_utf8(&manifest).ok()?, &name)?;
    let (_, setup) = fetch(&format!("{root}/{name}"), MAX_SETUP)?;
    if !matches_setup(&setup, digest) || !auto_enabled() {
        return None;
    }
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
    let marker = auxiliary("upgrade.ready")?;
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
            let elapsed = auxiliary("updates.last")
                .and_then(|p| fs::metadata(p).ok()?.modified().ok()?.elapsed().ok())
                .map_or(86400, |d| d.as_secs());
            let remaining = 86400u64.saturating_sub(elapsed);
            SetTimer(
                w,
                10,
                if remaining > 0 {
                    (remaining * 1000) as u32
                } else {
                    86400000
                },
                None,
            );
            if remaining > 0 {
                return;
            }
        }
        let dest = w as usize;
        self.checking = std::thread::Builder::new()
            .spawn(move || {
                let result = check_version(auto).unwrap_or(0);
                if result != 0 && auto {
                    if let Some(p) = auxiliary("updates.last") {
                        let _ = fs::write(p, []);
                    }
                }
                PostMessageW(dest as HWND, UPDATE_DONE, result, manual as isize);
            })
            .is_ok();
    }
}
