//! What a person chooses: the look, the appearance, the colours of the folder icons, and the zoom of the windows. They are kept in
//! `~/.config/uspecsui/settings.json`, the place that the XDG Base Directory Specification gives to the configuration of an app, which a
//! person may edit by hand, or in `$XDG_CONFIG_HOME/uspecsui` when it is set, or in the folder of `--profile`, see `profile.rs`; apart from the state, so that a setting is never lost with
//! the state of a window.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};

/// The look: Warm, calm and document-like, or that of a code editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Warm,
    Code,
}

/// Light or dark, as the system has it, or pinned.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// The folder icons, muted, or coloured by their realm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FolderIcons {
    #[default]
    Muted,
    Realm,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub look: Look,
    pub appearance: Appearance,
    pub folder_icons: FolderIcons,
    pub zoom: Zoom,
}

/// How large the windows show everything, in percent, 100 at first, as a browser zooms a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zoom(u16);

impl Default for Zoom {
    fn default() -> Self {
        Zoom(100)
    }
}

impl Zoom {
    const STEPS: [u16; 13] = [50, 67, 75, 80, 90, 100, 110, 125, 150, 175, 200, 250, 300];

    /// The zoom of a percentage, within the least and the most of the steps.
    fn of(percent: u64) -> Zoom {
        Zoom(percent.clamp(50, 300) as u16)
    }

    pub fn percent(self) -> u16 {
        self.0
    }

    pub fn scale(self) -> f64 {
        f64::from(self.0) / 100.0
    }

    /// The next step up, for 1, or down, for -1, the same at the end; 100% for 0.
    pub fn stepped(self, step: i8) -> Zoom {
        let next = match step {
            0 => return Zoom::default(),
            1.. => Self::STEPS.into_iter().find(|&step| step > self.0),
            _ => Self::STEPS.into_iter().rev().find(|&step| step < self.0),
        };
        next.map_or(self, Zoom)
    }
}

impl Look {
    pub const ALL: [Look; 2] = [Look::Warm, Look::Code];

    fn key(self) -> &'static str {
        match self {
            Look::Warm => "warm",
            Look::Code => "code",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Look::Warm => "Warm",
            Look::Code => "Code editor",
        }
    }
}

impl Appearance {
    pub const ALL: [Appearance; 3] = [Appearance::System, Appearance::Light, Appearance::Dark];

    fn key(self) -> &'static str {
        match self {
            Appearance::System => "system",
            Appearance::Light => "light",
            Appearance::Dark => "dark",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Appearance::System => "System",
            Appearance::Light => "Light",
            Appearance::Dark => "Dark",
        }
    }
}

impl FolderIcons {
    pub const ALL: [FolderIcons; 2] = [FolderIcons::Muted, FolderIcons::Realm];

    fn key(self) -> &'static str {
        match self {
            FolderIcons::Muted => "muted",
            FolderIcons::Realm => "realm",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FolderIcons::Muted => "Muted",
            FolderIcons::Realm => "By realm",
        }
    }
}

impl Settings {
    /// The attributes of `<html>` that uspecsui.css reads: `data-look="warm"` for the warm look, and `data-theme` to pin the appearance.
    pub fn html_attributes(self) -> String {
        let look = if self.look == Look::Warm { " data-look=\"warm\"" } else { "" };
        let theme = match self.appearance {
            Appearance::System => "",
            Appearance::Light => " data-theme=\"light\"",
            Appearance::Dark => " data-theme=\"dark\"",
        };
        format!("{look}{theme}")
    }

    /// The script that sets the same attributes on the page open.
    pub fn apply_script(self) -> String {
        let look = if self.look == Look::Warm { "root.dataset.look = 'warm';" } else { "delete root.dataset.look;" };
        let theme = match self.appearance {
            Appearance::System => "delete root.dataset.theme;".to_string(),
            other => format!("root.dataset.theme = '{}';", other.key()),
        };
        format!("const root = document.documentElement; {look} {theme}")
    }
}

/// `settings.json`; none with no home folder.
fn path() -> Option<PathBuf> {
    crate::profile::config_dir().map(|dir| dir.join("settings.json"))
}

/// The settings saved; a key missing, or a value unknown, takes its default, and a file missing or unreadable is all defaults.
pub fn load() -> Settings {
    let Some(map) = path().and_then(|path| read(&path)) else { return Settings::default() };
    let pick = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let look = Look::ALL.into_iter().find(|look| look.key() == pick("look")).unwrap_or_default();
    let appearance = Appearance::ALL.into_iter().find(|appearance| appearance.key() == pick("appearance")).unwrap_or_default();
    let folder_icons = FolderIcons::ALL.into_iter().find(|icons| icons.key() == pick("folder_icons")).unwrap_or_default();
    let zoom = map.get("zoom").and_then(Value::as_u64).map(Zoom::of).unwrap_or_default();
    Settings { look, appearance, folder_icons, zoom }
}

/// The keys of the file; none when it is missing, and none, logged, when it is there and cannot be read.
fn read(path: &Path) -> Option<Map<String, Value>> {
    let text = std::fs::read_to_string(path).ok()?;
    match serde_json::from_str(&text) {
        Ok(Value::Object(map)) => Some(map),
        Ok(_) => {
            tracing::warn!("{} is not an object of settings, and the defaults are taken", path.display());
            None
        }
        Err(error) => {
            tracing::warn!("{} not read, and the defaults are taken: {error}", path.display());
            None
        }
    }
}

/// Saves the settings that differ from those before, keeping every other key of the file, so that a setting which another run saved
/// meanwhile stays, and those that uspecsui does not know; a temporary file is renamed over `settings.json`, so
/// that a crash never leaves half a file, and a failure is logged.
pub fn save(before: Settings, settings: Settings) {
    let Some(path) = path() else { return };
    let Some(dir) = path.parent() else { return };
    let mut map = read(&path).unwrap_or_default();
    let keys = |settings: Settings| -> [(&str, Value); 4] {
        [
            ("look", settings.look.key().into()),
            ("appearance", settings.appearance.key().into()),
            ("folder_icons", settings.folder_icons.key().into()),
            ("zoom", settings.zoom.percent().into()),
        ]
    };
    for ((key, value), (_, was)) in keys(settings).into_iter().zip(keys(before)) {
        if value != was {
            map.insert(key.into(), value);
        }
    }
    let Ok(text) = serde_json::to_string_pretty(&Value::Object(map)) else { return };
    let temp = dir.join(format!("settings.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&temp, text)).and_then(|()| std::fs::rename(&temp, &path)) {
        tracing::error!("{} not saved: {error}", path.display());
        let _ = std::fs::remove_file(&temp);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_steps() {
        let zoom = Zoom::default();
        assert_eq!(zoom.stepped(1), Zoom(110));
        assert_eq!(zoom.stepped(-1), Zoom(90));
        assert_eq!(Zoom(300).stepped(1), Zoom(300));
        assert_eq!(Zoom(50).stepped(-1), Zoom(50));
        assert_eq!(Zoom(175).stepped(0), zoom);
        // One written by hand, between two steps, or out of them
        assert_eq!(Zoom::of(120).stepped(1), Zoom(125));
        assert_eq!(Zoom::of(120).stepped(-1), Zoom(110));
        assert_eq!(Zoom::of(5), Zoom(50));
        assert_eq!(Zoom::of(9000), Zoom(300));
    }
}
