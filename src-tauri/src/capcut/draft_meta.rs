/// Build draft_meta_info.json
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::capcut::constants::forward_slash;

fn ts_us() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

/// Build the draft_meta_info.json structure
pub fn build(
    project_id: &str,
    project_name: &str,
    total_us: u64,
    folder_path: &str,
    draft_root: &str,
) -> Value {
    let ts = ts_us();
    let folder_fw = forward_slash(folder_path);
    let draft_fw = forward_slash(draft_root);

    json!({
        "draft_fold_path": folder_fw,
        "draft_id": project_id,
        "draft_name": project_name,
        "draft_root_path": draft_fw,
        "draft_cover": "draft_cover.jpg",
        "tm_draft_create": ts,
        "tm_draft_modified": ts,
        "tm_draft_removed": 0,
        "tm_duration": total_us,
        "tm_draft_cloud_completed": "",
        "tm_draft_cloud_modified": 0,
        "tm_draft_cloud_entry_id": -1,
        "tm_draft_cloud_parent_entry_id": -1,
        "tm_draft_cloud_space_id": -1,
        "tm_draft_cloud_user_id": -1,
        "cloud_draft_cover": false,
        "cloud_draft_sync": false,
        "cloud_package_completed_time": "",
        "draft_cloud_capcut_purchase_info": "",
        "draft_cloud_last_action_download": false,
        "draft_cloud_package_type": "",
        "draft_cloud_purchase_info": "",
        "draft_cloud_template_id": "",
        "draft_cloud_tutorial_info": "",
        "draft_cloud_videocut_purchase_info": "",
        "draft_deeplink_url": "",
        "draft_enterprise_info": {
            "draft_enterprise_extra": "",
            "draft_enterprise_id": "",
            "draft_enterprise_name": "",
            "enterprise_material": []
        },
        "draft_is_ae_produce": false,
        "draft_is_ai_packaging_used": false,
        "draft_is_ai_shorts": false,
        "draft_is_ai_translate": false,
        "draft_is_article_video_draft": false,
        "draft_is_cloud_temp_draft": false,
        "draft_is_from_deeplink": "false",
        "draft_is_invisible": false,
        "draft_is_web_article_video": false,
        "draft_need_rename_folder": false,
        "draft_web_article_video_enter_from": "",
        "draft_materials": [],
        "draft_materials_copied_info": [],
        "draft_new_version": "",
        "draft_removable_storage_device": "",
        "draft_segment_extra_info": [],
        "draft_timeline_materials_size_": 0,
        "draft_type": ""
    })
}
