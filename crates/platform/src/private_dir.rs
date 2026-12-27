//! A directory only the current user can read, for the short moment a native
//! capture tool needs a file.
//!
//! Files are unlinked as soon as they are read. That is not secure erasure:
//! SSDs, snapshots and backups are outside an application's control.

use std::io;
use std::path::{Path, PathBuf};

const PREFIX: &str = "snipcensor-private-";

pub struct PrivateDir(tempfile::TempDir);

impl PrivateDir {
    pub fn new() -> io::Result<Self> {
        Self::new_in(&std::env::temp_dir())
    }

    pub fn new_in(parent: &Path) -> io::Result<Self> {
        let mut builder = tempfile::Builder::new();
        builder.prefix(PREFIX);
        // The default follows the umask, which usually lets others read.
        #[cfg(unix)]
        builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
        Ok(Self(builder.tempdir_in(parent)?))
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.path().join(name)
    }
}

/// Remove directories left behind by a crash. Call once at startup, after
/// making sure no other instance is running.
pub fn clean_leftovers(parent: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return 0;
    };
    entries
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(PREFIX))
        // `file_type` does not follow symlinks, so a planted link is ignored.
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter(|e| std::fs::remove_dir_all(e.path()).is_ok())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removed_on_drop_and_after_a_crash() {
        let parent = tempfile::tempdir().unwrap();
        let d = PrivateDir::new_in(parent.path()).unwrap();
        std::fs::write(d.file("a.png"), b"x").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(d.0.path()).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
        let path = d.0.path().to_path_buf();
        drop(d);
        assert!(!path.exists());

        let crashed = PrivateDir::new_in(parent.path()).unwrap();
        let path = crashed.0.keep();
        std::fs::write(path.join("a.png"), b"x").unwrap();
        std::fs::create_dir(parent.path().join("unrelated")).unwrap();
        assert_eq!(clean_leftovers(parent.path()), 1);
        assert!(!path.exists());
        assert!(parent.path().join("unrelated").exists());
    }
}
