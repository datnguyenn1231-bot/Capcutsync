/// Repair command — fix paths and rebuild root_meta_info.json
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use tauri::{AppHandle, Emitter};

use crate::capcut::constants::forward_slash;
use crate::capcut::root_meta;
use crate::commands::build_project::BuildLog;

fn emit_log(app: &AppHandle, msg: &str) {
    let _ = app.emit("build-log", BuildLog { message: msg.to_string() });
}

#[tauri::command]
pub async fn repair_all(app: AppHandle, draft_folder: String) -> Result<usize, String> {
    let projects_root = crate::capcut::constants::get_projects_root(&draft_folder);
    emit_log(&app, &format!("📂 Draft    : {}", draft_folder));
    emit_log(&app, &format!("📄 root_meta: {}", projects_root));

    let root_path = Path::new(&projects_root).join("root_meta_info.json");
    let bak_path = format!("{}.bak", root_path.display());

    // Restore from backup if smaller
    if Path::new(&bak_path).exists() && root_path.exists() {
        let bak_sz = fs::metadata(&bak_path).map(|m| m.len()).unwrap_or(u64::MAX);
        let root_sz = fs::metadata(&root_path).map(|m| m.len()).unwrap_or(0);
        if bak_sz < root_sz {
            let _ = fs::copy(&bak_path, &root_path);
            emit_log(&app, &format!("♻ Restored from .bak ({}KB)", bak_sz / 1024));
        }
    }

    let (mut root, list_key, sample) = root_meta::read_root_meta(&projects_root);
    emit_log(&app, &format!("🔑 list_key: '{}'", list_key));

    // Scan draft folder for projects
    let mut entries: Vec<Value> = Vec::new();
    let mut seen_ids = std::collections::HashSet::new();

    // Scan folders
    let mut scan_folders = vec![draft_folder.clone()];
    let sub_draft = Path::new(&draft_folder).join("com.lveditor.draft");
    if sub_draft.is_dir() {
        scan_folders.insert(0, sub_draft.to_string_lossy().to_string());
    }

    for scan_root in &scan_folders {
        let read_dir = fs::read_dir(scan_root)
            .map_err(|e| format!("Cannot read {}: {}", scan_root, e))?;

        for entry in read_dir.flatten() {
            let p = entry.path();
            if !p.is_dir() { continue; }

            let mf = p.join("draft_meta_info.json");
            if !mf.exists() { continue; }

            let item_name = p.file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();

            match (|| -> Result<(), String> {
                let meta_str = fs::read_to_string(&mf)
                    .map_err(|e| format!("Read error: {e}"))?;
                let mut meta: Value = serde_json::from_str(&meta_str)
                    .map_err(|e| format!("JSON parse error: {e}"))?;

                // Fix paths
                let p_str = p.to_string_lossy().to_string();
                meta["draft_fold_path"] = json!(forward_slash(&p_str));
                meta["draft_root_path"] = json!(forward_slash(scan_root));

                // Write back
                let updated = serde_json::to_string_pretty(&meta)
                    .map_err(|e| format!("JSON serialize error: {e}"))?;
                fs::write(&mf, &updated)
                    .map_err(|e| format!("Write error: {e}"))?;

                let did = meta.get("draft_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();

                if !did.is_empty() && !seen_ids.contains(&did) {
                    seen_ids.insert(did);
                    entries.push(root_meta::make_root_entry(&meta, &sample));
                    emit_log(&app, &format!("  ✓ {}", item_name));
                }

                Ok(())
            })() {
                Ok(_) => {}
                Err(e) => {
                    emit_log(&app, &format!("  ⚠ {}: {}", item_name, e));
                }
            }
        }
    }

    // Sort by modified time (newest first)
    entries.sort_by(|a, b| {
        let ta = a.get("tm_draft_modified").and_then(|v| v.as_u64()).unwrap_or(0);
        let tb = b.get("tm_draft_modified").and_then(|v| v.as_u64()).unwrap_or(0);
        tb.cmp(&ta)
    });

    let count = entries.len();
    root[&list_key] = json!(entries);

    let content = serde_json::to_string_pretty(&root)
        .map_err(|e| format!("JSON error: {e}"))?;
    fs::write(&root_path, &content)
        .map_err(|e| format!("Write error: {e}"))?;

    emit_log(&app, &format!("\n✅ root_meta_info.json: {} projects fixed", count));

    Ok(count)
}
