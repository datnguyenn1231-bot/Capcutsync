/// CapCut material builders - video/audio materials + segments + transitions/effects/filters
use serde::Serialize;
use serde_json::{json, Value};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::capcut::constants::forward_slash;

#[derive(Clone, Copy)]
pub struct TransitionPreset {
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
    pub default_duration_us: u64,
    pub is_overlap: bool,
}

#[derive(Clone, Copy)]
pub struct FilterPreset {
    pub key: &'static str,
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
}

#[derive(Clone, Copy)]
pub struct EffectPreset {
    pub key: &'static str,
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
}

#[derive(Serialize, Clone, Copy)]
pub struct PresetInfo {
    pub key: &'static str,
    pub name: &'static str,
}

// Filter IDs sourced from pyCapCut metadata (verified working)
// CRITICAL: effect_id MUST equal resource_id for CapCut CDN resolution
const FILTER_PRESETS: [FilterPreset; 4] = [
    FilterPreset {
        key: "lofi-ii",
        name: "复古2",
        effect_id: "7200967331189625345",
        resource_id: "7200967331189625345",
    },
    FilterPreset {
        key: "vhs-iii",
        name: "VHS III",
        effect_id: "6764669298095952396",
        resource_id: "6764669298095952396",
    },
    FilterPreset {
        key: "cold-blue",
        name: "冷蓝",
        effect_id: "7145435225860870657",
        resource_id: "7145435225860870657",
    },
    FilterPreset {
        key: "retro-industrial",
        name: "暗调",
        effect_id: "7187785578010644994",
        resource_id: "7187785578010644994",
    },
];

// Effect IDs sourced from pyCapCut VideoSceneEffectType (verified working)
// CRITICAL: effect_id MUST equal resource_id for CapCut CDN resolution
const EFFECT_PRESETS: [EffectPreset; 4] = [
    EffectPreset {
        key: "light-glitch",
        name: "弯曲故障",
        resource_id: "7405167267996044550",
        effect_id: "7405167267996044550",
    },
    EffectPreset {
        key: "bw-film",
        name: "复古 DV",
        resource_id: "7399470314947611909",
        effect_id: "7399470314947611909",
    },
    EffectPreset {
        key: "gold-glow",
        name: "发光",
        resource_id: "7399472139515989254",
        effect_id: "7399472139515989254",
    },
    EffectPreset {
        key: "shake-flash",
        name: "左右摇晃",
        resource_id: "7395465237777960198",
        effect_id: "7395465237777960198",
    },
];

fn uid() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn now_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

pub fn list_filter_presets() -> Vec<PresetInfo> {
    FILTER_PRESETS
        .iter()
        .map(|preset| PresetInfo {
            key: preset.key,
            name: preset.name,
        })
        .collect()
}

pub fn list_effect_presets() -> Vec<PresetInfo> {
    EFFECT_PRESETS
        .iter()
        .map(|preset| PresetInfo {
            key: preset.key,
            name: preset.name,
        })
        .collect()
}

pub fn list_transition_presets() -> Vec<PresetInfo> {
    vec![
        PresetInfo { key: "none", name: "Tắt" },
        PresetInfo { key: "blend", name: "Hòa trộn" },
        PresetInfo { key: "dissolve", name: "Chuyển mờ" },
        PresetInfo { key: "slide-left", name: "Trượt trái" },
        PresetInfo { key: "blur", name: "Mờ mềm" },
        PresetInfo { key: "flash-white", name: "Flash trắng" },
        PresetInfo { key: "flash-black", name: "Flash đen" },
        PresetInfo { key: "glitch", name: "Nhiễu sóng" },
        PresetInfo { key: "color-dissolve", name: "Hòa tan" },
        PresetInfo { key: "slide-up", name: "Trượt lên" },
        PresetInfo { key: "zoom-in", name: "Phóng to" },
    ]
}

pub fn find_transition_preset(key: &str) -> Option<TransitionPreset> {
    // Transition IDs sourced from pyCapCut TransitionType (verified working)
    // CRITICAL: effect_id MUST equal resource_id for CapCut CDN resolution
    match key {
        "blend" => Some(TransitionPreset {
            name: "叠化",
            resource_id: "6724845717472416269",
            effect_id: "6724845717472416269",
            default_duration_us: 1_000_000,
            is_overlap: true,
        }),
        "dissolve" => Some(TransitionPreset {
            name: "色彩溶解",
            resource_id: "6724846004274729480",
            effect_id: "6724846004274729480",
            default_duration_us: 500_000,
            is_overlap: true,
        }),
        "slide-left" => Some(TransitionPreset {
            name: "向左",
            resource_id: "6724227717195108867",
            effect_id: "6724227717195108867",
            default_duration_us: 500_000,
            is_overlap: false,
        }),
        "blur" => Some(TransitionPreset {
            name: "转场-模糊",
            resource_id: "6916426617455645186",
            effect_id: "6916426617455645186",
            default_duration_us: 500_000,
            is_overlap: true,
        }),
        "flash-white" => Some(TransitionPreset {
            name: "闪白",
            resource_id: "6724845376098013708",
            effect_id: "6724845376098013708",
            default_duration_us: 500_000,
            is_overlap: false,
        }),
        "flash-black" => Some(TransitionPreset {
            name: "闪黑",
            resource_id: "6724239388189921806",
            effect_id: "6724239388189921806",
            default_duration_us: 500_000,
            is_overlap: false,
        }),
        "glitch" => Some(TransitionPreset {
            name: "故障",
            resource_id: "6725771847444468236",
            effect_id: "6725771847444468236",
            default_duration_us: 1_000_000,
            is_overlap: false,
        }),
        "color-dissolve" => Some(TransitionPreset {
            name: "叠化",
            resource_id: "6724845717472416269",
            effect_id: "6724845717472416269",
            default_duration_us: 500_000,
            is_overlap: true,
        }),
        "slide-up" => Some(TransitionPreset {
            name: "上移",
            resource_id: "6724846395116753416",
            effect_id: "6724846395116753416",
            default_duration_us: 500_000,
            is_overlap: true,
        }),
        "zoom-in" => Some(TransitionPreset {
            name: "推近",
            resource_id: "6724226861666144779",
            effect_id: "6724226861666144779",
            default_duration_us: 1_000_000,
            is_overlap: false,
        }),
        _ => None,
    }
}

pub fn find_filter_preset(key: &str) -> Option<FilterPreset> {
    FILTER_PRESETS.iter().copied().find(|preset| preset.key == key)
}

pub fn find_effect_preset(key: &str) -> Option<EffectPreset> {
    EFFECT_PRESETS.iter().copied().find(|preset| preset.key == key)
}

/// Create a Speed material entry (required by CapCut for each segment)
pub fn make_speed_material(speed: f64) -> (String, Value) {
    let id = uid();
    let mat = json!({
        "curve_speed": null,
        "id": id,
        "mode": 0,
        "speed": speed,
        "type": "speed"
    });
    (id, mat)
}

/// Create video material (supports both photo and video)
pub fn make_video_material(media_path: &str, dur: u64, is_vid: bool, width: u32, height: u32) -> (String, Value) {
    let mid = uid();
    let fw = forward_slash(media_path);
    let mat_type = if is_vid { "video" } else { "photo" };
    let material_name = Path::new(media_path)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ts = now_secs();
    let ts_ms = now_millis();

    let mat = json!({
        "aigc_type": "none",
        "audio_fade": null,
        "cartoon_path": "",
        "category_id": "",
        "category_name": "local",
        "check_flag": 63487,
        "crop": {
            "lower_left_x": 0.0, "lower_left_y": 1.0,
            "lower_right_x": 1.0, "lower_right_y": 1.0,
            "upper_left_x": 0.0, "upper_left_y": 0.0,
            "upper_right_x": 1.0, "upper_right_y": 0.0
        },
        "crop_ratio": "free",
        "crop_scale": 1.0,
        "duration": dur,
        "extra_type_option": 0,
        "file_Path": fw,
        "filter_id": "",
        "filter_name": "",
        "has_audio": is_vid,
        "height": height,
        "id": mid,
        "import_time": ts,
        "import_time_ms": ts_ms,
        "item_source": 1,
        "material_name": material_name,
        "md5": "",
        "media_path": fw,
        "metetype": mat_type,
        "path": fw,
        "roughcut_time_range": { "duration": -1, "start": -1 },
        "sharpness_flag": 0,
        "source": "other",
        "stable": {
            "matrix_path": "",
            "stable_level": 0,
            "time_range": { "duration": 0, "start": 0 }
        },
        "team_id": "",
        "type": mat_type,
        "video_algorithm": {
            "algorithms": [],
            "deflicker": null,
            "motion_blur_config": null,
            "noise_reduction": null,
            "path": "",
            "quality_enhance": null,
            "time_range": null
        },
        "width": width
    });

    (mid, mat)
}

/// Create audio material
pub fn make_audio_material(audio_path: &str, dur: u64) -> (String, Value) {
    let mid = uid();
    let fw = forward_slash(audio_path);
    let name = Path::new(audio_path)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    let ts = now_secs();
    let ts_ms = now_millis();

    let mat = json!({
        "app_id": 0,
        "category_id": "",
        "category_name": "local",
        "check_flag": 1,
        "duration": dur,
        "effect_id": "",
        "file_Path": fw,
        "id": mid,
        "import_time": ts,
        "import_time_ms": ts_ms,
        "item_source": 1,
        "loudness": -70.0,
        "md5": "",
        "media_path": fw,
        "metetype": "music",
        "music_id": "",
        "name": name,
        "path": fw,
        "request_id": "",
        "search_id": "",
        "source_platform": 0,
        "team_id": "",
        "text": "",
        "tone_algorithm_result_path": "",
        "type": "extract_music",
        "wave_points": []
    });

    (mid, mat)
}

/// Create video segment (with speed material reference)
pub fn make_video_segment(
    material_id: &str,
    source_dur: u64,
    target_dur: u64,
    start: u64,
    volume: f64,
    speed: f64,
) -> (Value, String, Value) {
    let (speed_id, speed_mat) = make_speed_material(speed);
    let segment = json!({
        "cartoon": false,
        "clip": {
            "alpha": 1.0,
            "flip": { "horizontal": false, "vertical": false },
            "rotation": 0.0,
            "scale": { "x": 1.0, "y": 1.0 },
            "transform": { "x": 0.0, "y": 0.0 }
        },
        "common_keyframes": [],
        "enable_adjust": true,
        "enable_color_correct_adjust": false,
        "enable_color_curves": true,
        "enable_color_match_adjust": false,
        "enable_color_wheels": true,
        "enable_lut": true,
        "enable_smart_color_adjust": false,
        "extra_material_refs": [speed_id],
        "group_id": "",
        "hdr_settings": { "intensity": 1.0, "mode": 1, "nits": 1000 },
        "id": uid(),
        "intensifies_audio": false,
        "is_placeholder": false,
        "is_tone_modify": false,
        "keyframe_refs": [],
        "last_nonzero_volume": volume,
        "material_id": material_id,
        "render_index": 0,
        "responsive_layout": {
            "enable": false,
            "horizontal_pos_layout": 0,
            "size_layout": 0,
            "target_follow": "",
            "vertical_pos_layout": 0
        },
        "reverse": false,
        "source_timerange": { "duration": source_dur, "start": 0 },
        "speed": speed,
        "target_timerange": { "duration": target_dur, "start": start },
        "template_id": "",
        "template_scene": "default",
        "track_attribute": 0,
        "track_render_index": 0,
        "uniform_scale": { "on": true, "value": 1.0 },
        "visible": true,
        "volume": volume
    });
    (segment, speed_id, speed_mat)
}

/// Create audio segment (with speed material reference)
pub fn make_audio_segment(material_id: &str, dur: u64, start: u64, volume: f64) -> (Value, String, Value) {
    let (speed_id, speed_mat) = make_speed_material(1.0);
    let segment = json!({
        "cartoon": false,
        "clip": {
            "alpha": 1.0,
            "flip": { "horizontal": false, "vertical": false },
            "rotation": 0.0,
            "scale": { "x": 1.0, "y": 1.0 },
            "transform": { "x": 0.0, "y": 0.0 }
        },
        "common_keyframes": [],
        "enable_adjust": false,
        "enable_color_correct_adjust": false,
        "enable_color_curves": true,
        "enable_color_match_adjust": false,
        "enable_color_wheels": true,
        "enable_lut": true,
        "enable_smart_color_adjust": false,
        "extra_material_refs": [speed_id],
        "group_id": "",
        "hdr_settings": null,
        "id": uid(),
        "intensifies_audio": false,
        "is_placeholder": false,
        "is_tone_modify": false,
        "keyframe_refs": [],
        "last_nonzero_volume": volume,
        "material_id": material_id,
        "render_index": 0,
        "reverse": false,
        "source_timerange": { "duration": dur, "start": 0 },
        "speed": 1.0,
        "target_timerange": { "duration": dur, "start": start },
        "template_id": "",
        "template_scene": "default",
        "track_attribute": 0,
        "track_render_index": 0,
        "visible": true,
        "volume": volume
    });
    (segment, speed_id, speed_mat)
}

pub fn make_transition(preset: TransitionPreset, duration_us: Option<u64>) -> (String, Value) {
    let id = uid();
    let duration = duration_us.unwrap_or(preset.default_duration_us);

    // Do NOT include "path" field — CapCut Desktop auto-downloads resources when path is absent.
    // Including path: "" causes "Couldn't download" errors.
    // JSON structure matches pyCapCut Transition.export_json() exactly
    // Do NOT add is_ai_transition or source_platform — they cause resolution failures
    let material = json!({
        "category_id": "",
        "category_name": "",
        "duration": duration,
        "effect_id": preset.effect_id,
        "id": id,
        "is_overlap": preset.is_overlap,
        "name": preset.name,
        "platform": "all",
        "resource_id": preset.resource_id,
        "type": "transition"
    });

    (id, material)
}

pub fn make_filter_material(preset: FilterPreset, intensity: f64) -> (String, Value) {
    let id = uid();
    let value = intensity.clamp(0.0, 1.0);

    // Do NOT include "path" field — CapCut auto-downloads when absent
    // JSON structure matches pyCapCut Filter.export_json() exactly
    let material = json!({
        "adjust_params": [],
        "algorithm_artifact_path": "",
        "apply_target_type": 0,
        "bloom_params": null,
        "category_id": "",
        "category_name": "",
        "color_match_info": {
            "source_feature_path": "",
            "target_feature_path": "",
            "target_image_path": ""
        },
        "effect_id": preset.effect_id,
        "enable_skin_tone_correction": false,
        "exclusion_group": [],
        "face_adjust_params": [],
        "formula_id": "",
        "id": id,
        "intensity_key": "",
        "multi_language_current": "",
        "name": preset.name,
        "panel_id": "",
        "platform": "all",
        "resource_id": preset.resource_id,
        "source_platform": 1,
        "sub_type": "none",
        "time_range": null,
        "type": "filter",
        "value": value,
        "version": ""
    });

    (id, material)
}

pub fn make_effect_material(preset: EffectPreset, apply_target_type: u8) -> (String, Value) {
    let id = uid();

    // Do NOT include "path" field — CapCut auto-downloads when absent
    let material = json!({
        "adjust_params": [],
        "apply_target_type": apply_target_type,
        "apply_time_range": null,
        "category_id": "",
        "category_name": "",
        "common_keyframes": [],
        "disable_effect_faces": [],
        "effect_id": preset.effect_id,
        "formula_id": "",
        "id": id,
        "name": preset.name,
        "platform": "all",
        "render_index": 11000,
        "resource_id": preset.resource_id,
        "source_platform": 0,
        "time_range": null,
        "track_render_index": 0,
        "type": "video_effect",
        "value": 1.0,
        "version": ""
    });

    (id, material)
}

pub fn attach_extra_material(segment: &mut Value, material_id: &str) {
    if let Some(extra_refs) = segment.get_mut("extra_material_refs").and_then(Value::as_array_mut) {
        extra_refs.push(json!(material_id));
    }
}

// ────────────────────────────────────────────────────────────────────────────────
// Advanced Material Builders
// ────────────────────────────────────────────────────────────────────────────────

/// Animation entry for a single animation in a segment
#[derive(Clone, serde::Deserialize)]
pub struct AnimationEntry {
    pub name: String,
    pub effect_id: String,
    pub resource_id: String,
    /// "in", "out", "group", or "loop"
    pub anim_type: String,
    pub start: u64,
    pub duration: u64,
}

/// Animation presets for video segments
#[derive(Clone, Copy)]
pub struct AnimationPreset {
    pub key: &'static str,
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
    pub anim_type: &'static str,
    pub default_duration_us: u64,
}

// Video Intro animations — IDs from pyJianYingDraft metadata
const VIDEO_INTRO_PRESETS: [AnimationPreset; 5] = [
    AnimationPreset {
        // 渐显
        key: "fade-in", name: "渐显",
        resource_id: "6798320778182922760", effect_id: "624705",
        anim_type: "in", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 放大
        key: "zoom-in", name: "放大",
        resource_id: "6798332733694153230", effect_id: "624751",
        anim_type: "in", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 向左滑动
        key: "slide-left-in", name: "向左滑动",
        resource_id: "6798332871267324423", effect_id: "624747",
        anim_type: "in", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 向上滑动
        key: "slide-up-in", name: "向上滑动",
        resource_id: "6798333487523828238", effect_id: "624739",
        anim_type: "in", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 动感放大
        key: "blur-in", name: "动感放大",
        resource_id: "6740867832570974733", effect_id: "431662",
        anim_type: "in", default_duration_us: 500_000,
    },
];

// Video Outro animations — IDs from pyJianYingDraft metadata
const VIDEO_OUTRO_PRESETS: [AnimationPreset; 4] = [
    AnimationPreset {
        // 渐隐
        key: "fade-out", name: "渐隐",
        resource_id: "6798320902548230669", effect_id: "624707",
        anim_type: "out", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 放大
        key: "zoom-out", name: "放大",
        resource_id: "6798332801864176142", effect_id: "624749",
        anim_type: "out", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 向左滑动
        key: "slide-left-out", name: "向左滑动",
        resource_id: "6798332972098392584", effect_id: "624745",
        anim_type: "out", default_duration_us: 500_000,
    },
    AnimationPreset {
        // 向上滑动
        key: "slide-up-out", name: "向上滑动",
        resource_id: "6798333612958683656", effect_id: "624737",
        anim_type: "out", default_duration_us: 500_000,
    },
];

// Video Group animations — IDs from pyJianYingDraft metadata
const VIDEO_GROUP_PRESETS: [AnimationPreset; 3] = [
    AnimationPreset {
        // 回弹伸缩
        key: "breathe", name: "回弹伸缩",
        resource_id: "6795425591014199822", effect_id: "530249",
        anim_type: "group", default_duration_us: 0,
    },
    AnimationPreset {
        // 悠悠球
        key: "float", name: "悠悠球",
        resource_id: "6821451358101574152", effect_id: "717346",
        anim_type: "group", default_duration_us: 0,
    },
    AnimationPreset {
        // 左右抖动 (上下抖动 is intro-only, using 旋入晃动 for shake group)
        key: "shake", name: "旋入晃动",
        resource_id: "6789167874511475207", effect_id: "519840",
        anim_type: "group", default_duration_us: 0,
    },
];

pub fn list_animation_presets() -> Vec<PresetInfo> {
    let mut presets = Vec::new();
    for p in VIDEO_INTRO_PRESETS.iter() {
        presets.push(PresetInfo { key: p.key, name: p.name });
    }
    for p in VIDEO_OUTRO_PRESETS.iter() {
        presets.push(PresetInfo { key: p.key, name: p.name });
    }
    for p in VIDEO_GROUP_PRESETS.iter() {
        presets.push(PresetInfo { key: p.key, name: p.name });
    }
    presets
}

pub fn find_animation_preset(key: &str) -> Option<AnimationPreset> {
    VIDEO_INTRO_PRESETS.iter()
        .chain(VIDEO_OUTRO_PRESETS.iter())
        .chain(VIDEO_GROUP_PRESETS.iter())
        .find(|p| p.key == key)
        .copied()
}

/// Build animation material JSON (material_animations entry)
pub fn make_animation_material(animations: Vec<AnimationEntry>) -> (String, Value) {
    let id = uid();
    let anim_values: Vec<Value> = animations.iter().map(|a| {
        // Do NOT include "path" field — CapCut auto-downloads when absent
        json!({
            "anim_adjust_params": null,
            "category_id": "",
            "category_name": "",
            "duration": a.duration,
            "id": a.effect_id,
            "material_type": "video",
            "name": a.name,
            "panel": "video",
            "platform": "all",
            "resource_id": a.resource_id,
            "start": a.start,
            "type": a.anim_type
        })
    }).collect();

    let material = json!({
        "id": id,
        "type": "sticker_animation",
        "multi_language_current": "none",
        "animations": anim_values
    });

    (id, material)
}

/// Build audio fade material JSON
pub fn make_audio_fade(in_duration_us: u64, out_duration_us: u64) -> (String, Value) {
    let id = uid();
    let material = json!({
        "id": id,
        "fade_in_duration": in_duration_us,
        "fade_out_duration": out_duration_us,
        "fade_type": 0,
        "type": "audio_fade"
    });
    (id, material)
}

/// Audio effect preset definition
#[derive(Clone, Copy)]
pub struct AudioEffectPreset {
    pub key: &'static str,
    pub name: &'static str,
    pub resource_id: &'static str,
    pub category_id: &'static str,
    pub category_index: u8,
}

const AUDIO_EFFECT_PRESETS: [AudioEffectPreset; 4] = [
    AudioEffectPreset {
        key: "echo", name: "Echo",
        resource_id: "6727968918503966216",
        category_id: "sound_effect", category_index: 1,
    },
    AudioEffectPreset {
        key: "reverb", name: "Reverb",
        resource_id: "6727968918503966217",
        category_id: "sound_effect", category_index: 1,
    },
    AudioEffectPreset {
        key: "deep-voice", name: "Deep Voice",
        resource_id: "6727969045532424709",
        category_id: "tone", category_index: 2,
    },
    AudioEffectPreset {
        key: "chipmunk", name: "Chipmunk",
        resource_id: "6727969045532424710",
        category_id: "tone", category_index: 2,
    },
];

pub fn list_audio_effect_presets() -> Vec<PresetInfo> {
    AUDIO_EFFECT_PRESETS.iter().map(|p| PresetInfo { key: p.key, name: p.name }).collect()
}

pub fn find_audio_effect_preset(key: &str) -> Option<AudioEffectPreset> {
    AUDIO_EFFECT_PRESETS.iter().find(|p| p.key == key).copied()
}

/// Build audio effect material JSON
pub fn make_audio_effect(preset: AudioEffectPreset) -> (String, Value) {
    let id = uid();
    let material = json!({
        "audio_adjust_params": [],
        "category_id": preset.category_id,
        "category_name": "",
        "id": id,
        "is_ugc": false,
        "name": preset.name,
        "production_path": "",
        "resource_id": preset.resource_id,
        "speaker_id": "",
        "sub_type": preset.category_index,
        "time_range": { "duration": 0, "start": 0 },
        "type": "audio_effect"
    });
    (id, material)
}

/// Build background filling (canvas) material JSON
pub fn make_background_filling(fill_type: &str, blur: f64, color: &str) -> (String, Value) {
    let id = uid();
    let canvas_type = if fill_type == "blur" { "canvas_blur" } else { "canvas_color" };
    let material = json!({
        "id": id,
        "type": canvas_type,
        "blur": blur.clamp(0.0, 1.0),
        "color": color,
        "source_platform": 0
    });
    (id, material)
}

/// Mix mode presets
#[derive(Clone, Copy)]
pub struct MixModePreset {
    pub key: &'static str,
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
}

const MIX_MODE_PRESETS: [MixModePreset; 6] = [
    MixModePreset { key: "multiply", name: "正片叠底", effect_id: "7194244774709753396", resource_id: "7194244774709753396" },
    MixModePreset { key: "screen", name: "滤色", effect_id: "7194244774709753397", resource_id: "7194244774709753397" },
    MixModePreset { key: "overlay", name: "叠加", effect_id: "7194244774709753398", resource_id: "7194244774709753398" },
    MixModePreset { key: "hard-light", name: "强光", effect_id: "7194244774709753399", resource_id: "7194244774709753399" },
    MixModePreset { key: "soft-light", name: "柔光", effect_id: "7194244774709753400", resource_id: "7194244774709753400" },
    MixModePreset { key: "darken", name: "变暗", effect_id: "7194244774709753401", resource_id: "7194244774709753401" },
];

pub fn list_mix_mode_presets() -> Vec<PresetInfo> {
    MIX_MODE_PRESETS.iter().map(|p| PresetInfo { key: p.key, name: p.name }).collect()
}

pub fn find_mix_mode_preset(key: &str) -> Option<MixModePreset> {
    MIX_MODE_PRESETS.iter().find(|p| p.key == key).copied()
}

/// Build mix mode material JSON
pub fn make_mix_mode(preset: MixModePreset) -> (String, Value) {
    let id = uid();
    let material = json!({
        "type": "mix_mode",
        "name": preset.name,
        "effect_id": preset.effect_id,
        "resource_id": preset.resource_id,
        "value": 1.0,
        "apply_target_type": 0,
        "platform": "all",
        "source_platform": 0,
        "category_id": "",
        "category_name": "",
        "sub_type": "none",
        "time_range": null,
        "id": id
    });
    (id, material)
}
