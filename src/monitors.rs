use display_info::DisplayInfo;
use tracing::warn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorInfo {
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub is_primary: bool,
}

impl Default for MonitorInfo {
    fn default() -> Self {
        Self {
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            is_primary: true,
        }
    }
}

/// Safely enumerate connected monitors, returning an empty Vec if display probing fails.
pub fn enumerate_monitors() -> Vec<MonitorInfo> {
    match DisplayInfo::all() {
        Ok(list) => list
            .into_iter()
            .filter_map(|d| {
                let name = if !d.name.trim().is_empty() {
                    d.name
                } else if !d.friendly_name.trim().is_empty() {
                    d.friendly_name
                } else {
                    format!("Display-{}", d.id)
                };
                if d.width == 0 || d.height == 0 {
                    return None;
                }
                Some(MonitorInfo {
                    name,
                    x: d.x,
                    y: d.y,
                    width: d.width,
                    height: d.height,
                    is_primary: d.is_primary,
                })
            })
            .collect(),
        Err(err) => {
            warn!("Could not enumerate monitors: {err}");
            Vec::new()
        }
    }
}

/// Pick the default monitor name (prefers the last monitor, matching the Python app's behavior
/// of targeting the secondary/projector display when attached).
pub fn default_monitor_name(monitors: &[MonitorInfo]) -> String {
    monitors
        .last()
        .map(|m| m.name.clone())
        .unwrap_or_default()
}

/// Resolve the target monitor by name, falling back to the last/primary monitor or a 1920x1080 default.
pub fn resolve_monitor(monitors: &[MonitorInfo], preferred: &str) -> MonitorInfo {
    if !preferred.is_empty()
        && let Some(found) = monitors.iter().find(|m| m.name == preferred)
    {
        return found.clone();
    }
    monitors
        .last()
        .cloned()
        .unwrap_or_default()
}
