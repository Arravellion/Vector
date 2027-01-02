// Derive both API and browser URLs from the manifest repository.
const REPO: &str = env!("CARGO_PKG_REPOSITORY");
const RELEASES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
fn release_api() -> String {
    format!(
        "https://api.github.com/repos/{}/releases/latest",
        REPO.trim_start_matches("https://github.com/")
    )
}
#[derive(Debug, PartialEq)]
enum UpdateError {
    Cancelled,
    Network,
    Timeout,
    Rate,
    Server,
    Metadata,
    Missing,
    Integrity,
    Storage,
    Redirect,
    Http(u32),
}
struct StableRelease {
    version: String,
    summary: String,
    installer: String,
    checks: String,
    bytes: usize,
}
fn stable_release(data: &[u8]) -> Result<StableRelease, UpdateError> {
    use UpdateError::*;
    let obj =
        json::parse(std::str::from_utf8(data).map_err(|_| Metadata)?).map_err(|_| Metadata)?;
    if obj["draft"].as_bool() != Some(false) || obj["prerelease"].as_bool() != Some(false) {
        return Err(Metadata);
    }
    let tag = obj["tag_name"].as_str().ok_or(Metadata)?;
    let v = tag.strip_prefix('v').unwrap_or(tag);
    if v.len() > 32 || !v.bytes().all(|b| b.is_ascii_digit() || b == b'.') || version(v).is_none() {
        return Err(Metadata);
    }
    let asset = |name: &str| {
        let mut candidates = obj["assets"]
            .members()
            .filter(|a| a["name"].as_str() == Some(name));
        let a = candidates.next().ok_or(Missing)?;
        if candidates.next().is_some() || a["state"].as_str() != Some("uploaded") {
            return Err(Missing);
        }
        let url = format!("{REPO}/releases/download/{tag}/{name}");
        if a["browser_download_url"].as_str() != Some(&url) {
            return Err(Redirect);
        }
        let n = a["size"].as_usize().filter(|&n| n > 0).ok_or(Missing)?;
        Ok((url, n))
    };
    let (installer, bytes) = asset(&format!("Vector-Setup-{v}-x64.exe"))?;
    let (checks, _) = asset("SHA256SUMS.txt")?;
    Ok(StableRelease {
        version: v.to_owned(),
        summary: obj["body"]
            .as_str()
            .unwrap_or_default()
            .lines()
            .map(|s| s.trim_matches(|c: char| c.is_whitespace() || matches!(c, '-' | '#' | '*')))
            .find(|s| s.len() > 16)
            .unwrap_or("")
            .chars()
            .filter(|c| !c.is_control())
            .take(96)
            .collect(),
        installer,
        checks,
        bytes,
    })
}
fn permitted_redirect(source: &str, dest: &str) -> bool {
    source == dest
        || (source.starts_with(concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/download/"))
            && [
                "https://release-assets.githubusercontent.com/",
                "https://objects.githubusercontent.com/",
            ]
            .iter()
            .any(|s| dest.starts_with(s)))
}
#[test]
fn release_origin() {
    let api = release_api();
    assert!(permitted_redirect(&api, &api));
    assert!(!permitted_redirect(&api, RELEASES));
    let link = format!("{REPO}/releases/download/v2.0.0/x");
    assert!(permitted_redirect(
        &link,
        "https://release-assets.githubusercontent.com/asset"
    ));
    assert!(!permitted_redirect(
        &link,
        "https://release-assets.githubusercontent.com.example.org/asset"
    ));
}
#[test]
fn release_asset_contract() {
    let base = format!("{REPO}/releases/download/v1.5.0/");
    let asset = |name: &str| json::object! {name:name,state:"uploaded",size:100,browser_download_url:format!("{base}{name}")};
    let mut obj = json::object! {draft:false,prerelease:false,tag_name:"v1.5.0",assets:json::array![asset("Vector-Setup-1.5.0-x64.exe"),asset("SHA256SUMS.txt")]};
    obj["body"] = format!("## Notes\n- {}", "x".repeat(125)).into();
    let parse = |o: &json::JsonValue| stable_release(o.dump().as_bytes());
    let r = parse(&obj).unwrap();
    assert_eq!(r.version, "1.5.0");
    assert!(r.checks.ends_with("SHA256SUMS.txt"));
    assert_eq!(r.bytes, 100);
    assert_eq!(r.summary, "x".repeat(96));
    assert!(r.installer.ends_with("-x64.exe"));
    obj["assets"][0]["browser_download_url"] = "https://example.org/x".into();
    assert!(matches!(parse(&obj), Err(UpdateError::Redirect)));
    obj["prerelease"] = true.into();
    assert!(matches!(parse(&obj), Err(UpdateError::Metadata)));
}
#[test]
fn check_supplied_github_metadata() {
    if let Some(path) = std::env::var_os("VECTOR_RELEASE_FIXTURE") {
        let data = std::fs::read(path).unwrap();
        let r = stable_release(&data).unwrap();
        assert!(r.bytes <= 8 * MB);
    }
}
