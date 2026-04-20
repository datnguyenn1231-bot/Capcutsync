/// Build draft_content.json (and draft_info.json - same content)
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::capcut::constants::cc_platform;

fn uid() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

fn now_us() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

/// Build the complete draft_content.json structure
pub fn build(
    project_id: &str,
    project_name: &str,
    total_us: u64,
    vid_mats: Vec<Value>,
    aud_mats: Vec<Value>,
    transition_mats: Vec<Value>,
    filter_mats: Vec<Value>,
    effect_mats: Vec<Value>,
    speed_mats: Vec<Value>,
    animation_mats: Vec<Value>,
    audio_fade_mats: Vec<Value>,
    audio_effect_mats: Vec<Value>,
    canvas_mats: Vec<Value>,
    text_mats: Vec<Value>,
    vid_segs: Vec<Value>,
    aud_segs: Vec<Value>,
    filter_segs: Vec<Value>,
    effect_segs: Vec<Value>,
    text_segs: Vec<Value>,
) -> Value {
    let platform = cc_platform();
    let ts = now_us();
    let mut tracks = vec![
        json!({
            "attribute": 0, "flag": 0, "id": uid(), "is_default_name": true,
            "name": "", "segments": vid_segs, "type": "video"
        }),
        json!({
            "attribute": 0, "flag": 0, "id": uid(), "is_default_name": true,
            "name": "", "segments": aud_segs, "type": "audio"
        }),
    ];

    if !effect_segs.is_empty() {
        tracks.push(json!({
            "attribute": 0, "flag": 0, "id": uid(), "is_default_name": true,
            "name": "", "segments": effect_segs, "type": "effect"
        }));
    }

    if !filter_segs.is_empty() {
        tracks.push(json!({
            "attribute": 0, "flag": 0, "id": uid(), "is_default_name": true,
            "name": "", "segments": filter_segs, "type": "filter"
        }));
    }

    if !text_segs.is_empty() {
        tracks.push(json!({
            "attribute": 0, "flag": 0, "id": uid(), "is_default_name": true,
            "name": "", "segments": text_segs, "type": "text"
        }));
    }

    json!({
        "canvas_config": { "background": null, "height": 1080, "ratio": "original", "width": 1920 },
        "color_space": 0,
        "config": {
            "adjust_max_index": 1,
            "attachment_info": [],
            "combination_max_index": 1,
            "export_range": null,
            "extract_audio_last_index": 1,
            "lyrics_recognition_id": "",
            "lyrics_sync": true,
            "lyrics_taskinfo": [],
            "maintrack_adsorb": true,
            "material_save_mode": 0,
            "multi_language_current": "none",
            "multi_language_list": [],
            "multi_language_main": "none",
            "multi_language_mode": "none",
            "original_sound_last_index": 1,
            "record_audio_last_index": 1,
            "sticker_max_index": 1,
            "subtitle_keywords_config": null,
            "subtitle_recognition_id": "",
            "subtitle_sync": true,
            "subtitle_taskinfo": [],
            "system_font_list": [],
            "video_mute": false,
            "zoom_info_params": null
        },
        "cover": null,
        "create_time": ts,
        "draft_type": "video",
        "duration": total_us,
        "extra_info": null,
        "fps": 30.0,
        "free_render_index_mode_on": false,
        "group_container": null,
        "id": project_id,
        "is_drop_frame_timecode": false,
        "keyframe_graph_list": [],
        "keyframes": {
            "adjusts": [], "audios": [], "effects": [], "filters": [],
            "handwrites": [], "stickers": [], "texts": [], "videos": []
        },
        "last_modified_platform": platform,
        "lyrics_effects": [],
        "materials": {
            "ai_translates": [], "audio_balances": [],
            "audio_effects": audio_effect_mats, "audio_fades": audio_fade_mats,
            "audio_track_indexes": [],
            "audios": aud_mats, "beats": [], "canvases": canvas_mats, "chromas": [],
            "color_curves": [], "digital_humans": [], "drafts": [],
            "effects": filter_mats, "flowers": [], "green_screens": [],
            "handwrites": [], "hsl": [], "images": [],
            "log_color_wheels": [], "loudnesses": [],
            "manual_deformations": [], "masks": [],
            "material_animations": animation_mats,
            "material_colors": [], "multi_language_refs": [],
            "placeholders": [], "plugin_effects": [],
            "primary_color_wheels": [], "realtime_denoises": [],
            "shapes": [], "smart_crops": [], "smart_relights": [],
            "sound_channel_mappings": [], "speeds": speed_mats, "stickers": [],
            "tail_leaders": [], "text_templates": [], "texts": text_mats,
            "time_marks": [], "transitions": transition_mats, "video_effects": effect_mats,
            "video_trackings": [], "videos": vid_mats,
            "vocal_beautifys": [], "vocal_separations": [],
            "huazi": [], "placeholder_infos": []
        },
        "mutable_config": null,
        "name": project_name,
        "new_version": "110.0.0",
        "path": "",
        "platform": platform,
        "relationships": [],
        "render_index_track_mode_on": true,
        "retouch_cover": null,
        "smart_ads_info": { "draft_url": "", "page_from": "", "routine": "" },
        "source": "default",
        "static_cover_image_path": "",
        "time_marks": null,
        "tracks": tracks,
        "update_time": ts,
        "version": 360000
    })
}
