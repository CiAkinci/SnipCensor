//! Preferences on disk. Rules and switches only: never images, never text
//! that was recognised in one.

use serde::{Deserialize, Serialize};
use snipcensor_core::{MaskStyle, Profile};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub onboarded: bool,
    /// "en", "tr", or empty to follow the system.
    pub locale: String,
    pub profile: Profile,
    pub mask: MaskStyle,
    pub shortcut: String,
    pub watch_folders: bool,
    pub folders: Vec<PathBuf>,
    pub watch_clipboard: bool,
    pub auto_copy: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            onboarded: false,
            locale: String::new(),
            profile: Profile::everything(),
            mask: MaskStyle::default(),
            shortcut: "CmdOrCtrl+Shift+9".into(),
            // Nothing is monitored until the user asks for it.
            watch_folders: false,
            folders: Vec::new(),
            watch_clipboard: false,
            auto_copy: false,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        std::fs::read(path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let dir = path.parent().ok_or(std::io::ErrorKind::InvalidInput)?;
        std::fs::create_dir_all(dir)?;
        let tmp = path.with_extension("tmp");
        let _ = std::fs::remove_file(&tmp);
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600); // custom terms can be private
        }
        opts.open(&tmp)?
            .write_all(&serde_json::to_vec_pretty(self)?)?;
        std::fs::rename(&tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monitoring_and_auto_copy_are_off_by_default() {
        let s = Settings::default();
        assert!(!s.watch_folders && !s.watch_clipboard && !s.auto_copy);
    }

    #[test]
    fn damaged_or_missing_settings_fall_back_to_safe_defaults() {
        let p =
            std::env::temp_dir().join(format!("snipcensor-settings-{}.json", std::process::id()));
        assert!(!Settings::load(&p).watch_clipboard);
        std::fs::write(&p, b"{ not json").unwrap();
        assert!(!Settings::load(&p).watch_clipboard);
        let s = Settings {
            watch_clipboard: true,
            ..Default::default()
        };
        s.save(&p).unwrap();
        assert!(Settings::load(&p).watch_clipboard);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(&p).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        std::fs::remove_file(&p).unwrap();
    }
}
