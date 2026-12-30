//! Where uspecsui keeps what it writes: its settings, its state with the log, and the data of the webview. One folder holds it all with
//! `--profile`, so that a run to develop, test, or debug the app never touches the files of the person who uses it; without it, each is
//! in its place of the system, in a folder `uspecsui`, or `uspecsui-dev` for a debug build.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The folder of `--profile`, set once before anything is read or written; none without it.
static PROFILE: OnceLock<PathBuf> = OnceLock::new();

/// The folder of the app in each place of the system. A debug build has its own, so that one run with no profile harms nothing.
const APP: &str = if cfg!(debug_assertions) { "uspecsui-dev" } else { "uspecsui" };

/// Takes the folder of `--profile`, made when it is missing. One that cannot be made, or written, is an error, never a reason to take the
/// places of the system.
pub fn set(folder: &Path) -> Result<(), String> {
    let folder = usable(folder)?;
    PROFILE.set(folder).expect("PROFILE is set once");
    Ok(())
}

fn usable(folder: &Path) -> Result<PathBuf, String> {
    let told = |error: std::io::Error| format!("not a folder for a profile: {}: {error}", folder.display());
    let path = std::path::absolute(folder).map_err(told)?;
    let probe = path.join(format!("profile.{}.tmp", std::process::id()));
    std::fs::create_dir_all(&path).and_then(|()| std::fs::write(&probe, "")).and_then(|()| std::fs::remove_file(&probe)).map_err(told)?;
    Ok(path)
}

/// The folder of `settings.json`; none with no home folder.
pub fn config_dir() -> Option<PathBuf> {
    place("XDG_CONFIG_HOME", &[".config"])
}

/// The folder of `state.json` and of the logs; none with no home folder.
pub fn state_dir() -> Option<PathBuf> {
    place("XDG_STATE_HOME", &[".local", "state"])
}

/// Where the webview writes its data, for every window of the app, not next to the app, whose folder npm may install where it cannot write;
/// on Linux in a folder of the user, never in /tmp, which all users share. That of macOS keeps its own place.
pub fn webview_dir() -> PathBuf {
    match PROFILE.get() {
        Some(profile) => profile.join("webview"),
        None if cfg!(target_os = "linux") => place("XDG_DATA_HOME", &[".local", "share"]).unwrap_or_else(|| std::env::temp_dir().join(APP)),
        None => std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join(APP),
    }
}

/// The profile, or the folder of the app in a place of the XDG Base Directory Specification: that of its variable, or its default under
/// the home folder.
fn place(variable: &str, default: &[&str]) -> Option<PathBuf> {
    if let Some(profile) = PROFILE.get() {
        return Some(profile.clone());
    }
    // A relative path in the variable is ignored, as the specification has it
    let base = std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| default.iter().fold(home, |path, part| path.join(part))))?;
    Some(base.join(APP))
}

/// The name of the app in the title of each of its windows, which tells a window of a profile, `uspecsui [<its folder>]`, and one of a
/// debug build with none, `uspecsui [dev]`, from that of the person.
pub fn app_name() -> String {
    named(PROFILE.get().map(PathBuf::as_path), cfg!(debug_assertions))
}

fn named(profile: Option<&Path>, debug: bool) -> String {
    match profile {
        // The root of a drive has no name of its own
        Some(profile) => format!("uspecsui [{}]", profile.file_name().unwrap_or(profile.as_os_str()).to_string_lossy()),
        None if debug => "uspecsui [dev]".to_string(),
        None => "uspecsui".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_is_a_folder_that_can_be_written() {
        let root = std::env::temp_dir().join(format!("uspecsui-profile-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        // Made when it is missing, its parents too, and left empty
        let made = usable(&root.join("a").join("b")).expect("a profile");
        assert!(made.is_absolute() && made.is_dir());
        assert_eq!(std::fs::read_dir(&made).expect("its files").count(), 0);
        let file = root.join("file.txt");
        std::fs::write(&file, "").expect("a file");
        assert!(usable(&file).is_err_and(|error| error.starts_with("not a folder for a profile: ")));
        assert!(usable(Path::new("")).is_err());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn the_title_names_the_profile() {
        assert_eq!(named(Some(Path::new("/tmp/p1")), true), "uspecsui [p1]");
        assert_eq!(named(None, true), "uspecsui [dev]");
        assert_eq!(named(None, false), "uspecsui");
    }
}
