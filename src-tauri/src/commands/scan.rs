/// Scan commands - detect projects, scan media/audio files
use crate::capcut::constants::{detect_projects_root, forward_slash, is_audio, is_media};
use serde::Serialize;
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct ScanResult {
    pub files: Vec<String>,
    pub count: usize,
}

#[derive(Serialize)]
pub struct AutoDetectResult {
    pub media_files: Vec<String>,
    pub audio_files: Vec<String>,
    pub media_count: usize,
    pub audio_count: usize,
    pub media_folder: Option<String>,
    pub audio_folder: Option<String>,
    pub draft_folder: Option<String>,
}

/// Natural sort key - extract numeric parts for proper ordering (1, 2, 10 instead of 1, 10, 2)
fn natural_sort_key(path: &str) -> Vec<NaturalToken> {
    let name = Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut is_digit: Option<bool> = None;

    for ch in name.chars() {
        let d = ch.is_ascii_digit();
        match is_digit {
            None => {
                is_digit = Some(d);
                current.push(ch);
            }
            Some(prev_d) if prev_d == d => {
                current.push(ch);
            }
            Some(prev_d) => {
                if prev_d {
                    tokens.push(NaturalToken::Num(current.parse::<u64>().unwrap_or(0)));
                } else {
                    tokens.push(NaturalToken::Str(current.to_lowercase()));
                }
                current = ch.to_string();
                is_digit = Some(d);
            }
        }
    }

    if !current.is_empty() {
        if is_digit == Some(true) {
            tokens.push(NaturalToken::Num(current.parse::<u64>().unwrap_or(0)));
        } else {
            tokens.push(NaturalToken::Str(current.to_lowercase()));
        }
    }

    tokens
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum NaturalToken {
    Num(u64),
    Str(String),
}

fn sorted_files(folder: &str, filter: fn(&str) -> bool) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();

    if let Ok(entries) = std::fs::read_dir(folder) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                let path_str = path.to_string_lossy().to_string();
                if filter(&path_str) {
                    files.push(path_str);
                }
            }
        }
    }

    files.sort_by(|a, b| natural_sort_key(a).cmp(&natural_sort_key(b)));
    files
}

#[derive(Default)]
struct AutoDetectBuckets {
    media_files: Vec<String>,
    audio_files: Vec<String>,
    media_seen: HashSet<String>,
    audio_seen: HashSet<String>,
    draft_folder: Option<String>,
}

fn normalize_path(path: &Path) -> String {
    forward_slash(&path.to_string_lossy())
}

fn remember_draft_folder(path: &Path, buckets: &mut AutoDetectBuckets) {
    if buckets.draft_folder.is_some() || !path.is_dir() {
        return;
    }

    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    if file_name == "com.lveditor.draft" {
        buckets.draft_folder = Some(normalize_path(path));
        return;
    }

    let nested_draft = path.join("com.lveditor.draft");
    if nested_draft.is_dir() {
        buckets.draft_folder = Some(normalize_path(&nested_draft));
        return;
    }

    let looks_like_project = path.join("draft_content.json").is_file()
        || path.join("draft_info.json").is_file()
        || path.join("draft_meta_info.json").is_file();

    if looks_like_project {
        if let Some(parent) = path.parent() {
            let parent_name = parent
                .file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .unwrap_or_default();

            if parent_name == "com.lveditor.draft" {
                buckets.draft_folder = Some(normalize_path(parent));
            }
        }
    }
}

fn classify_path(path: &Path, buckets: &mut AutoDetectBuckets) {
    remember_draft_folder(path, buckets);

    if path.is_file() {
        let normalized = normalize_path(path);

        if is_media(&normalized) && buckets.media_seen.insert(normalized.clone()) {
            buckets.media_files.push(normalized);
        } else if is_audio(&normalized) && buckets.audio_seen.insert(normalized.clone()) {
            buckets.audio_files.push(normalized);
        }

        return;
    }

    if !path.is_dir() {
        return;
    }

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            classify_path(&entry.path(), buckets);
        }
    }
}

fn detect_single_parent(files: &[String]) -> Option<String> {
    let parents: BTreeSet<String> = files
        .iter()
        .filter_map(|file| Path::new(file).parent().map(normalize_path))
        .collect();

    if parents.len() == 1 {
        parents.into_iter().next()
    } else {
        None
    }
}

#[tauri::command]
pub fn scan_media(folder: String) -> ScanResult {
    let files = sorted_files(&folder, is_media);
    let count = files.len();
    ScanResult { files, count }
}

#[tauri::command]
pub fn scan_audio(folder: String) -> ScanResult {
    let files = sorted_files(&folder, is_audio);
    let count = files.len();
    ScanResult { files, count }
}

#[tauri::command]
pub fn auto_detect_inputs(paths: Vec<String>) -> AutoDetectResult {
    let mut buckets = AutoDetectBuckets::default();

    for raw_path in paths {
        let path = PathBuf::from(raw_path);
        if path.exists() {
            classify_path(&path, &mut buckets);
        }
    }

    buckets
        .media_files
        .sort_by(|a, b| natural_sort_key(a).cmp(&natural_sort_key(b)));
    buckets
        .audio_files
        .sort_by(|a, b| natural_sort_key(a).cmp(&natural_sort_key(b)));

    let media_folder = detect_single_parent(&buckets.media_files);
    let audio_folder = detect_single_parent(&buckets.audio_files);
    let media_count = buckets.media_files.len();
    let audio_count = buckets.audio_files.len();

    AutoDetectResult {
        media_files: buckets.media_files,
        audio_files: buckets.audio_files,
        media_count,
        audio_count,
        media_folder,
        audio_folder,
        draft_folder: buckets.draft_folder.or_else(detect_projects_root),
    }
}

#[tauri::command]
pub fn detect_projects() -> Option<String> {
    detect_projects_root()
}
