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
    println!("cargo:rerun-if-changed=assets/Relay.ico");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy("assets/Relay.ico", out.join("Relay.ico")).unwrap();
    fs::write(out.join("relay.rc"), "101 ICON \"Relay.ico\"\n").unwrap();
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
