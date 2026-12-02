//! What a person chooses: the look, the appearance, and the colours of the folder icons. They are kept in
//! `~/.config/uspecsui/settings.json`, the place that the XDG Base Directory Specification gives to the configuration of an app, which a
//! person may edit by hand, or in `$XDG_CONFIG_HOME/uspecsui` when it is set; apart from the state, so that a setting is never lost with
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
    // A relative path in XDG_CONFIG_HOME is ignored, as the specification has it
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|base| base.is_absolute())
        .or_else(|| std::env::home_dir().map(|home| home.join(".config")))?;
    Some(base.join("uspecsui").join("settings.json"))
}

/// The settings saved; a key missing, or a value unknown, takes its default, and a file missing or unreadable is all defaults.
pub fn load() -> Settings {
    let Some(map) = path().and_then(|path| read(&path)) else { return Settings::default() };
    let pick = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
    let look = Look::ALL.into_iter().find(|look| look.key() == pick("look")).unwrap_or_default();
    let appearance = Appearance::ALL.into_iter().find(|appearance| appearance.key() == pick("appearance")).unwrap_or_default();
    let folder_icons = FolderIcons::ALL.into_iter().find(|icons| icons.key() == pick("folder_icons")).unwrap_or_default();
    Settings { look, appearance, folder_icons }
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

/// Saves the settings, keeping the keys of the file that uspecsui does not know; a temporary file is renamed over `settings.json`, so
/// that a crash never leaves half a file, and a failure is logged.
pub fn save(settings: Settings) {
    let Some(path) = path() else { return };
    let Some(dir) = path.parent() else { return };
    let mut map = read(&path).unwrap_or_default();
    map.insert("look".into(), settings.look.key().into());
    map.insert("appearance".into(), settings.appearance.key().into());
    map.insert("folder_icons".into(), settings.folder_icons.key().into());
    let Ok(text) = serde_json::to_string_pretty(&Value::Object(map)) else { return };
    let temp = dir.join(format!("settings.{}.tmp", std::process::id()));
    if let Err(error) = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&temp, text)).and_then(|()| std::fs::rename(&temp, &path)) {
        tracing::error!("{} not saved: {error}", path.display());
        let _ = std::fs::remove_file(&temp);
    }
}
