use std::fs::{self, File};
use std::io::Read;
use std::path::Path;
use thiserror::Error;

pub const MAX_CSV_BYTES: u64 = 10 * 1024 * 1024; // 10 MiB

pub const DEFAULT_HYMNLIST_CSV: &[u8] = include_bytes!("../resources/hymnlist.csv");

#[derive(Debug, Error)]
pub enum HymnLoadError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("CSV parse error: {0}")]
    Csv(#[from] csv::Error),
    #[error("refusing unsafe CSV path: {0}")]
    UnsafePath(String),
    #[error("CSV file exceeds maximum allowed size ({0} bytes)")]
    TooLarge(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hymn {
    pub number: usize,
    pub title: String,
}

impl Hymn {
    pub fn display(&self) -> String {
        format!("{}) {}", self.number, self.title)
    }

    pub fn matches_query(&self, query: &str) -> bool {
        let q = query.trim();
        if q.is_empty() {
            return true;
        }
        self.display().to_lowercase().contains(&q.to_lowercase())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlideContent {
    pub title: String,
    pub label: String,
}

impl SlideContent {
    pub fn from_hymn(hymn: &Hymn) -> Self {
        Self {
            title: hymn.title.clone(),
            label: hymn.number.to_string(),
        }
    }

    pub fn display(&self) -> String {
        format!("{}) {}", self.label, self.title)
    }

    pub fn fp_top_song() -> Self {
        Self {
            title: "Heaven's Jubilee".to_string(),
            label: "Front Page".to_string(),
        }
    }

    pub fn fp_bottom_song() -> Self {
        Self {
            title: "I Feel Like Traveling On".to_string(),
            label: "Front Page".to_string(),
        }
    }

    pub fn back_page() -> Self {
        Self {
            title: "I Know My Name Is There".to_string(),
            label: "Back Page".to_string(),
        }
    }
}

/// Safely split a `<number>) <title>` display entry on the first `)`.
pub fn parse_entry(entry: &str) -> (&str, &str) {
    match entry.split_once(')') {
        Some((num, title)) => (num, title),
        None => ("", entry),
    }
}

/// Parse hymn rows from raw bytes (strips optional UTF-8 BOM, skips empty rows).
pub fn parse_hymns_from_bytes(bytes: &[u8]) -> Result<Vec<Hymn>, HymnLoadError> {
    let text = String::from_utf8_lossy(bytes);
    let stripped = text.strip_prefix('\u{FEFF}').unwrap_or(&text);

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .from_reader(stripped.as_bytes());

    let mut hymns = Vec::new();
    let mut count = 0usize;
    for result in reader.records() {
        let record = result?;
        let Some(first) = record.get(0) else {
            continue;
        };
        let trimmed = first.trim();
        if trimmed.is_empty() {
            continue;
        }
        count += 1;
        hymns.push(Hymn {
            number: count,
            title: trimmed.to_uppercase(),
        });
    }

    Ok(hymns)
}

/// Load hymns from a filesystem path with regular-file, symlink, and size checks.
pub fn load_hymns_from_path(path: &Path) -> Result<Vec<Hymn>, HymnLoadError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Err(HymnLoadError::UnsafePath(format!(
            "refusing symlink: {}",
            path.display()
        )));
    }
    if !meta.is_file() {
        return Err(HymnLoadError::UnsafePath(format!(
            "not a regular file: {}",
            path.display()
        )));
    }
    if meta.len() > MAX_CSV_BYTES {
        return Err(HymnLoadError::TooLarge(meta.len()));
    }

    let file = File::open(path)?;
    let mut buf = Vec::new();
    file.take(MAX_CSV_BYTES + 1).read_to_end(&mut buf)?;
    if buf.len() as u64 > MAX_CSV_BYTES {
        return Err(HymnLoadError::TooLarge(buf.len() as u64));
    }

    parse_hymns_from_bytes(&buf)
}

/// Load from `path`, falling back to the bundled `resources/hymnlist.csv` if missing/unreadable.
pub fn load_hymns_with_fallback(path: &Path) -> (Vec<Hymn>, Option<String>) {
    match load_hymns_from_path(path) {
        Ok(list) => (list, None),
        Err(err) => {
            let fallback = parse_hymns_from_bytes(DEFAULT_HYMNLIST_CSV).unwrap_or_default();
            (
                fallback,
                Some(format!(
                    "Could not load CSV ({}); using bundled hymn list.",
                    err
                )),
            )
        }
    }
}
