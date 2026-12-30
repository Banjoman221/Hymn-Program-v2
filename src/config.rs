use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;
use thiserror::Error;
use tracing::warn;

pub const MAX_CONFIG_BYTES: u64 = 256 * 1024; // 256 KiB

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("refusing unsafe path: {0}")]
    UnsafePath(String),
    #[error("configuration file exceeds size limit ({0} bytes)")]
    TooLarge(u64),
}

#[derive(Debug, Error)]
pub enum SafeReadError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("refusing unsafe path: {0}")]
    UnsafePath(String),
    #[error("file exceeds size limit ({0} bytes)")]
    TooLarge(u64),
}

/// Atomically open a regular file without following symlinks (O_NOFOLLOW on Unix)
/// and read up to `max_bytes` after verifying file type and size via fstat on the open FD.
pub fn read_regular_file_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SafeReadError> {
    #[cfg(unix)]
    let file = {
        use std::os::unix::fs::OpenOptionsExt;
        match fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path)
        {
            Ok(f) => f,
            Err(err) if err.raw_os_error() == Some(libc::ELOOP) => {
                return Err(SafeReadError::UnsafePath(format!(
                    "refusing symlink: {}",
                    path.display()
                )));
            }
            Err(err) => return Err(SafeReadError::Io(err)),
        }
    };

    #[cfg(not(unix))]
    let file = {
        let meta = fs::symlink_metadata(path)?;
        if meta.file_type().is_symlink() {
            return Err(SafeReadError::UnsafePath(format!(
                "refusing symlink: {}",
                path.display()
            )));
        }
        fs::File::open(path)?
    };

    // Inspect the opened file descriptor itself (eliminates TOCTOU).
    let meta = file.metadata()?;
    if !meta.is_file() {
        return Err(SafeReadError::UnsafePath(format!(
            "not a regular file: {}",
            path.display()
        )));
    }
    if meta.len() > max_bytes {
        return Err(SafeReadError::TooLarge(meta.len()));
    }

    let mut buf = Vec::new();
    file.take(max_bytes + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > max_bytes {
        return Err(SafeReadError::TooLarge(buf.len() as u64));
    }
    Ok(buf)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub background: String,
    pub monitor: String,
    #[serde(rename = "csvFile")]
    pub csv_file: String,
    pub powerpoint: String,
}

impl AppSettings {
    pub fn defaults(app_dir: &Path, default_monitor: String) -> Self {
        let res = app_dir.join("resources");
        Self {
            background: path_to_slash_string(&res.join("1000014238.png")),
            monitor: default_monitor,
            csv_file: path_to_slash_string(&res.join("hymnlist.csv")),
            powerpoint: path_to_slash_string(&res.join("church slides.pptx")),
        }
    }
}

pub fn path_to_slash_string(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Resolve the application's installation directory without relying on current working directory.
pub fn app_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        if !parent.join("resources").is_dir() {
            let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
            if manifest_dir.join("resources").is_dir() {
                return manifest_dir;
            }
        }
        return parent.to_path_buf();
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Return a validated absolute base directory from an env var value, ignoring empty or relative values.
pub fn parse_absolute_env_dir(val: Option<&str>) -> Option<PathBuf> {
    let raw = val?.trim();
    if raw.is_empty() || raw.contains('\0') {
        return None;
    }
    let path = PathBuf::from(raw);
    if path.is_absolute() {
        Some(path)
    } else {
        None
    }
}

/// Return a per-user writable configuration directory matching the Python app's location.
pub fn config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(base) = parse_absolute_env_dir(std::env::var("APPDATA").ok().as_deref()) {
            return base.join("HymnOS");
        }
    }

    #[cfg(target_os = "macos")]
    {
        if let Some(base) = directories::BaseDirs::new() {
            return base.config_dir().join("HymnOS");
        }
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(base) = parse_absolute_env_dir(std::env::var("XDG_CONFIG_HOME").ok().as_deref())
        {
            return base.join("HymnOS");
        }
        if let Some(base) = directories::BaseDirs::new() {
            return base.home_dir().join(".config").join("HymnOS");
        }
    }

    if let Some(base) = directories::BaseDirs::new() {
        return base.config_dir().join("HymnOS");
    }

    app_dir().join("backend")
}

pub fn settings_file_path() -> PathBuf {
    config_dir().join("Setting.json")
}

pub fn legacy_settings_file_path(app_root: &Path) -> PathBuf {
    app_root.join("backend").join("Setting.json")
}

/// Validate a raw JSON value into `AppSettings`, falling back field-by-field to defaults.
pub fn validate_settings(raw: &Value, defaults: &AppSettings) -> AppSettings {
    let mut merged = defaults.clone();
    let Some(map) = raw.as_object() else {
        return merged;
    };

    let clean_str = |key: &str| -> Option<String> {
        let val = map.get(key)?.as_str()?;
        if val.contains('\0') {
            return None;
        }
        Some(val.to_string())
    };

    if let Some(v) = clean_str("background") {
        merged.background = v;
    }
    if let Some(v) = clean_str("monitor") {
        merged.monitor = v;
    }
    if let Some(v) = clean_str("csvFile") {
        merged.csv_file = v;
    }
    if let Some(v) = clean_str("powerpoint") {
        merged.powerpoint = v;
    }

    merged
}

/// Ensure a directory is not a symlink, is created with 0o700 on Unix, and is owned by the current UID.
fn ensure_safe_dir(dir: &Path) -> Result<(), ConfigError> {
    match fs::symlink_metadata(dir) {
        Ok(meta) => {
            if meta.file_type().is_symlink() {
                return Err(ConfigError::UnsafePath(format!(
                    "directory must not be a symlink: {}",
                    dir.display()
                )));
            }
            if !meta.is_dir() {
                return Err(ConfigError::UnsafePath(format!(
                    "path is not a directory: {}",
                    dir.display()
                )));
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                // SAFETY: `getuid` takes no pointers and is always safe to call.
                let uid = unsafe { libc::getuid() };
                if meta.uid() != uid {
                    return Err(ConfigError::UnsafePath(format!(
                        "directory is not owned by current user: {}",
                        dir.display()
                    )));
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let mut builder = fs::DirBuilder::new();
            builder.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                builder.mode(0o700);
            }
            builder.create(dir)?;
        }
        Err(e) => return Err(ConfigError::Io(e)),
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }

    Ok(())
}

fn read_bounded_json(path: &Path) -> Result<Value, ConfigError> {
    let buf = read_regular_file_bounded(path, MAX_CONFIG_BYTES).map_err(|err| match err {
        SafeReadError::Io(e) => ConfigError::Io(e),
        SafeReadError::UnsafePath(s) => ConfigError::UnsafePath(s),
        SafeReadError::TooLarge(n) => ConfigError::TooLarge(n),
    })?;
    Ok(serde_json::from_slice(&buf)?)
}

/// Atomically write validated settings JSON to `target` with restrictive permissions.
pub fn write_settings_to(
    target: &Path,
    settings: &AppSettings,
    defaults: &AppSettings,
) -> Result<AppSettings, ConfigError> {
    let raw = serde_json::to_value(settings)?;
    let validated = validate_settings(&raw, defaults);

    let parent = target.parent().ok_or_else(|| {
        ConfigError::UnsafePath(format!("no parent directory for {}", target.display()))
    })?;
    ensure_safe_dir(parent)?;

    if let Ok(meta) = fs::symlink_metadata(target)
        && meta.file_type().is_symlink()
    {
        return Err(ConfigError::UnsafePath(format!(
            "refusing to overwrite symlink: {}",
            target.display()
        )));
    }

    let mut tmp = NamedTempFile::new_in(parent)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o600))?;
    }

    let json = serde_json::to_string_pretty(&validated)?;
    tmp.write_all(json.as_bytes())?;
    tmp.write_all(b"\n")?;
    tmp.as_file().sync_all()?;
    tmp.persist(target).map_err(|e| ConfigError::Io(e.error))?;

    Ok(validated)
}

/// Read settings from `target`, migrating from `legacy_path` if needed and falling back
/// safely to `defaults` on corrupt or unreadable files.
pub fn load_settings_from(
    target: &Path,
    legacy_path: Option<&Path>,
    app_root: &Path,
    defaults: &AppSettings,
) -> AppSettings {
    match read_bounded_json(target) {
        Ok(raw) => validate_settings(&raw, defaults),
        Err(ConfigError::Io(err)) if err.kind() == std::io::ErrorKind::NotFound => {
            let mut initial = defaults.clone();
            if let Some(legacy) = legacy_path
                && let Ok(raw) = read_bounded_json(legacy)
            {
                let mut migrated = validate_settings(&raw, defaults);
                if let Ok(canonical_root) = fs::canonicalize(app_root) {
                    for (field, fallback) in [
                        (&mut migrated.background, &defaults.background),
                        (&mut migrated.csv_file, &defaults.csv_file),
                        (&mut migrated.powerpoint, &defaults.powerpoint),
                    ] {
                        let p = Path::new(field.as_str());
                        if p.is_absolute()
                            && !fs::canonicalize(p)
                                .map(|c| c.starts_with(&canonical_root))
                                .unwrap_or(false)
                        {
                            *field = fallback.clone();
                        }
                    }
                }
                initial = migrated;
            }
            if let Err(err) = write_settings_to(target, &initial, defaults) {
                warn!("Could not persist initial settings to {}: {err}", target.display());
            }
            initial
        }
        Err(err) => {
            warn!(
                "Invalid or unreadable settings file {} ({err}); using defaults",
                target.display()
            );
            defaults.clone()
        }
    }
}

/// Resolve a configured asset path relative to `app_root` when not absolute.
pub fn resolve_asset_path(app_root: &Path, configured: &str) -> PathBuf {
    let p = Path::new(configured);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        app_root.join(p)
    }
}
