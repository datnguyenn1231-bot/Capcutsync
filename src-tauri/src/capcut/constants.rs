/// CapCut constants — paths, extensions, platform info
use std::path::PathBuf;

pub const IMAGE_EXTS: &[&str] = &[".jpg", ".jpeg", ".png", ".webp", ".bmp", ".tiff"];
pub const VIDEO_EXTS: &[&str] = &[".mp4", ".mov", ".avi", ".mkv", ".webm", ".m4v", ".wmv", ".flv"];
pub const AUDIO_EXTS: &[&str] = &[".mp3", ".m4a", ".wav", ".aac", ".ogg", ".flac"];

/// Check if file extension is a video
pub fn is_video(path: &str) -> bool {
    let lower = path.to_lowercase();
    VIDEO_EXTS.iter().any(|ext| lower.ends_with(ext))
}

/// Check if file extension is media (image or video)
pub fn is_media(path: &str) -> bool {
    let lower = path.to_lowercase();
    IMAGE_EXTS.iter().any(|ext| lower.ends_with(ext))
        || VIDEO_EXTS.iter().any(|ext| lower.ends_with(ext))
}

/// Check if file extension is audio
pub fn is_audio(path: &str) -> bool {
    let lower = path.to_lowercase();
    AUDIO_EXTS.iter().any(|ext| lower.ends_with(ext))
}

/// CapCut platform info (CapCut desktop = cc/359289)
pub fn cc_platform() -> serde_json::Value {
    serde_json::json!({
        "app_id": 359289,
        "app_source": "cc",
        "app_version": "8.3.0",
        "os": "windows"
    })
}

/// Detect CapCut Projects folder
pub fn detect_projects_root() -> Option<String> {
    let local = std::env::var("LOCALAPPDATA").ok()?;
    let projects = PathBuf::from(&local)
        .join("CapCut")
        .join("User Data")
        .join("Projects");

    let draft = projects.join("com.lveditor.draft");
    if draft.is_dir() {
        return Some(draft.to_string_lossy().replace('\\', "/"));
    }
    if projects.is_dir() {
        return Some(projects.to_string_lossy().replace('\\', "/"));
    }
    None
}

/// Convert path to forward-slash format (CapCut requirement)
pub fn forward_slash(path: &str) -> String {
    let raw = std::path::Path::new(path)
        .canonicalize()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|_| path.replace('\\', "/"));

    // Remove \\?\ prefix from canonicalize on Windows
    // After replace('\\', '/'), the prefix becomes "//?/"
    if let Some(stripped) = raw.strip_prefix("//?/") {
        stripped.to_string()
    } else if let Some(stripped) = raw.strip_prefix("//./") {
        stripped.to_string()
    } else {
        raw
    }
}

/// Resolve the local cache path for a CapCut effect/transition/filter resource.
/// CapCut stores downloaded resources at:
///   %LOCALAPPDATA%/CapCut/User Data/Cache/effect/{resource_id}/{hash_subfolder}
/// Returns the full forward-slash path if found, or empty string if not cached.
pub fn resolve_effect_cache_path(resource_id: &str) -> String {
    if resource_id.is_empty() {
        return String::new();
    }

    let local = match std::env::var("LOCALAPPDATA") {
        Ok(val) => val,
        Err(_) => return String::new(),
    };

    let effect_dir = PathBuf::from(&local)
        .join("CapCut")
        .join("User Data")
        .join("Cache")
        .join("effect")
        .join(resource_id);

    if !effect_dir.is_dir() {
        return String::new();
    }

    // Find the first subdirectory (the hash folder containing the actual resource files)
    if let Ok(entries) = std::fs::read_dir(&effect_dir) {
        for entry in entries.flatten() {
            if entry.path().is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                // Skip temporary folders
                if name.ends_with("_tmp") {
                    continue;
                }
                return forward_slash(&entry.path().to_string_lossy());
            }
        }
    }

    String::new()
}

/// Get Projects root (parent of com.lveditor.draft) from a draft folder path
pub fn get_projects_root(draft_folder: &str) -> String {
    let path = PathBuf::from(draft_folder);
    let parent = path.parent().unwrap_or(&path);
    let root_meta = parent.join("root_meta_info.json");
    if root_meta.exists() {
        return forward_slash(&parent.to_string_lossy());
    }
    let root_meta2 = path.join("root_meta_info.json");
    if root_meta2.exists() {
        return forward_slash(&path.to_string_lossy());
    }
    forward_slash(&parent.to_string_lossy())
}
