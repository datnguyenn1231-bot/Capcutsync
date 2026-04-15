/// root_meta_info.json manager — read, insert entry, backup
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// Read root_meta_info.json and return (root_obj, list_key, sample_entry)
pub fn read_root_meta(projects_root: &str) -> (Value, String, Option<Value>) {
    let root_path = Path::new(projects_root).join("root_meta_info.json");
    let bak_path = format!("{}.bak", root_path.display());

    // Prefer .bak if it's smaller (= original untouched by tool)
    let use_path = if Path::new(&bak_path).exists() && root_path.exists() {
        let bak_sz = fs::metadata(&bak_path).map(|m| m.len()).unwrap_or(u64::MAX);
        let root_sz = fs::metadata(&root_path).map(|m| m.len()).unwrap_or(0);
        if bak_sz < root_sz { bak_path.clone() } else { root_path.to_string_lossy().to_string() }
    } else {
        root_path.to_string_lossy().to_string()
    };

    let root: Value = fs::read_to_string(&use_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));

    // Find list key (key containing list of project entries)
    let mut list_key = String::from("all_draft_store");
    let mut sample_entry: Option<Value> = None;

    if let Some(obj) = root.as_object() {
        for (k, v) in obj {
            if let Some(arr) = v.as_array() {
                if let Some(first) = arr.first() {
                    if first.get("draft_id").is_some()
                        || first.get("draft_name").is_some()
                        || first.get("draft_fold_path").is_some()
                    {
                        list_key = k.clone();
                        sample_entry = Some(first.clone());
                        break;
                    }
                }
            }
        }
    }

    (root, list_key, sample_entry)
}

/// Create a root_meta entry from meta dict, optionally based on sample
pub fn make_root_entry(meta: &Value, sample: &Option<Value>) -> Value {
    if let Some(sample) = sample {
        if let (Some(sample_obj), Some(meta_obj)) = (sample.as_object(), meta.as_object()) {
            let mut entry = serde_json::Map::new();
            for (k, v) in sample_obj {
                if let Some(mv) = meta_obj.get(k) {
                    entry.insert(k.clone(), mv.clone());
                } else {
                    entry.insert(k.clone(), v.clone());
                }
            }
            return Value::Object(entry);
        }
    }
    meta.clone()
}

/// Insert a new entry into root_meta and write to disk (with backup)
pub fn insert_entry(projects_root: &str, meta: &Value) -> Result<(), String> {
    let root_path = Path::new(projects_root).join("root_meta_info.json");
    let bak_path = format!("{}.bak", root_path.display());

    let (mut root, list_key, sample) = read_root_meta(projects_root);

    let new_entry = make_root_entry(meta, &sample);

    let project_id = meta.get("draft_id")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    // Ensure list exists
    if root.get(&list_key).is_none() {
        root[&list_key] = json!([]);
    }

    // Remove old entry with same id
    if let Some(arr) = root[&list_key].as_array_mut() {
        arr.retain(|e| {
            e.get("draft_id").and_then(|v| v.as_str()) != Some(project_id)
        });
        arr.insert(0, new_entry);
    }

    // Backup (only once)
    if root_path.exists() && !Path::new(&bak_path).exists() {
        let _ = fs::copy(&root_path, &bak_path);
    }

    // Write
    let content = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("JSON serialize error: {e}"))?;
    fs::write(&root_path, &content)
        .map_err(|e| format!("Write root_meta error: {e}"))?;

    Ok(())
}
