//! Update and Restart: installs the newest alpha as `install/install.sh` does, with no shell and no command of the system, so that a build
//! installed by either is found by the other, UC-14-R1. A change here is made in `install.sh` too, and the other way round, uspecsui/CR-2,
//! which the test `install_sh_alike` checks: both install one release into two homes, which it compares.
//!
//! The archive of the platform is unpacked into `<home>/builds/<hash>`, the hash the first 12 digits of its SHA-256, checked against its
//! line in `SHA256SUMS`; `<home>/current` then points to it, a junction on Windows and a symbolic link on macOS and Linux, and the other
//! builds are removed, but one that still runs on Windows. The home is `~/.uspecsui`, or `USPECSUI_HOME`, and the release that of GitHub, or
//! `USPECSUI_RELEASE`, e.g. a folder, `file:///...`, as `install.sh` takes them.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

/// The release of the newest alpha, which the workflow `uspecsui` makes again at each build.
const RELEASE: &str = "https://github.com/untillpro/uspecs/releases/download/uspecsui-alpha";
/// How long an update may take, its download included, before it is stopped.
pub const LIMIT: Duration = Duration::from_secs(5 * 60);

/// What the update does now, as the notification says it.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    /// The archive or `SHA256SUMS` downloads: its name, the bytes read, and how many there are, when the server says it.
    Downloading { name: String, done: u64, total: Option<u64> },
    Checking,
    Unpacking(String),
    Pointing(String),
}

impl std::fmt::Display for Step {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mb = |bytes: u64| bytes as f64 / 1_000_000.0;
        match self {
            Step::Downloading { name, done, total: Some(total) } => write!(out, "Downloading {name}: {:.1} of {:.1} MB", mb(*done), mb(*total)),
            Step::Downloading { name, done, total: None } => write!(out, "Downloading {name}: {:.1} MB", mb(*done)),
            Step::Checking => write!(out, "Checking it against SHA256SUMS"),
            Step::Unpacking(build) => write!(out, "Unpacking into {build}"),
            Step::Pointing(build) => write!(out, "Pointing current at {build}"),
        }
    }
}

/// Why nothing is installed.
#[derive(Clone, Debug, PartialEq)]
pub enum Failure {
    /// This platform has no alpha.
    NoAlpha,
    /// What could not be downloaded, and why.
    Download { url: String, why: String },
    /// The archive whose hash is not the one in `SHA256SUMS`: its name, its hash, and that of the file, none when it has no line.
    Mismatch { asset: String, got: String, expected: Option<String> },
    /// What failed once the archive was checked, and why.
    Install(String),
    Cancelled,
    TimedOut,
}

/// The archive of the alpha for this platform, as the workflow names it; none where there is no alpha.
pub fn asset() -> Option<&'static str> {
    if cfg!(windows) {
        Some("uspecsui-win32-x64.tar.gz") // Windows on Arm runs the app for x64
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some("uspecsui-darwin-arm64.tar.gz")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some("uspecsui-linux-x64.tar.gz")
    } else {
        None
    }
}

/// The release to install from: `USPECSUI_RELEASE`, or that of GitHub.
pub fn release() -> String {
    std::env::var("USPECSUI_RELEASE").ok().filter(|release| !release.is_empty()).unwrap_or_else(|| RELEASE.to_string())
}

/// The folder of the builds: `USPECSUI_HOME`, or `.uspecsui` in the home folder, `HOME` first, as install.sh takes `$HOME`, which Git Bash
/// takes from `HOME` of Windows when it is set, and from the folder of the user otherwise; none with no home folder.
pub fn home() -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    // On Windows a HOME of a path of Windows only, with its drive, as Git Bash hands it over; one of MSYS2, /c/Users/..., would be a
    // folder of the drive of now, so the folder of the user is taken
    let usable = |home: &PathBuf| !cfg!(windows) || matches!(home.components().next(), Some(std::path::Component::Prefix(_)));
    match set("USPECSUI_HOME") {
        Some(home) => Some(home),
        None => set("HOME").filter(usable).or_else(std::env::home_dir).map(|home| home.join(".uspecsui")),
    }
}

/// The app of a build, which a restart runs, as `bin/uspecsui` of the build does.
pub fn app_of(build: &Path) -> PathBuf {
    build.join(if cfg!(target_os = "macos") {
        "app/Uspecsui.app/Contents/MacOS/uspecsui"
    } else if cfg!(windows) {
        "app/uspecsui.exe"
    } else {
        "app/uspecsui"
    })
}

/// When to stop: once `stop` is set, or the time is over.
pub struct Stop<'a> {
    pub stop: &'a AtomicBool,
    pub deadline: Instant,
}

impl Stop<'_> {
    fn check(&self) -> Result<(), Failure> {
        if self.stop.load(Ordering::Relaxed) {
            Err(Failure::Cancelled)
        } else if Instant::now() > self.deadline {
            Err(Failure::TimedOut)
        } else {
            Ok(())
        }
    }
}

/// Installs the archive of a release into a home, as `install.sh` does, and says each step: the build installed, or why none is.
pub fn install(release: &str, home: &Path, asset: &str, stop: &Stop, report: &mut dyn FnMut(Step)) -> Result<PathBuf, Failure> {
    let archive = download(&format!("{release}/{asset}"), asset, stop, report)?;
    let sums = download(&format!("{release}/SHA256SUMS"), "SHA256SUMS", stop, report)?;
    stop.check()?;
    report(Step::Checking);
    let sum = hex(&Sha256::digest(&archive));
    let expected = expected_sum(&String::from_utf8_lossy(&sums), asset);
    if expected.as_deref() != Some(sum.as_str()) {
        return Err(Failure::Mismatch { asset: asset.to_string(), got: sum, expected });
    }
    stop.check()?;
    let hash = &sum[..12];
    let builds = home.join("builds");
    let build = builds.join(hash);
    let failed = |what: &str, error: std::io::Error| Failure::Install(format!("{what}: {error}"));
    if !build.is_dir() {
        report(Step::Unpacking(format!("builds/{hash}")));
        // Unpacked beside the builds, and moved in whole, so that a build half unpacked is never one of them
        let partial = home.join(format!(".partial-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&partial);
        std::fs::create_dir_all(&partial).map_err(|error| failed("cannot make the folder to unpack into", error))?;
        std::fs::create_dir_all(&builds).map_err(|error| failed("cannot make the folder of the builds", error))?;
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive.as_slice()));
        tar.set_preserve_permissions(true);
        // The extended attributes too on macOS, as bsdtar of install.sh restores them
        tar.set_unpack_xattrs(cfg!(target_os = "macos"));
        let unpacked = tar.unpack(&partial).and_then(|()| std::fs::rename(&partial, &build));
        if let Err(error) = unpacked {
            let _ = std::fs::remove_dir_all(&partial);
            // Another run that unpacked the same build first: whole when it is this one, moved in at once; install.sh moves its folder by mv,
            // which copies it across drives, so a build that it moves in at this very moment may be taken before it is whole
            if !build.is_dir() {
                return Err(failed("cannot unpack the archive", error));
            }
        }
    }
    // Cancel and the time hold until current changes, and stop nothing after it; a build unpacked and not pointed at is used again
    stop.check()?;
    report(Step::Pointing(format!("builds/{hash}")));
    point_current(home, hash, &build).map_err(|error| failed("cannot point current at the build", error))?;
    // The others, as install.sh removes builds/*, whose * takes no name that starts with a dot; one that runs on Windows stays, in part
    if let Ok(entries) = std::fs::read_dir(&builds) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path != build && !entry.file_name().to_string_lossy().starts_with('.') {
                // As rm -rf: a folder with what it holds, a file, e.g. Thumbs.db that Explorer leaves, or a link, never what it points to,
                // a junction or a link to a folder on Windows removed as a folder
                let kind = entry.file_type();
                let _ = match kind {
                    Ok(kind) if kind.is_dir() => std::fs::remove_dir_all(&path),
                    Ok(kind) if kind.is_symlink() => std::fs::remove_dir(&path).or_else(|_| std::fs::remove_file(&path)),
                    _ => std::fs::remove_file(&path),
                };
            }
        }
    }
    Ok(build)
}

/// The SHA-256 of a file in `SHA256SUMS`, whose lines are `<hash>  <name>`, or `<hash> *<name>`, as `sha256sum` of MSYS2 writes it.
fn expected_sum(sums: &str, asset: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (sum, name) = line.trim_end().split_once(' ')?;
        (name.trim_start_matches([' ', '*']) == asset).then(|| sum.to_string())
    })
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// `current`, made again: on Windows a junction, as `mklink /J` of install.sh makes it, by a path relative to the home; on macOS and Linux a
/// symbolic link to the build. The one there before is removed as a link, never the folder it points to.
fn point_current(home: &Path, hash: &str, build: &Path) -> std::io::Result<()> {
    let current = home.join("current");
    if current.symlink_metadata().is_ok() {
        if cfg!(windows) { std::fs::remove_dir(&current)? } else { std::fs::remove_file(&current)? }
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = std::process::Command::new("cmd")
            .raw_arg(format!("/c mklink /J current builds\\{hash}"))
            .current_dir(home)
            .creation_flags(CREATE_NO_WINDOW)
            .output()?;
        if !output.status.success() {
            return Err(std::io::Error::other(String::from_utf8_lossy(&output.stderr).trim().to_string()));
        }
        let _ = build;
    }
    #[cfg(unix)]
    {
        let _ = hash;
        std::os::unix::fs::symlink(build, &current)?;
    }
    Ok(())
}

/// The bytes of a file of the release, read a part at a time, each part said, and stopped when asked or when the time is over; a
/// `file://` URL, as curl takes it, read from the disk.
fn download(url: &str, name: &str, stop: &Stop, report: &mut dyn FnMut(Step)) -> Result<Vec<u8>, Failure> {
    stop.check()?;
    let failed = |why: String| Failure::Download { url: url.to_string(), why };
    if let Some(path) = url.strip_prefix("file://") {
        // file:///C:/... names C:/... on Windows, and file:///Users/... /Users/... elsewhere
        let path = if cfg!(windows) { path.trim_start_matches('/') } else { path };
        let bytes = std::fs::read(path).map_err(|error| failed(error.to_string()))?;
        report(Step::Downloading { name: name.to_string(), done: bytes.len() as u64, total: Some(bytes.len() as u64) });
        return Ok(bytes);
    }
    let left = stop.deadline.saturating_duration_since(Instant::now());
    // A read that waits over 30 seconds fails, so that a download that stalls is not waited for until the time is over, and Cancel holds
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(left)).timeout_per_read(Some(Duration::from_secs(30))).build().into();
    let response = agent.get(url).call().map_err(|error| match error {
        ureq::Error::StatusCode(status) => failed(format!("GitHub answered {status}")),
        ureq::Error::Timeout(_) => Failure::TimedOut,
        error => failed(error.to_string()),
    })?;
    let total = response.body().content_length();
    let mut reader = response.into_body().into_reader();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0).min(256 << 20) as usize);
    let mut part = vec![0u8; 256 << 10];
    let mut said = Instant::now();
    report(Step::Downloading { name: name.to_string(), done: 0, total });
    loop {
        stop.check()?;
        let read = match reader.read(&mut part) {
            Ok(read) => read,
            Err(error) => {
                stop.check()?;
                return Err(failed(error.to_string()));
            }
        };
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&part[..read]);
        // Said five times a second at most, so that the notification is not drawn at every part
        if said.elapsed() >= Duration::from_millis(200) {
            said = Instant::now();
            report(Step::Downloading { name: name.to_string(), done: bytes.len() as u64, total });
        }
    }
    report(Step::Downloading { name: name.to_string(), done: bytes.len() as u64, total });
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn never() -> AtomicBool {
        AtomicBool::new(false)
    }

    /// A release in a folder: an archive of this platform, of `app/` and `bin/` as the workflow packs them, and its `SHA256SUMS`, whose
    /// line is as `shasum -a 256` writes it, or with `*` as `sha256sum` of MSYS2 does.
    fn release(dir: &Path, marked: &str, star: bool) -> (String, String) {
        let asset = asset().expect("a platform with an alpha");
        let staged = dir.join("staged");
        std::fs::create_dir_all(staged.join("app")).unwrap();
        std::fs::create_dir_all(staged.join("bin")).unwrap();
        std::fs::write(staged.join("app/uspecsui.exe"), format!("the app, {marked}")).unwrap();
        std::fs::write(staged.join("bin/uspecsui"), "#!/bin/sh\n").unwrap();
        let mut packed = Vec::new();
        {
            let mut tar = tar::Builder::new(flate2::write::GzEncoder::new(&mut packed, flate2::Compression::default()));
            tar.append_dir_all("app", staged.join("app")).unwrap();
            tar.append_dir_all("bin", staged.join("bin")).unwrap();
            tar.into_inner().unwrap().finish().unwrap();
        }
        let folder = dir.join("release");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(asset), &packed).unwrap();
        let sum = hex(&Sha256::digest(&packed));
        std::fs::write(folder.join("SHA256SUMS"), format!("{sum} {}{asset}\n", if star { "*" } else { " " })).unwrap();
        let url = format!("file:///{}", folder.to_string_lossy().replace('\\', "/").trim_start_matches('/'));
        (url, sum)
    }

    /// What a home holds: each file under it, by its path from the home, `current` read through, with its bytes.
    fn files(home: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(root, &path, out);
                } else {
                    let name = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                    out.push((name, std::fs::read(&path).unwrap()));
                }
            }
        }
        let mut out = Vec::new();
        walk(home, home, &mut out);
        out.sort();
        out
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("uspecsui-update-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// `sh`, of Git for Windows on Windows, where it is found beside git when not on PATH.
    fn sh() -> PathBuf {
        if cfg!(windows) {
            let on_path = std::process::Command::new("sh").arg("-c").arg("true").output().is_ok_and(|output| output.status.success());
            if !on_path {
                let git = std::process::Command::new("where").arg("git").output().expect("git is found");
                let git = PathBuf::from(String::from_utf8_lossy(&git.stdout).lines().next().expect("git is found").trim());
                return git.parent().and_then(Path::parent).expect("git is in <Git>/cmd").join("bin/sh.exe");
            }
        }
        PathBuf::from("sh")
    }

    /// uspecsui/CR-2: install.sh and the update install one release alike, into two homes, each holding an older build first.
    #[test]
    fn install_sh_alike() {
        if asset().is_none() {
            return; // no alpha on this platform, so nothing to install alike
        }
        let dir = scratch("alike");
        let (url, sum) = release(&dir, "new", false);
        let (by_sh, by_app) = (dir.join("by-sh"), dir.join("by-app"));
        for home in [&by_sh, &by_app] {
            std::fs::create_dir_all(home.join("builds/aaaaaaaaaaaa/app")).unwrap();
            std::fs::write(home.join("builds/aaaaaaaaaaaa/app/uspecsui.exe"), "the app, old").unwrap();
            // A file among the builds, as Explorer leaves Thumbs.db, which rm -rf of install.sh removes
            std::fs::write(home.join("builds/Thumbs.db"), "a file").unwrap();
        }
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("install/install.sh");
        let output = std::process::Command::new(sh())
            .arg(&script)
            .env("USPECSUI_RELEASE", &url)
            // With slashes, as a shell of MSYS2 takes a path of Windows best
            .env("USPECSUI_HOME", by_sh.to_string_lossy().replace('\\', "/"))
            .output()
            .expect("sh runs");
        assert!(output.status.success(), "install.sh failed: {}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        let stop = never();
        let build = install(&url, &by_app, asset().unwrap(), &Stop { stop: &stop, deadline: Instant::now() + LIMIT }, &mut |_| {}).expect("the update installs");
        assert_eq!(build, by_app.join("builds").join(&sum[..12]));
        let (sh_files, app_files) = (files(&by_sh), files(&by_app));
        assert_eq!(sh_files, app_files, "install.sh and the update leave different homes");
        let names: Vec<&str> = app_files.iter().map(|(name, _)| name.as_str()).collect();
        let hash = &sum[..12];
        assert!(names.contains(&format!("builds/{hash}/app/uspecsui.exe").as_str()), "{names:?}");
        assert!(names.contains(&"current/app/uspecsui.exe"), "{names:?}");
        assert!(!names.iter().any(|name| name.contains("aaaaaaaaaaaa") || name.contains("Thumbs.db")), "an older build or a file stays: {names:?}");
        for home in [&by_sh, &by_app] {
            let target = std::fs::canonicalize(home.join("current")).unwrap();
            assert_eq!(target, std::fs::canonicalize(home.join("builds").join(hash)).unwrap());
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_line_with_a_star() {
        if asset().is_none() {
            return;
        }
        let dir = scratch("star");
        let (url, sum) = release(&dir, "new", true);
        let home = dir.join("home");
        let stop = never();
        let build = install(&url, &home, asset().unwrap(), &Stop { stop: &stop, deadline: Instant::now() + LIMIT }, &mut |_| {}).unwrap();
        assert_eq!(build, home.join("builds").join(&sum[..12]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_mismatch_installs_nothing() {
        if asset().is_none() {
            return;
        }
        let dir = scratch("mismatch");
        let (url, sum) = release(&dir, "new", false);
        let asset = asset().unwrap();
        std::fs::write(dir.join("release/SHA256SUMS"), format!("{}  {asset}\n", "0".repeat(64))).unwrap();
        let home = dir.join("home");
        let stop = never();
        let failure = install(&url, &home, asset, &Stop { stop: &stop, deadline: Instant::now() + LIMIT }, &mut |_| {}).unwrap_err();
        assert_eq!(failure, Failure::Mismatch { asset: asset.to_string(), got: sum, expected: Some("0".repeat(64)) });
        assert!(!home.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_archive_installs_nothing() {
        if asset().is_none() {
            return;
        }
        let dir = scratch("missing");
        let (url, _) = release(&dir, "new", false);
        std::fs::remove_file(dir.join("release").join(asset().unwrap())).unwrap();
        let home = dir.join("home");
        let stop = never();
        let failure = install(&url, &home, asset().unwrap(), &Stop { stop: &stop, deadline: Instant::now() + LIMIT }, &mut |_| {}).unwrap_err();
        assert!(matches!(failure, Failure::Download { .. }), "{failure:?}");
        assert!(!home.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cancelled_and_timed_out() {
        if asset().is_none() {
            return;
        }
        let dir = scratch("stop");
        let (url, _) = release(&dir, "new", false);
        let home = dir.join("home");
        let stopped = AtomicBool::new(true);
        let failure = install(&url, &home, asset().unwrap(), &Stop { stop: &stopped, deadline: Instant::now() + LIMIT }, &mut |_| {}).unwrap_err();
        assert_eq!(failure, Failure::Cancelled);
        let stop = never();
        let failure = install(&url, &home, asset().unwrap(), &Stop { stop: &stop, deadline: Instant::now() - Duration::from_secs(1) }, &mut |_| {}).unwrap_err();
        assert_eq!(failure, Failure::TimedOut);
        assert!(!home.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sums() {
        let sums = "aaa  uspecsui-darwin-arm64.tar.gz\nbbb *uspecsui-win32-x64.tar.gz\r\n";
        assert_eq!(expected_sum(sums, "uspecsui-darwin-arm64.tar.gz").as_deref(), Some("aaa"));
        assert_eq!(expected_sum(sums, "uspecsui-win32-x64.tar.gz").as_deref(), Some("bbb"));
        assert_eq!(expected_sum(sums, "uspecsui.tar.gz"), None);
    }

    #[test]
    fn steps() {
        assert_eq!(Step::Downloading { name: "a.tar.gz".into(), done: 6_800_000, total: Some(14_200_000) }.to_string(), "Downloading a.tar.gz: 6.8 of 14.2 MB");
        assert_eq!(Step::Checking.to_string(), "Checking it against SHA256SUMS");
    }
}
