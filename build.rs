use std::{env, fs, path::PathBuf, process::Command};
fn rc() -> PathBuf {
    let root = env::var_os("WindowsSdkDir").map(PathBuf::from).or_else(|| {
        env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join("Windows Kits/10"))
    });
    root.and_then(|dir| {
        fs::read_dir(dir.join("bin"))
            .ok()?
            .flatten()
            .map(|d| d.path().join("x64/rc.exe"))
            .filter(|p| p.is_file())
            .max()
    })
    .unwrap_or_else(|| "rc.exe".into())
}
fn main() {
    println!("cargo:rerun-if-changed=assets/Vector.ico");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy("assets/Vector.ico", out.join("Vector.ico")).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    let numeric = ["MAJOR", "MINOR", "PATCH"]
        .map(|part| env::var(format!("CARGO_PKG_VERSION_{part}")).unwrap())
        .join(",");
    let resource = format!(
        r#"
101 ICON "Vector.ico"
1 VERSIONINFO
FILEVERSION {numeric},0
PRODUCTVERSION {numeric},0
FILEOS 0x40004
FILETYPE 1
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "Arravellion\0"
            VALUE "FileDescription", "VECTOR Clipboard Manager\0"
            VALUE "FileVersion", "{version}\0"
            VALUE "InternalName", "VECTOR\0"
            VALUE "LegalCopyright", "Copyright (c) 2026-2027 VFadhila97 (VECTOR)\0"
            VALUE "OriginalFilename", "Vector.exe\0"
            VALUE "ProductName", "VECTOR\0"
            VALUE "ProductVersion", "{version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );
    fs::write(out.join("relay.rc"), resource).unwrap();
    let (mut cmd, file) = if env::var("CARGO_CFG_TARGET_ENV").unwrap() == "msvc" {
        let mut cmd = Command::new(rc());
        cmd.args(["/nologo", "/forelay.res", "relay.rc"]);
        (cmd, "relay.res")
    } else {
        let mut cmd = Command::new(if cfg!(windows) {
            "windres"
        } else {
            "x86_64-w64-mingw32-windres"
        });
        cmd.args(["-i", "relay.rc", "-O", "coff", "-o", "relay.o"]);
        (cmd, "relay.o")
    };
    assert!(cmd
        .current_dir(&out)
        .status()
        .expect("Windows resource compiler required")
        .success());
    println!("cargo:rustc-link-arg={}", out.join(file).display());
}
