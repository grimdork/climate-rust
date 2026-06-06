//! Cross-platform directory resolution for configuration data.
//!
//! Default paths by platform:
//!
//! | OS | User config | Server config |
//! |---|---|--|
//! | macOS | `~/Library/Application Support/myapp` | `~/Library/Application Support/myapp` |
//! | Linux/Unix | `$XDG_CONFIG_HOME/myapp` or `~/.config/myapp` | `/etc/myapp` |
//! | Windows | `%AppData%/myapp` | `%ProgramData%/myapp` |

use std::path::{Path, PathBuf};

/// Cross-platform application paths.
pub struct Paths {
    pub app_name: String,
    pub user_base: PathBuf,
    pub server_base: PathBuf,
}

impl Paths {
    /// Creates a new `Paths` for the given application name.
    ///
    /// The directory is not created on disk; use [`ensure_dirs`](Paths::ensure_dirs)
    /// if you need the directories to exist.
    pub fn new(app_name: &str) -> Result<Self, String> {
        let user_base = base_config_dir().ok_or("cannot determine config directory")?;
        let server_base = base_server_dir().ok_or("cannot determine server directory")?;

        Ok(Paths {
            app_name: app_name.to_string(),
            user_base: user_base.join(app_name),
            server_base: server_base.join(app_name),
        })
    }

    /// Creates all base directories (`user_base` and `server_base`).
    pub fn ensure_dirs(&self) -> Result<(), String> {
        std::fs::create_dir_all(&self.user_base)
            .map_err(|e| format!("failed to create user config dir: {e}"))?;
        std::fs::create_dir_all(&self.server_base)
            .map_err(|e| format!("failed to create server config dir: {e}"))?;
        Ok(())
    }
}

/// Returns `true` if the path exists (file or directory).
pub fn exists(path: &Path) -> bool {
    path.exists()
}

/// Returns `true` if the path exists and is a directory.
pub fn dir_exists(path: &Path) -> bool {
    path.is_dir()
}

/// Returns `true` if the path exists and is a regular file.
pub fn file_exists(path: &Path) -> bool {
    path.is_file()
}

// ── Platform-specific base paths ─────────────────────────────────────────────

#[cfg(target_os = "macos")]
fn base_config_dir() -> Option<PathBuf> {
    let home = home_dir()?;
    Some(home.join("Library").join("Application Support"))
}

#[cfg(target_os = "macos")]
fn base_server_dir() -> Option<PathBuf> {
    base_config_dir() // Same as user on macOS
}

#[cfg(target_os = "windows")]
fn base_config_dir() -> Option<PathBuf> {
    std::env::var("AppData")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let profile = std::env::var("USERPROFILE").ok()?;
            Some(PathBuf::from(profile).join("AppData").join("Roaming"))
        })
}

#[cfg(target_os = "windows")]
fn base_server_dir() -> Option<PathBuf> {
    std::env::var("ProgramData")
        .ok()
        .map(PathBuf::from)
        .or_else(|| {
            let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
            Some(PathBuf::from(drive).join("ProgramData"))
        })
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn base_config_dir() -> Option<PathBuf> {
    // XDG on Linux/BSD
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg));
        }
    }
    let home = home_dir()?;
    Some(home.join(".config"))
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn base_server_dir() -> Option<PathBuf> {
    Some(PathBuf::from("/etc"))
}

fn home_dir() -> Option<PathBuf> {
    std::env::var("HOME").ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paths_creation() {
        let p = Paths::new("testapp").unwrap();
        assert_eq!(p.app_name, "testapp");
        assert!(p.user_base.to_string_lossy().contains("testapp"));
        assert!(p.server_base.to_string_lossy().contains("testapp"));
    }

    #[test]
    fn test_ensure_dirs() {
        let dir = std::env::temp_dir().join("climate_paths_test_ensure");
        let p = Paths {
            app_name: "test".into(),
            user_base: dir.join("user"),
            server_base: dir.join("server"),
        };
        p.ensure_dirs().unwrap();
        assert!(dir_exists(&dir.join("user")));
        assert!(dir_exists(&dir.join("server")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_exists_functions() {
        let tmp = std::env::temp_dir();
        assert!(dir_exists(&tmp));
        assert!(!file_exists(&tmp));
        assert!(!exists(&PathBuf::from("/nonexistent_path_xyz123")));
    }

    #[test]
    fn test_file_exists_true() {
        let tmp = std::env::temp_dir().join("climate_paths_test_file");
        std::fs::write(&tmp, "hello").unwrap();
        assert!(file_exists(&tmp));
        assert!(exists(&tmp));
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn test_home_dir() {
        let h = home_dir();
        assert!(h.is_some());
        let home = h.unwrap();
        assert!(!home.as_os_str().is_empty());
    }

    #[test]
    fn test_paths_on_macos() {
        let p = Paths::new("testapp").unwrap();
        #[cfg(target_os = "macos")]
        {
            let home = home_dir().unwrap();
            let expected = home.join("Library").join("Application Support").join("testapp");
            assert_eq!(p.user_base, expected);
        }
    }
}
