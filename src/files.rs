const FILES: u32 = 15;
const CACHE_LIMIT: u64 = 100 * 1024 * 1024;
fn video_ext(s: &str) -> Option<&'static str> {
    let ext = s.split(['?', '#']).next()?.rsplit_once('.')?.1;
    [
        "mp4", "mkv", "mov", "avi", "webm", "m4v", "wmv", "mpeg", "mpg", "3gp", "ts",
    ]
    .into_iter()
    .find(|v| v.eq_ignore_ascii_case(ext))
}
fn file_list(b: &[u8]) -> Option<Vec<String>> {
    if b.len() < 24 || b.len() > MB || b[16..20] == [0; 4] {
        return None;
    }
    let start = u32::from_le_bytes(b[..4].try_into().ok()?) as usize;
    if start < 20 || start % 2 != 0 {
        return None;
    }
    let mut paths = vec![];
    let mut name = vec![];
    for pair in b.get(start..)?.chunks_exact(2) {
        let u = u16::from_le_bytes([pair[0], pair[1]]);
        if u == 0 {
            if name.is_empty() {
                return (!paths.is_empty()).then_some(paths);
            }
            let path = String::from_utf16(&name).ok()?;
            let x = path.as_bytes();
            if paths.len() >= 256
                || !(x.len() >= 3 && x[0].is_ascii_alphabetic() && &x[1..3] == b":\\"
                    || path.starts_with(r"\\")
                        && !path.starts_with(r"\\.\")
                        && !path.starts_with(r"\\?\"))
            {
                return None;
            }
            paths.push(path);
            name.clear()
        } else if name.len() < 32767 {
            name.push(u)
        } else {
            return None;
        }
    }
    None
}
fn file_clip(paths: &[String]) -> Option<Clip> {
    if paths.is_empty() || paths.len() > 256 {
        return None;
    }
    let mut bytes = vec![0; 20];
    bytes[0] = 20;
    bytes[16] = 1;
    for path in paths {
        if path.contains('\0') || path.is_empty() {
            return None;
        }
        for c in path.encode_utf16().chain([0]) {
            bytes.extend(c.to_le_bytes())
        }
        if bytes.len() > MB - 2 {
            return None;
        }
    }
    bytes.extend([0, 0]);
    Clip::new(FILES, bytes)
}
fn file_label(paths: &[String]) -> String {
    let name = paths[0]
        .rsplit(['/', '\\'])
        .next()
        .filter(|v| !v.is_empty())
        .unwrap_or(&paths[0]);
    if paths.len() == 1 {
        name.to_string()
    } else {
        format!("+{}  {}", paths.len() - 1, name)
    }
}
impl Clip {
    fn paths(&self) -> Option<Vec<String>> {
        if self.format != FILES {
            return None;
        }
        self.data.read(file_list)?
    }
    fn video(&self) -> bool {
        (self.format == FILES || is_link(&self.label)) && video_ext(&self.label).is_some()
    }
}
fn elapsed_label(secs: u64) -> String {
    match secs {
        0..=59 => format!("{secs}s"),
        60..=3599 => format!("{}m", secs / 60),
        3600..=86399 => format!("{}h", secs / 3600),
        _ => format!("{}d", secs / 86400),
    }
}
fn checksum_line<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let mut found = None;
    for line in text.lines() {
        if let Some((digest, file)) = line.split_once("  ") {
            if file == name {
                if found.is_some()
                    || digest.len() != 64
                    || !digest.bytes().all(|v| v.is_ascii_hexdigit())
                {
                    return None;
                }
                found = Some(digest);
            }
        }
    }
    found
}
#[cfg(test)]
mod file_tests {
    use super::*;
    #[test]
    fn multi_file() {
        let paths = vec![r"C:\rekaman\Tes 🎥.MP4".to_owned(), r"D:\Folder".to_owned()];
        let mut c = file_clip(&paths).unwrap();
        assert!(c.video());
        assert_eq!(c.paths().unwrap(), paths);
        c.pin = true;
        let h = History(vec![c]);
        assert_eq!(
            History::decode(&h.encode().unwrap()).unwrap().0[0]
                .paths()
                .unwrap(),
            paths
        );
    }
    #[test]
    fn rejects_bad_drop() {
        assert!(file_clip(&["relative.mp4".into()]).is_none());
        let c = file_clip(&[r"C:\a.mp4".into()]).unwrap();
        let mut b = c.data.read(|v| v.to_vec()).unwrap();
        b.pop();
        assert!(file_list(&b).is_none());
        assert!(file_clip(&[r"C:\a".to_string(); 1]).is_some());
    }
    #[test]
    fn video_url() {
        assert_eq!(video_ext("https://example.org/file.MOV?x=1"), Some("mov"));
        assert!(video_ext("file.mp4.exe").is_none())
    }
    #[test]
    fn sums() {
        let sha = "a".repeat(64);
        let s = format!("{sha}  app.exe\n");
        assert_eq!(checksum_line(&s, "app.exe"), Some(sha.as_str()));
        assert!(checksum_line(&s, "other.exe").is_none());
        assert!(checksum_line(&s.repeat(2), "app.exe").is_none());
    }
}
fn newer_release(s: &str) -> bool {
    s.len() <= 32
        && s.bytes().all(|c| c.is_ascii_digit() || c == b'.')
        && version(s)
            .is_some_and(|v| v > version(env!("CARGO_PKG_VERSION")).unwrap_or([u32::MAX; 3]))
}
#[test]
fn update_policy() {
    assert!(newer_release("1.20.0"));
    for v in [
        "0.8.0",
        env!("CARGO_PKG_VERSION"),
        "1.0.0-rc1",
        "../1.2.3",
        "1.2.3/installer",
        "1.2.3.4",
        "1.2.+3",
    ] {
        assert!(!newer_release(v));
    }
}

#[test]
fn file_filter_and_age() {
    let c = file_clip(&[r"C:\capture.webm".into()]).unwrap();
    let h = History(vec![c]);
    let mut s = SearchCache::default();
    for q in ["#file", "#video", "#video capture", "#berkas"] {
        s.refresh(&h, &q.encode_utf16().collect::<Vec<_>>(), false, true);
        assert_eq!(s.result, [0])
    }
    assert_eq!(elapsed_label(61), "1m");
    assert_eq!(elapsed_label(3600), "1h");
    assert_eq!(elapsed_label(86400), "1d");
    assert_eq!(CACHE_LIMIT, 104857600);
}

// Only allow local absolute video files for explicit playback.
fn playable(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() > 3
        && b[0].is_ascii_alphabetic()
        && &b[1..3] == b":\\"
        && !path[3..].contains([':', '?', '#', '"', '/'])
        && video_ext(path).is_some()
}
#[test]
fn playback_is_local_video_only() {
    assert!(playable(r"C:\Media\A.MP4"));
    for bad in [
        r"\\server\video.mov",
        r"C:\video.mp4.exe",
        r"C:\file.exe#ok.mp4",
        r"C:\file:fake.mp4",
        "https://host/a.mp4",
    ] {
        assert!(!playable(bad))
    }
}
