use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::capcut::constants::{detect_projects_root, forward_slash, get_projects_root};
use crate::capcut::{draft_content, draft_meta, materials, root_meta};
use crate::media::{audio, img, video};

const DEFAULT_CANVAS_WIDTH: u32 = 1920;
const DEFAULT_CANVAS_HEIGHT: u32 = 1080;

#[derive(Serialize)]
pub struct DraftSnapshot {
    pub draft_url: String,
    pub draft_id: String,
    pub folder: String,
    pub draft_name: String,
    pub duration_us: u64,
    pub width: u32,
    pub height: u32,
    pub track_summary: BTreeMap<String, usize>,
}

#[derive(Deserialize)]
pub struct DraftRefRequest {
    pub draft_url: String,
}

#[derive(Deserialize)]
pub struct CreateDraftRequest {
    #[serde(default = "default_canvas_width")]
    pub width: u32,
    #[serde(default = "default_canvas_height")]
    pub height: u32,
    #[serde(default)]
    pub draft_name: String,
    #[serde(default)]
    pub draft_folder: String,
}

#[derive(Serialize)]
pub struct AddMediaResult {
    pub draft_url: String,
    pub track_id: String,
    pub material_ids: Vec<String>,
    pub segment_ids: Vec<String>,
    pub duration_us: u64,
}

#[derive(Serialize)]
pub struct AddCaptionsResult {
    pub draft_url: String,
    pub track_id: String,
    pub text_ids: Vec<String>,
    pub segment_ids: Vec<String>,
    pub segment_infos: Vec<SegmentInfo>,
}

#[derive(Serialize)]
pub struct AddMasksResult {
    pub draft_url: String,
    pub masks_added: usize,
    pub affected_segments: Vec<String>,
    pub mask_ids: Vec<String>,
}

#[derive(Serialize)]
pub struct AddKeyframesResult {
    pub draft_url: String,
    pub keyframes_added: usize,
    pub affected_segments: Vec<String>,
}

#[derive(Serialize)]
pub struct StyledTextResult {
    pub text_style: String,
    pub styles: Value,
}

#[derive(Serialize)]
pub struct TimelinesResult {
    pub timelines: Vec<TimelineRange>,
    pub all_timelines: Vec<TimelineRange>,
}

#[derive(Serialize)]
pub struct AudioTimelinesResult {
    pub timelines: Vec<TimelineRange>,
    pub total_duration_us: u64,
}

#[derive(Serialize)]
pub struct RenderStatus {
    pub task_id: String,
    pub draft_url: String,
    pub status: String,
    pub message: String,
}

#[derive(Serialize, Clone)]
pub struct SegmentInfo {
    pub id: String,
    pub start: u64,
    pub end: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct TimelineRange {
    pub start: u64,
    pub end: u64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct VideoClipInput {
    pub video_url: String,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub end: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default = "default_segment_volume")]
    pub volume: f64,
    #[serde(default = "default_segment_speed")]
    pub speed: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AudioClipInput {
    pub audio_url: String,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub end: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default = "default_segment_volume")]
    pub volume: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ImageClipInput {
    pub image_url: String,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub end: u64,
    #[serde(default)]
    pub duration: u64,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
}

#[derive(Deserialize)]
pub struct AddVideosRequest {
    pub draft_url: String,
    pub videos: Vec<VideoClipInput>,
    #[serde(default)]
    pub track_name: String,
    #[serde(default)]
    pub new_track: bool,
}

#[derive(Deserialize)]
pub struct AddAudiosRequest {
    pub draft_url: String,
    pub audios: Vec<AudioClipInput>,
    #[serde(default)]
    pub track_name: String,
    #[serde(default)]
    pub new_track: bool,
}

#[derive(Deserialize)]
pub struct AddImagesRequest {
    pub draft_url: String,
    pub images: Vec<ImageClipInput>,
    #[serde(default)]
    pub track_name: String,
    #[serde(default)]
    pub new_track: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct StickerInput {
    pub sticker_id: String,
    pub start: u64,
    pub end: u64,
    #[serde(default = "default_scale")]
    pub scale: f64,
    #[serde(default)]
    pub transform_x: f64,
    #[serde(default)]
    pub transform_y: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
}

#[derive(Deserialize)]
pub struct AddStickerRequest {
    pub draft_url: String,
    pub stickers: Vec<StickerInput>,
    #[serde(default)]
    pub track_name: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ShadowInfo {
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    #[serde(default = "default_shadow_color")]
    pub color: String,
    #[serde(default = "default_shadow_diffuse")]
    pub diffuse: f64,
    #[serde(default = "default_shadow_distance")]
    pub distance: f64,
    #[serde(default = "default_shadow_angle")]
    pub angle: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct CaptionInput {
    pub start: u64,
    pub end: u64,
    pub text: String,
    #[serde(default)]
    pub keyword: String,
    #[serde(default = "default_keyword_color")]
    pub keyword_color: String,
    #[serde(default)]
    pub keyword_border_color: String,
    #[serde(default)]
    pub keyword_font_size: f64,
    #[serde(default)]
    pub font_size: f64,
    #[serde(default)]
    pub in_animation: String,
    #[serde(default)]
    pub out_animation: String,
    #[serde(default)]
    pub loop_animation: String,
    #[serde(default)]
    pub in_animation_duration: u64,
    #[serde(default)]
    pub out_animation_duration: u64,
    #[serde(default)]
    pub loop_animation_duration: u64,
    #[serde(default)]
    pub text_effect: String,
}

#[derive(Deserialize)]
pub struct AddCaptionsRequest {
    pub draft_url: String,
    pub captions: Vec<CaptionInput>,
    #[serde(default = "default_text_color")]
    pub text_color: String,
    #[serde(default)]
    pub border_color: String,
    #[serde(default = "default_alignment")]
    pub alignment: i64,
    #[serde(default = "default_alpha")]
    pub alpha: f64,
    #[serde(default)]
    pub font: String,
    #[serde(default = "default_font_size")]
    pub font_size: f64,
    #[serde(default)]
    pub letter_spacing: f64,
    #[serde(default)]
    pub line_spacing: f64,
    #[serde(default = "default_scale")]
    pub scale_x: f64,
    #[serde(default = "default_scale")]
    pub scale_y: f64,
    #[serde(default)]
    pub transform_x: f64,
    #[serde(default)]
    pub transform_y: f64,
    #[serde(default)]
    pub style_text: bool,
    #[serde(default)]
    pub underline: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub has_shadow: bool,
    pub shadow_info: Option<ShadowInfo>,
    #[serde(default)]
    pub text_effect: String,
    #[serde(default)]
    pub track_name: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct EffectApplyInput {
    #[serde(default)]
    pub segment_id: String,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub end: u64,
    #[serde(default)]
    pub effect: String,
    #[serde(default)]
    pub effect_id: String,
    #[serde(default)]
    pub resource_id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct FilterApplyInput {
    #[serde(default)]
    pub segment_id: String,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub end: u64,
    #[serde(default)]
    pub filter: String,
    #[serde(default)]
    pub effect_id: String,
    #[serde(default)]
    pub resource_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default = "default_filter_value")]
    pub intensity: f64,
}

#[derive(Deserialize)]
pub struct AddEffectsRequest {
    pub draft_url: String,
    pub effects: Vec<EffectApplyInput>,
    #[serde(default)]
    pub track_name: String,
    #[serde(default)]
    pub new_track: bool,
}

#[derive(Deserialize)]
pub struct AddFiltersRequest {
    pub draft_url: String,
    pub filters: Vec<FilterApplyInput>,
    #[serde(default)]
    pub track_name: String,
    #[serde(default)]
    pub new_track: bool,
}

#[derive(Deserialize)]
pub struct AddMasksRequest {
    pub draft_url: String,
    pub segment_ids: Vec<String>,
    #[serde(default = "default_mask_name")]
    pub name: String,
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default = "default_mask_size_px")]
    pub width: f64,
    #[serde(default = "default_mask_size_px")]
    pub height: f64,
    #[serde(default)]
    pub feather: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default)]
    pub invert: bool,
    #[serde(default)]
    pub round_corner: f64,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct KeyframeInput {
    pub segment_id: String,
    pub property: String,
    pub offset: u64,
    pub value: f64,
}

#[derive(Deserialize)]
pub struct AddKeyframesRequest {
    pub draft_url: String,
    pub keyframes: Vec<KeyframeInput>,
}

#[derive(Deserialize)]
pub struct TextStyleRequest {
    pub text: String,
    pub keyword: String,
    #[serde(default = "default_small_font_size")]
    pub font_size: f64,
    #[serde(default = "default_keyword_color")]
    pub keyword_color: String,
    #[serde(default = "default_font_size")]
    pub keyword_font_size: f64,
}

#[derive(Deserialize)]
pub struct EasyCreateMaterialRequest {
    pub draft_url: String,
    pub audio_url: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub img_url: String,
    #[serde(default)]
    pub video_url: String,
    #[serde(default = "default_text_color")]
    pub text_color: String,
    #[serde(default = "default_font_size")]
    pub font_size: f64,
    #[serde(default)]
    pub text_transform_y: f64,
}

#[derive(Serialize)]
pub struct EasyCreateMaterialResult {
    pub draft_url: String,
    pub added_audio: bool,
    pub added_image: bool,
    pub added_video: bool,
    pub added_text: bool,
}

#[derive(Serialize, Clone, Copy)]
pub struct AnimationInfo {
    pub key: &'static str,
    pub name: &'static str,
    pub effect_id: &'static str,
    pub resource_id: &'static str,
    pub default_duration_us: u64,
    pub material_type: &'static str,
}

#[derive(Serialize, Clone)]
pub struct TextEffectInfo {
    pub id: String,
    pub title: String,
    pub is_vip: bool,
}

#[derive(Deserialize)]
pub struct TextEffectsRequest {
    #[serde(default)]
    pub config_path: String,
}

#[derive(Serialize, Clone)]
pub struct StickerInfo {
    pub sticker_id: String,
    pub title: String,
    pub resource_id: String,
    pub sticker_type: u8,
}

#[derive(Deserialize)]
pub struct SearchStickerRequest {
    #[serde(default)]
    pub keyword: String,
    #[serde(default = "default_search_limit")]
    pub limit: usize,
    #[serde(default)]
    pub config_path: String,
}

#[derive(Deserialize)]
pub struct TimelinesRequest {
    pub duration: u64,
    pub num: usize,
    #[serde(default)]
    pub start: u64,
    #[serde(default)]
    pub kind: u8,
}

#[derive(Deserialize)]
pub struct AudioTimelinesRequest {
    pub audio_urls: Vec<String>,
    #[serde(default)]
    pub start: u64,
}

#[derive(Serialize, Clone)]
pub struct AudioInfo {
    pub audio_url: String,
    pub start: u64,
    pub end: u64,
    pub duration: u64,
    pub volume: f64,
}

#[derive(Deserialize)]
pub struct AudioInfosRequest {
    pub audio_urls: Vec<String>,
    pub timelines: Vec<TimelineRange>,
    #[serde(default = "default_segment_volume")]
    pub volume: f64,
}

#[derive(Serialize, Clone)]
pub struct ImageInfo {
    pub image_url: String,
    pub start: u64,
    pub end: u64,
    pub width: u32,
    pub height: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mask: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub transition: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transition_duration: Option<u64>,
}

#[derive(Deserialize)]
pub struct ImageInfosRequest {
    pub image_urls: Vec<String>,
    pub timelines: Vec<TimelineRange>,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub mask: String,
    #[serde(default)]
    pub transition: String,
    #[serde(default)]
    pub transition_duration: u64,
}

#[derive(Deserialize)]
pub struct CaptionInfosRequest {
    pub texts: Vec<String>,
    pub timelines: Vec<TimelineRange>,
}

#[derive(Deserialize)]
pub struct EffectInfosRequest {
    pub effects: Vec<String>,
    pub timelines: Vec<TimelineRange>,
}

#[derive(Deserialize)]
pub struct FilterInfosRequest {
    pub filters: Vec<String>,
    pub timelines: Vec<TimelineRange>,
    #[serde(default = "default_filter_value")]
    pub intensity: f64,
}

#[derive(Deserialize)]
pub struct KeyframesInfosRequest {
    pub segment_ids: Vec<String>,
    pub properties: Vec<String>,
    pub offsets: Vec<u64>,
    pub values: Vec<f64>,
}

#[derive(Deserialize)]
pub struct VideoInfosRequest {
    pub video_urls: Vec<String>,
    pub timelines: Vec<TimelineRange>,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub mask: String,
    #[serde(default)]
    pub transition: String,
    #[serde(default)]
    pub transition_duration: u64,
    #[serde(default = "default_segment_volume")]
    pub volume: f64,
}

#[derive(Deserialize)]
pub struct AudioDurationRequest {
    pub audio_url: String,
}

#[derive(Serialize)]
pub struct DraftUrlResult {
    pub draft_url: String,
    pub draft_id: String,
    pub folder: String,
}

#[derive(Deserialize)]
pub struct StringListRequest {
    pub input: String,
}

#[derive(Deserialize)]
pub struct StringListToObjectsRequest {
    pub items: Vec<String>,
    pub key: String,
}

#[derive(Deserialize)]
pub struct ObjectsToStringListRequest {
    pub items: Vec<Value>,
    pub key: String,
}

#[derive(Clone, Copy)]
struct MaskPreset {
    name: &'static str,
    effect_id: &'static str,
    resource_id: &'static str,
    resource_type: &'static str,
    aspect_ratio: f64,
}

const MASK_PRESETS: [MaskPreset; 6] = [
    MaskPreset { name: "line", effect_id: "6791652175668843016", resource_id: "636071", resource_type: "line", aspect_ratio: 1.0 },
    MaskPreset { name: "mirror", effect_id: "6791699060140020232", resource_id: "636073", resource_type: "mirror", aspect_ratio: 1.0 },
    MaskPreset { name: "circle", effect_id: "6791700663249146381", resource_id: "636075", resource_type: "circle", aspect_ratio: 1.0 },
    MaskPreset { name: "rectangle", effect_id: "6791700809454195207", resource_id: "636077", resource_type: "rectangle", aspect_ratio: 1.0 },
    MaskPreset { name: "heart", effect_id: "6794051276482023949", resource_id: "636079", resource_type: "geometric_shape", aspect_ratio: 1.115 },
    MaskPreset { name: "star", effect_id: "6794051169434997255", resource_id: "636081", resource_type: "geometric_shape", aspect_ratio: 1.05 },
];

const TEXT_ANIMATIONS: [AnimationInfo; 6] = [
    AnimationInfo { key: "fade-in", name: "Fade in", effect_id: "text_fade_in", resource_id: "text_fade_in", default_duration_us: 400_000, material_type: "sticker" },
    AnimationInfo { key: "pop-in", name: "Pop in", effect_id: "text_pop_in", resource_id: "text_pop_in", default_duration_us: 450_000, material_type: "sticker" },
    AnimationInfo { key: "slide-up", name: "Slide up", effect_id: "text_slide_up", resource_id: "text_slide_up", default_duration_us: 500_000, material_type: "sticker" },
    AnimationInfo { key: "fade-out", name: "Fade out", effect_id: "text_fade_out", resource_id: "text_fade_out", default_duration_us: 350_000, material_type: "sticker" },
    AnimationInfo { key: "zoom-out", name: "Zoom out", effect_id: "text_zoom_out", resource_id: "text_zoom_out", default_duration_us: 350_000, material_type: "sticker" },
    AnimationInfo { key: "pulse-loop", name: "Pulse loop", effect_id: "text_pulse_loop", resource_id: "text_pulse_loop", default_duration_us: 800_000, material_type: "sticker" },
];

const IMAGE_ANIMATIONS: [AnimationInfo; 4] = [
    AnimationInfo { key: "ken-burns-in", name: "Ken Burns in", effect_id: "image_ken_burns_in", resource_id: "image_ken_burns_in", default_duration_us: 900_000, material_type: "video" },
    AnimationInfo { key: "ken-burns-out", name: "Ken Burns out", effect_id: "image_ken_burns_out", resource_id: "image_ken_burns_out", default_duration_us: 900_000, material_type: "video" },
    AnimationInfo { key: "float-left", name: "Float left", effect_id: "image_float_left", resource_id: "image_float_left", default_duration_us: 900_000, material_type: "video" },
    AnimationInfo { key: "float-right", name: "Float right", effect_id: "image_float_right", resource_id: "image_float_right", default_duration_us: 900_000, material_type: "video" },
];

const FALLBACK_TEXT_EFFECTS: [(&str, &str); 6] = [
    ("7539407429763796249", "Hoa chu do vang"),
    ("7351316503771368713", "Hoa chu den do"),
    ("7403923146862087424", "Hoa chu xanh trang"),
    ("7527336771223407934", "Hoa chu co ban"),
    ("7506878563723840783", "Hoa chu vang cam"),
    ("7351314020114124068", "Hoa chu showbiz"),
];

const FALLBACK_STICKERS: [(&str, &str); 8] = [
    ("7326810673609018675", "Sticker tim"),
    ("7128787497496120613", "Sticker dream"),
    ("7075169384330726663", "Sticker wow"),
    ("7141375321454021922", "Sticker sparkle"),
    ("7002854862090210590", "Sticker star"),
    ("6989061706173500703", "Sticker cloud"),
    ("6972844711287524621", "Sticker glow"),
    ("7243670138606718265", "Sticker retro"),
];

struct DraftState {
    folder: PathBuf,
    content: Value,
    meta: Value,
}

fn default_canvas_width() -> u32 { DEFAULT_CANVAS_WIDTH }
fn default_canvas_height() -> u32 { DEFAULT_CANVAS_HEIGHT }
fn default_segment_volume() -> f64 { 1.0 }
fn default_segment_speed() -> f64 { 1.0 }
fn default_scale() -> f64 { 1.0 }
fn default_alpha() -> f64 { 1.0 }
fn default_alignment() -> i64 { 1 }
fn default_font_size() -> f64 { 15.0 }
fn default_small_font_size() -> f64 { 12.0 }
fn default_text_color() -> String { "#ffffff".to_string() }
fn default_keyword_color() -> String { "#ff7100".to_string() }
fn default_shadow_color() -> String { "#000000".to_string() }
fn default_shadow_diffuse() -> f64 { 15.0 }
fn default_shadow_distance() -> f64 { 5.0 }
fn default_shadow_angle() -> f64 { -45.0 }
fn default_mask_name() -> String { "line".to_string() }
fn default_mask_size_px() -> f64 { 512.0 }
fn default_filter_value() -> f64 { 1.0 }
fn default_search_limit() -> usize { 50 }

fn uid() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn sanitize_name(name: &str, fallback: &str) -> String {
    let trimmed = name.trim();
    if trimmed.is_empty() { fallback.to_string() } else { trimmed.to_string() }
}

fn make_local_draft_url(folder: &Path, draft_id: &str) -> String {
    format!("capcutsync://draft?draft_id={draft_id}&folder={}", forward_slash(&folder.to_string_lossy()))
}

fn parse_query_param(input: &str, key: &str) -> Option<String> {
    let query = input.split_once('?')?.1;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            return Some(v.to_string());
        }
    }
    None
}

fn ensure_draft_store(folder_hint: &str) -> Result<PathBuf, String> {
    if !folder_hint.trim().is_empty() {
        let path = PathBuf::from(folder_hint);
        if path.file_name().and_then(|value| value.to_str()) == Some("com.lveditor.draft") {
            fs::create_dir_all(&path).map_err(|error| format!("Khong tao duoc draft root: {error}"))?;
            return Ok(path);
        }
        let draft_root = path.join("com.lveditor.draft");
        fs::create_dir_all(&draft_root).map_err(|error| format!("Khong tao duoc draft root: {error}"))?;
        return Ok(draft_root);
    }

    if let Some(detected) = detect_projects_root() {
        let path = PathBuf::from(&detected);
        if path.file_name().and_then(|value| value.to_str()) == Some("com.lveditor.draft") {
            fs::create_dir_all(&path).map_err(|error| format!("Khong tao duoc draft root: {error}"))?;
            return Ok(path);
        }
        let draft_root = path.join("com.lveditor.draft");
        fs::create_dir_all(&draft_root).map_err(|error| format!("Khong tao duoc draft root: {error}"))?;
        return Ok(draft_root);
    }

    Err("Khong tim thay thu muc Projects cua CapCut".to_string())
}

fn find_draft_folder_by_id(draft_id: &str) -> Option<PathBuf> {
    let detected = detect_projects_root()?;
    let detected_path = PathBuf::from(&detected);
    let draft_root = if detected_path.file_name().and_then(|value| value.to_str()) == Some("com.lveditor.draft") {
        detected_path
    } else {
        detected_path.join("com.lveditor.draft")
    };

    let projects_root = get_projects_root(&draft_root.to_string_lossy());
    let (root, list_key, _) = root_meta::read_root_meta(&projects_root);
    if let Some(entries) = root.get(&list_key).and_then(Value::as_array) {
        for entry in entries {
            if entry.get("draft_id").and_then(Value::as_str) == Some(draft_id) {
                if let Some(folder) = entry.get("draft_fold_path").and_then(Value::as_str) {
                    let path = PathBuf::from(folder);
                    if path.is_dir() {
                        return Some(path);
                    }
                }
            }
        }
    }

    let entries = fs::read_dir(&draft_root).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let meta_path = path.join("draft_meta_info.json");
        let meta: Value = fs::read_to_string(&meta_path).ok().and_then(|content| serde_json::from_str(&content).ok())?;
        if meta.get("draft_id").and_then(Value::as_str) == Some(draft_id) {
            return Some(path);
        }
    }

    None
}

fn resolve_draft_folder(input: &str) -> Result<PathBuf, String> {
    let raw = input.trim();
    if raw.is_empty() {
        return Err("Thieu draft_url".to_string());
    }

    let direct = PathBuf::from(raw);
    if direct.is_dir() {
        return Ok(direct);
    }
    if direct.is_file() {
        return direct.parent().map(Path::to_path_buf).ok_or_else(|| "Khong suy ra duoc draft folder".to_string());
    }

    if let Some(folder) = parse_query_param(raw, "folder") {
        let path = PathBuf::from(folder);
        if path.is_dir() {
            return Ok(path);
        }
    }

    if let Some(draft_id) = parse_query_param(raw, "draft_id") {
        if let Some(folder) = find_draft_folder_by_id(&draft_id) {
            return Ok(folder);
        }
    }

    Err("Khong tim thay draft local".to_string())
}

fn load_draft_state(input: &str) -> Result<DraftState, String> {
    let folder = resolve_draft_folder(input)?;
    let content_path = folder.join("draft_content.json");
    let info_path = folder.join("draft_info.json");
    let meta_path = folder.join("draft_meta_info.json");

    let raw = if content_path.exists() {
        fs::read_to_string(&content_path).map_err(|error| format!("Khong doc duoc draft_content.json: {error}"))?
    } else if info_path.exists() {
        fs::read_to_string(&info_path).map_err(|error| format!("Khong doc duoc draft_info.json: {error}"))?
    } else {
        return Err("Draft khong co draft_content.json".to_string());
    };

    let mut content: Value = serde_json::from_str(&raw).map_err(|error| format!("Draft json loi: {error}"))?;
    ensure_content_shape(&mut content)?;

    let draft_id = content.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let draft_name = content.get("name").and_then(Value::as_str).unwrap_or("AutoCapCut").to_string();

    let meta = if meta_path.exists() {
        let meta_raw = fs::read_to_string(&meta_path).map_err(|error| format!("Khong doc duoc draft_meta_info.json: {error}"))?;
        serde_json::from_str(&meta_raw).unwrap_or_else(|_| {
            draft_meta::build(
                &draft_id,
                &draft_name,
                compute_draft_duration(&content),
                &forward_slash(&folder.to_string_lossy()),
                &forward_slash(&folder.parent().unwrap_or(&folder).to_string_lossy()),
            )
        })
    } else {
        draft_meta::build(
            &draft_id,
            &draft_name,
            compute_draft_duration(&content),
            &forward_slash(&folder.to_string_lossy()),
            &forward_slash(&folder.parent().unwrap_or(&folder).to_string_lossy()),
        )
    };

    Ok(DraftState { folder, content, meta })
}

fn save_draft_state(state: &mut DraftState) -> Result<DraftSnapshot, String> {
    ensure_content_shape(&mut state.content)?;
    let duration = compute_draft_duration(&state.content);
    state.content["duration"] = json!(duration);
    state.content["update_time"] = json!(now_ms());

    let draft_id = state.content.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let draft_name = state.content.get("name").and_then(Value::as_str).unwrap_or("AutoCapCut").to_string();
    let draft_root = state.folder.parent().map(|value| forward_slash(&value.to_string_lossy())).unwrap_or_else(|| forward_slash(&state.folder.to_string_lossy()));

    state.meta = draft_meta::build(
        &draft_id,
        &draft_name,
        duration,
        &forward_slash(&state.folder.to_string_lossy()),
        &draft_root,
    );

    let content_str = serde_json::to_string_pretty(&state.content).map_err(|error| format!("Khong serialize duoc draft content: {error}"))?;
    let meta_str = serde_json::to_string_pretty(&state.meta).map_err(|error| format!("Khong serialize duoc draft meta: {error}"))?;

    fs::write(state.folder.join("draft_content.json"), &content_str).map_err(|error| format!("Khong ghi duoc draft_content.json: {error}"))?;
    fs::write(state.folder.join("draft_info.json"), &content_str).map_err(|error| format!("Khong ghi duoc draft_info.json: {error}"))?;
    fs::write(state.folder.join("draft_meta_info.json"), &meta_str).map_err(|error| format!("Khong ghi duoc draft_meta_info.json: {error}"))?;

    let projects_root = get_projects_root(&draft_root);
    let _ = root_meta::insert_entry(&projects_root, &state.meta);
    snapshot_from_state(state)
}

fn snapshot_from_state(state: &DraftState) -> Result<DraftSnapshot, String> {
    let draft_id = state.content.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
    let draft_name = state.content.get("name").and_then(Value::as_str).unwrap_or("AutoCapCut").to_string();
    let width = state.content.get("canvas_config").and_then(|value| value.get("width")).and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_WIDTH as u64) as u32;
    let height = state.content.get("canvas_config").and_then(|value| value.get("height")).and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_HEIGHT as u64) as u32;

    Ok(DraftSnapshot {
        draft_url: make_local_draft_url(&state.folder, &draft_id),
        draft_id,
        folder: forward_slash(&state.folder.to_string_lossy()),
        draft_name,
        duration_us: compute_draft_duration(&state.content),
        width,
        height,
        track_summary: summarize_tracks(&state.content),
    })
}

fn ensure_content_shape(content: &mut Value) -> Result<(), String> {
    if !content.is_object() {
        return Err("Draft content khong hop le".to_string());
    }
    if content.get("materials").is_none() {
        content["materials"] = json!({});
    }
    if content.get("tracks").is_none() {
        content["tracks"] = json!([]);
    }
    if content.get("keyframe_graph_list").is_none() {
        content["keyframe_graph_list"] = json!([]);
    }
    if content.get("keyframes").is_none() {
        content["keyframes"] = json!({
            "adjusts": [],
            "audios": [],
            "effects": [],
            "filters": [],
            "handwrites": [],
            "stickers": [],
            "texts": [],
            "videos": []
        });
    }

    for key in [
        "audios",
        "effects",
        "huazi",
        "masks",
        "material_animations",
        "placeholder_infos",
        "stickers",
        "texts",
        "transitions",
        "video_effects",
        "videos",
    ] {
        let _ = ensure_material_array(content, key)?;
    }
    Ok(())
}

fn ensure_material_array<'a>(content: &'a mut Value, key: &str) -> Result<&'a mut Vec<Value>, String> {
    let obj = content.as_object_mut().ok_or_else(|| "Draft content object loi".to_string())?;
    let materials = obj.entry("materials").or_insert_with(|| json!({}));
    let materials_obj = materials.as_object_mut().ok_or_else(|| "Draft materials object loi".to_string())?;
    let entry = materials_obj.entry(key.to_string()).or_insert_with(|| json!([]));
    entry.as_array_mut().ok_or_else(|| format!("Draft materials.{key} khong phai array"))
}

fn ensure_tracks_mut(content: &mut Value) -> Result<&mut Vec<Value>, String> {
    content.get_mut("tracks").and_then(Value::as_array_mut).ok_or_else(|| "Draft tracks loi".to_string())
}

fn make_track(track_type: &str, name: &str) -> Value {
    json!({
        "attribute": 0,
        "flag": 0,
        "id": uid(),
        "is_default_name": name.is_empty(),
        "name": name,
        "segments": [],
        "type": track_type
    })
}

fn find_track_index(content: &Value, track_type: &str, track_name: Option<&str>) -> Option<usize> {
    let tracks = content.get("tracks")?.as_array()?;
    if let Some(name) = track_name {
        if !name.is_empty() {
            return tracks.iter().position(|track| {
                track.get("type").and_then(Value::as_str) == Some(track_type)
                    && track.get("name").and_then(Value::as_str) == Some(name)
            });
        }
    }
    tracks.iter().position(|track| track.get("type").and_then(Value::as_str) == Some(track_type))
}

fn ensure_track_index(content: &mut Value, track_type: &str, track_name: &str, create_new: bool) -> Result<usize, String> {
    if !create_new {
        if let Some(index) = find_track_index(content, track_type, Some(track_name)) {
            return Ok(index);
        }
    }
    let name = if track_name.trim().is_empty() {
        format!("{track_type}_track_{}", uid())
    } else {
        track_name.to_string()
    };
    let tracks = ensure_tracks_mut(content)?;
    tracks.push(make_track(track_type, &name));
    Ok(tracks.len() - 1)
}

fn track_id(content: &Value, index: usize) -> Result<String, String> {
    content
        .get("tracks")
        .and_then(Value::as_array)
        .and_then(|tracks| tracks.get(index))
        .and_then(|track| track.get("id"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
        .ok_or_else(|| "Khong tim thay track id".to_string())
}

fn track_segments_mut(content: &mut Value, index: usize) -> Result<&mut Vec<Value>, String> {
    let track = ensure_tracks_mut(content)?.get_mut(index).ok_or_else(|| "Khong tim thay track".to_string())?;
    let obj = track.as_object_mut().ok_or_else(|| "Track object loi".to_string())?;
    let entry = obj.entry("segments").or_insert_with(|| json!([]));
    entry.as_array_mut().ok_or_else(|| "Track segments loi".to_string())
}

fn compute_draft_duration(content: &Value) -> u64 {
    let mut end_max = 0;
    if let Some(tracks) = content.get("tracks").and_then(Value::as_array) {
        for track in tracks {
            if let Some(segments) = track.get("segments").and_then(Value::as_array) {
                for segment in segments {
                    let start = segment.get("target_timerange").and_then(|value| value.get("start")).and_then(Value::as_u64).unwrap_or(0);
                    let duration = segment.get("target_timerange").and_then(|value| value.get("duration")).and_then(Value::as_u64).unwrap_or(0);
                    end_max = end_max.max(start.saturating_add(duration));
                }
            }
        }
    }
    end_max
}

fn summarize_tracks(content: &Value) -> BTreeMap<String, usize> {
    let mut summary = BTreeMap::new();
    if let Some(tracks) = content.get("tracks").and_then(Value::as_array) {
        for track in tracks {
            let track_type = track.get("type").and_then(Value::as_str).unwrap_or("unknown").to_string();
            *summary.entry(track_type).or_insert(0) += 1;
        }
    }
    summary
}

fn find_segment_path(content: &Value, segment_id: &str) -> Option<(usize, usize)> {
    let tracks = content.get("tracks")?.as_array()?;
    for (track_index, track) in tracks.iter().enumerate() {
        let segments = track.get("segments")?.as_array()?;
        for (segment_index, segment) in segments.iter().enumerate() {
            if segment.get("id").and_then(Value::as_str) == Some(segment_id) {
                return Some((track_index, segment_index));
            }
        }
    }
    None
}

fn track_type_at(content: &Value, index: usize) -> Option<String> {
    content
        .get("tracks")
        .and_then(Value::as_array)
        .and_then(|tracks| tracks.get(index))
        .and_then(|track| track.get("type"))
        .and_then(Value::as_str)
        .map(ToString::to_string)
}

fn segment_mut(content: &mut Value, track_index: usize, segment_index: usize) -> Result<&mut Value, String> {
    track_segments_mut(content, track_index)?.get_mut(segment_index).ok_or_else(|| "Khong tim thay segment".to_string())
}

fn segment_duration(segment: &Value) -> u64 {
    segment.get("target_timerange").and_then(|value| value.get("duration")).and_then(Value::as_u64).unwrap_or(0)
}

fn ensure_extra_material_refs(segment: &mut Value) -> Result<&mut Vec<Value>, String> {
    let obj = segment.as_object_mut().ok_or_else(|| "Segment object loi".to_string())?;
    let entry = obj.entry("extra_material_refs").or_insert_with(|| json!([]));
    entry.as_array_mut().ok_or_else(|| "extra_material_refs loi".to_string())
}

fn append_extra_material_ref(segment: &mut Value, material_id: &str) -> Result<(), String> {
    ensure_extra_material_refs(segment)?.push(json!(material_id));
    Ok(())
}

fn material_size(content: &Value, material_id: &str) -> (u32, u32) {
    if let Some(videos) = content.get("materials").and_then(|value| value.get("videos")).and_then(Value::as_array) {
        for item in videos {
            if item.get("id").and_then(Value::as_str) == Some(material_id) {
                let width = item.get("width").and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_WIDTH as u64) as u32;
                let height = item.get("height").and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_HEIGHT as u64) as u32;
                return (width, height);
            }
        }
    }
    (DEFAULT_CANVAS_WIDTH, DEFAULT_CANVAS_HEIGHT)
}

fn canvas_size(content: &Value) -> (u32, u32) {
    let width = content.get("canvas_config").and_then(|value| value.get("width")).and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_WIDTH as u64) as u32;
    let height = content.get("canvas_config").and_then(|value| value.get("height")).and_then(Value::as_u64).unwrap_or(DEFAULT_CANVAS_HEIGHT as u64) as u32;
    (width, height)
}

fn make_media_base_segment(material_id: &str, target_range: TimelineRange) -> Value {
    json!({
        "enable_adjust": true,
        "enable_color_correct_adjust": false,
        "enable_color_curves": true,
        "enable_color_match_adjust": false,
        "enable_color_wheels": true,
        "enable_lut": true,
        "enable_smart_color_adjust": false,
        "last_nonzero_volume": 1.0,
        "reverse": false,
        "track_attribute": 0,
        "track_render_index": 0,
        "visible": true,
        "id": uid(),
        "material_id": material_id,
        "target_timerange": {
            "start": target_range.start,
            "duration": target_range.end.saturating_sub(target_range.start)
        },
        "common_keyframes": [],
        "keyframe_refs": []
    })
}

fn make_visual_segment(material_id: &str, target_range: TimelineRange, clip: Value, extra_material_refs: Vec<String>) -> Value {
    let mut segment = make_media_base_segment(material_id, target_range);
    segment["source_timerange"] = Value::Null;
    segment["speed"] = json!(1.0);
    segment["volume"] = json!(1.0);
    segment["is_tone_modify"] = json!(false);
    segment["clip"] = clip;
    segment["uniform_scale"] = json!({ "on": true, "value": 1.0 });
    segment["extra_material_refs"] = json!(extra_material_refs);
    segment
}

fn make_effect_or_filter_segment(material_id: &str, target_range: TimelineRange, render_index: u64) -> Value {
    let mut segment = make_media_base_segment(material_id, target_range);
    segment["track_render_index"] = json!(render_index);
    segment["render_index"] = json!(render_index);
    segment
}

fn make_clip_settings(scale_x: f64, scale_y: f64, x: f64, y: f64, rotation: f64, alpha: f64) -> Value {
    json!({
        "alpha": clamp(alpha, 0.0, 1.0),
        "flip": { "horizontal": false, "vertical": false },
        "rotation": rotation,
        "scale": {
            "x": clamp(scale_x, 0.05, 20.0),
            "y": clamp(scale_y, 0.05, 20.0)
        },
        "transform": { "x": x, "y": y }
    })
}

fn hex_to_rgb(color: &str, fallback: [f64; 3]) -> [f64; 3] {
    let hex = color.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return fallback;
    }
    match (
        u8::from_str_radix(&hex[0..2], 16).ok(),
        u8::from_str_radix(&hex[2..4], 16).ok(),
        u8::from_str_radix(&hex[4..6], 16).ok(),
    ) {
        (Some(r), Some(g), Some(b)) => [r as f64 / 255.0, g as f64 / 255.0, b as f64 / 255.0],
        _ => fallback,
    }
}

fn text_code_units_len(text: &str) -> usize {
    text.encode_utf16().count() * 2
}

fn build_text_style_segments(text: &str, keyword: &str, font_size: f64, keyword_color: &str, keyword_font_size: f64) -> Vec<Value> {
    let mut styles = vec![json!({
        "fill": {
            "alpha": 1.0,
            "content": {
                "render_type": "solid",
                "solid": { "alpha": 1.0, "color": [1.0, 1.0, 1.0] }
            }
        },
        "range": [0, text_code_units_len(text)],
        "size": font_size,
        "font": { "id": "", "path": "" }
    })];

    let keywords: Vec<&str> = keyword.split('|').map(str::trim).filter(|value| !value.is_empty()).collect();
    if keywords.is_empty() {
        return styles;
    }

    let highlight = hex_to_rgb(keyword_color, [1.0, 0.443, 0.0]);
    for token in keywords {
        let mut offset = 0usize;
        while let Some(index) = text[offset..].find(token) {
            let start = offset + index;
            let end = start + token.len();
            styles.push(json!({
                "fill": { "content": { "solid": { "color": [highlight[0], highlight[1], highlight[2]] } } },
                "range": [start, end],
                "size": keyword_font_size,
                "useLetterColor": true,
                "font": { "id": "", "path": "" }
            }));
            offset = end;
        }
    }
    styles
}

fn resolve_text_effect(identifier: &str) -> Option<TextEffectInfo> {
    let trimmed = identifier.trim();
    if trimmed.is_empty() {
        return None;
    }
    for (id, title) in FALLBACK_TEXT_EFFECTS {
        if trimmed.eq_ignore_ascii_case(id) || trimmed.eq_ignore_ascii_case(title) {
            return Some(TextEffectInfo { id: id.to_string(), title: title.to_string(), is_vip: true });
        }
    }
    Some(TextEffectInfo { id: trimmed.to_string(), title: trimmed.to_string(), is_vip: false })
}

fn build_text_effect_material(effect: &TextEffectInfo) -> Value {
    json!({
        "apply_target_type": 0,
        "effect_id": effect.id,
        "id": uid(),
        "resource_id": effect.id,
        "type": "text_effect",
        "source_platform": 1,
        "value": 1.0,
        "name": effect.title
    })
}

fn lookup_animation(name: &str, list: &[AnimationInfo]) -> Option<AnimationInfo> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    list.iter().copied().find(|item| item.key.eq_ignore_ascii_case(trimmed) || item.name.eq_ignore_ascii_case(trimmed))
}

fn build_animation_material(
    in_animation: Option<(AnimationInfo, u64)>,
    out_animation: Option<(AnimationInfo, u64)>,
    loop_animation: Option<(AnimationInfo, u64)>,
    total_duration: u64,
) -> Option<(String, Value)> {
    let mut animations = Vec::new();
    if let Some((info, duration)) = in_animation {
        animations.push(json!({
            "anim_adjust_params": Value::Null,
            "platform": "all",
            "panel": "",
            "material_type": info.material_type,
            "name": info.name,
            "id": info.effect_id,
            "type": "in",
            "resource_id": info.resource_id,
            "start": 0,
            "duration": duration.min(total_duration)
        }));
    }
    if let Some((info, duration)) = out_animation {
        animations.push(json!({
            "anim_adjust_params": Value::Null,
            "platform": "all",
            "panel": "",
            "material_type": info.material_type,
            "name": info.name,
            "id": info.effect_id,
            "type": "out",
            "resource_id": info.resource_id,
            "start": total_duration.saturating_sub(duration.min(total_duration)),
            "duration": duration.min(total_duration)
        }));
    }
    if let Some((info, duration)) = loop_animation {
        animations.push(json!({
            "anim_adjust_params": Value::Null,
            "platform": "all",
            "panel": "",
            "material_type": info.material_type,
            "name": info.name,
            "id": info.effect_id,
            "type": "loop",
            "resource_id": info.resource_id,
            "start": 0,
            "duration": duration.min(total_duration)
        }));
    }
    if animations.is_empty() {
        return None;
    }
    let material_id = uid();
    Some((material_id.clone(), json!({
        "id": material_id,
        "type": "sticker_animation",
        "multi_language_current": "none",
        "animations": animations
    })))
}

fn build_text_material(request: &AddCaptionsRequest, caption: &CaptionInput) -> (String, Value, Vec<Value>, Vec<String>) {
    let material_id = uid();
    let mut styles = build_text_style_segments(
        &caption.text,
        &caption.keyword,
        if caption.font_size > 0.0 { caption.font_size } else { request.font_size },
        &caption.keyword_color,
        if caption.keyword_font_size > 0.0 {
            caption.keyword_font_size
        } else if caption.font_size > 0.0 {
            caption.font_size
        } else {
            request.font_size
        },
    );
    let color = hex_to_rgb(&request.text_color, [1.0, 1.0, 1.0]);
    if let Some(style) = styles.get_mut(0) {
        style["fill"]["content"]["solid"]["color"] = json!([color[0], color[1], color[2]]);
        style["bold"] = json!(request.bold);
        style["italic"] = json!(request.italic);
        style["underline"] = json!(request.underline);
    }

    let mut content_json = json!({
        "styles": styles,
        "text": caption.text
    });
    if !request.font.trim().is_empty() {
        content_json["styles"][0]["font"] = json!({ "id": "", "path": request.font });
    }

    let mut extra_materials = Vec::new();
    let mut extra_refs = Vec::new();

    let text_effect_id = if !caption.text_effect.trim().is_empty() {
        caption.text_effect.as_str()
    } else {
        request.text_effect.as_str()
    };
    if let Some(effect) = resolve_text_effect(text_effect_id) {
        let effect_material = build_text_effect_material(&effect);
        extra_refs.push(effect_material.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        content_json["styles"][0]["effectStyle"] = json!({ "id": effect.id, "path": "C:" });
        extra_materials.push(effect_material);
    }

    if request.has_shadow {
        let shadow = request.shadow_info.clone().unwrap_or(ShadowInfo {
            alpha: default_alpha(),
            color: default_shadow_color(),
            diffuse: default_shadow_diffuse(),
            distance: default_shadow_distance(),
            angle: default_shadow_angle(),
        });
        let color = hex_to_rgb(&shadow.color, [0.0, 0.0, 0.0]);
        content_json["styles"][0]["shadows"] = json!([{
            "diffuse": shadow.diffuse / 100.0 / 6.0,
            "alpha": clamp(shadow.alpha, 0.0, 1.0),
            "distance": shadow.distance,
            "content": { "solid": { "color": [color[0], color[1], color[2]] } },
            "angle": shadow.angle
        }]);
    }

    if !request.border_color.trim().is_empty() {
        let color = hex_to_rgb(&request.border_color, [0.0, 0.0, 0.0]);
        content_json["styles"][0]["strokes"] = json!([{
            "content": { "solid": { "alpha": 1.0, "color": [color[0], color[1], color[2]] } },
            "width": 0.08
        }]);
    }

    let duration = caption.end.saturating_sub(caption.start);
    let in_animation = lookup_animation(&caption.in_animation, &TEXT_ANIMATIONS)
        .map(|info| (info, if caption.in_animation_duration > 0 { caption.in_animation_duration } else { info.default_duration_us }));
    let out_animation = lookup_animation(&caption.out_animation, &TEXT_ANIMATIONS)
        .map(|info| (info, if caption.out_animation_duration > 0 { caption.out_animation_duration } else { info.default_duration_us }));
    let loop_animation = lookup_animation(&caption.loop_animation, &TEXT_ANIMATIONS)
        .map(|info| (info, if caption.loop_animation_duration > 0 { caption.loop_animation_duration } else { info.default_duration_us }));
    if let Some((animation_id, animation_material)) = build_animation_material(in_animation, out_animation, loop_animation, duration) {
        extra_refs.push(animation_id);
        extra_materials.push(animation_material);
    }

    let text_material = json!({
        "id": material_id,
        "content": serde_json::to_string(&content_json).unwrap_or_else(|_| "{\"text\":\"\"}".to_string()),
        "typesetting": 0,
        "alignment": request.alignment,
        "letter_spacing": request.letter_spacing * 0.05,
        "line_spacing": 0.02 + request.line_spacing * 0.05,
        "line_feed": 1,
        "line_max_width": 0.82,
        "force_apply_line_max_width": false,
        "check_flag": 7,
        "type": if request.style_text { "subtitle" } else { "text" },
        "global_alpha": clamp(request.alpha, 0.0, 1.0)
    });

    (material_id, text_material, extra_materials, extra_refs)
}

fn build_text_segment(material_id: &str, caption: &CaptionInput, request: &AddCaptionsRequest, extra_refs: Vec<String>) -> Value {
    let clip = make_clip_settings(request.scale_x, request.scale_y, request.transform_x, request.transform_y, 0.0, request.alpha);
    make_visual_segment(material_id, TimelineRange { start: caption.start, end: caption.end }, clip, extra_refs)
}

fn build_sticker_material(sticker_id: &str) -> (String, Value) {
    let material_id = uid();
    (
        material_id.clone(),
        json!({
            "id": material_id,
            "resource_id": sticker_id,
            "sticker_id": sticker_id,
            "source_platform": 1,
            "type": "sticker"
        }),
    )
}

fn build_sticker_segment(sticker: &StickerInput, material_id: &str, canvas_width: u32, canvas_height: u32) -> Value {
    let clip = make_clip_settings(
        sticker.scale,
        sticker.scale,
        if canvas_width > 0 { sticker.transform_x / (canvas_width as f64 / 2.0) } else { 0.0 },
        if canvas_height > 0 { sticker.transform_y / (canvas_height as f64 / 2.0) } else { 0.0 },
        sticker.rotation,
        sticker.alpha,
    );
    make_visual_segment(material_id, TimelineRange { start: sticker.start, end: sticker.end }, clip, Vec::new())
}

fn parse_mask_preset(name: &str) -> Option<MaskPreset> {
    let trimmed = name.trim().to_lowercase();
    if trimmed.is_empty() {
        return Some(MASK_PRESETS[0]);
    }
    MASK_PRESETS.iter().copied().find(|preset| {
        preset.name.eq_ignore_ascii_case(&trimmed)
            || match trimmed.as_str() {
                "linear" => preset.name == "line",
                "mirror" => preset.name == "mirror",
                "circle" => preset.name == "circle",
                "rectangle" => preset.name == "rectangle",
                "heart" => preset.name == "heart",
                "star" => preset.name == "star",
                _ => false,
            }
    })
}

fn build_mask_material(
    preset: MaskPreset,
    media_width: u32,
    media_height: u32,
    x: f64,
    y: f64,
    width_px: f64,
    height_px: f64,
    feather: f64,
    rotation: f64,
    invert: bool,
    round_corner: f64,
) -> Value {
    let media_width = media_width.max(1) as f64;
    let media_height = media_height.max(1) as f64;
    let size = clamp(height_px / media_height, 0.01, 4.0);
    let rect_width = clamp(width_px / media_width, 0.01, 4.0);
    let width = if preset.name == "rectangle" {
        rect_width
    } else {
        clamp(size * media_height * preset.aspect_ratio / media_width, 0.01, 4.0)
    };

    json!({
        "config": {
            "aspectRatio": preset.aspect_ratio,
            "centerX": if media_width > 0.0 { x / (media_width / 2.0) } else { 0.0 },
            "centerY": if media_height > 0.0 { y / (media_height / 2.0) } else { 0.0 },
            "feather": clamp(feather / 100.0, 0.0, 1.0),
            "height": size,
            "invert": invert,
            "rotation": rotation,
            "roundCorner": clamp(round_corner / 100.0, 0.0, 1.0),
            "width": width
        },
        "id": uid(),
        "name": preset.name,
        "platform": "all",
        "position_info": "",
        "resource_type": preset.resource_type,
        "resource_id": preset.resource_id,
        "effect_id": preset.effect_id,
        "type": "mask"
    })
}

fn append_manifest_keyframe(content: &mut Value, bucket: &str, keyframe_list: &Value) -> Result<(), String> {
    let keyframes = content.get_mut("keyframes").and_then(Value::as_object_mut).ok_or_else(|| "Draft keyframes object loi".to_string())?;
    let entry = keyframes.entry(bucket.to_string()).or_insert_with(|| json!([]));
    entry.as_array_mut().ok_or_else(|| "Draft keyframes bucket loi".to_string())?.push(keyframe_list.clone());
    Ok(())
}

fn add_or_merge_keyframe(segment: &mut Value, property: &str, offset: u64, value: f64) -> Result<Value, String> {
    if property == "UNIFORM_SCALE" {
        segment["uniform_scale"] = json!({ "on": true, "value": 1.0 });
    } else if property == "KFTypeScaleX" || property == "KFTypeScaleY" {
        segment["uniform_scale"] = json!({ "on": false, "value": 1.0 });
    }
    let common_keyframes = segment.get_mut("common_keyframes").and_then(Value::as_array_mut).ok_or_else(|| "Segment common_keyframes loi".to_string())?;

    let keyframe = json!({
        "curveType": "Line",
        "graphID": "",
        "left_control": { "x": 0.0, "y": 0.0 },
        "right_control": { "x": 0.0, "y": 0.0 },
        "id": uid(),
        "time_offset": offset,
        "values": [value]
    });

    if let Some(existing) = common_keyframes.iter_mut().find(|item| item.get("property_type").and_then(Value::as_str) == Some(property)) {
        if let Some(list) = existing.get_mut("keyframe_list").and_then(Value::as_array_mut) {
            list.push(keyframe);
            list.sort_by_key(|item| item.get("time_offset").and_then(Value::as_u64).unwrap_or(0));
        }
        return Ok(existing.clone());
    }

    let list = json!({
        "id": uid(),
        "keyframe_list": [keyframe],
        "material_id": "",
        "property_type": property
    });
    common_keyframes.push(list.clone());
    Ok(list)
}

fn read_text_effects_from_file(path: &str) -> Option<Vec<TextEffectInfo>> {
    if path.trim().is_empty() {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    let items = json.as_array()?;
    let mut effects = Vec::new();
    for item in items {
        let id = item.get("id").and_then(Value::as_str)?.to_string();
        let title = item.get("title").and_then(Value::as_str).unwrap_or(&id).to_string();
        let is_vip = item.get("is_vip").and_then(Value::as_bool).unwrap_or(false);
        effects.push(TextEffectInfo { id, title, is_vip });
    }
    Some(effects)
}

fn fallback_text_effects() -> Vec<TextEffectInfo> {
    FALLBACK_TEXT_EFFECTS
        .iter()
        .map(|(id, title)| TextEffectInfo { id: (*id).to_string(), title: (*title).to_string(), is_vip: true })
        .collect()
}

fn fallback_stickers() -> Vec<StickerInfo> {
    FALLBACK_STICKERS
        .iter()
        .map(|(id, title)| StickerInfo {
            sticker_id: (*id).to_string(),
            title: (*title).to_string(),
            resource_id: (*id).to_string(),
            sticker_type: 1,
        })
        .collect()
}

fn read_stickers_from_file(path: &str) -> Option<Vec<StickerInfo>> {
    if path.trim().is_empty() {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    let json: Value = serde_json::from_str(&raw).ok()?;
    let items = json.as_array()?;
    let mut stickers = Vec::new();

    for item in items {
        let sticker_id = item
            .get("sticker_id")
            .or_else(|| item.get("id"))
            .and_then(Value::as_str)?
            .to_string();
        let title = item
            .get("title")
            .or_else(|| item.get("name"))
            .and_then(Value::as_str)
            .unwrap_or(&sticker_id)
            .to_string();
        let resource_id = item
            .get("resource_id")
            .or_else(|| item.get("sticker_id"))
            .and_then(Value::as_str)
            .unwrap_or(&sticker_id)
            .to_string();
        let sticker_type = item
            .get("sticker_type")
            .and_then(Value::as_u64)
            .unwrap_or(1) as u8;
        stickers.push(StickerInfo {
            sticker_id,
            title,
            resource_id,
            sticker_type,
        });
    }

    Some(stickers)
}

fn parse_list_input(input: &str) -> Vec<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
        if let Some(array) = value.as_array() {
            return array.iter().filter_map(|item| item.as_str().map(ToString::to_string)).collect();
        }
    }
    trimmed
        .split(|ch| ch == '\n' || ch == '\r' || ch == ',' || ch == ';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[tauri::command]
pub fn create_draft(request: CreateDraftRequest) -> Result<DraftSnapshot, String> {
    let draft_store = ensure_draft_store(&request.draft_folder)?;
    let draft_id = format!("{}{}", now_secs(), &uid()[..8]);
    let folder = draft_store.join(&draft_id);
    fs::create_dir_all(&folder).map_err(|error| format!("Khong tao duoc draft folder: {error}"))?;

    let draft_name = sanitize_name(&request.draft_name, "AutoCapCut");
    let mut content = draft_content::build(
        &draft_id,
        &draft_name,
        0,
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(), // animation_mats
        Vec::new(), // audio_fade_mats
        Vec::new(), // audio_effect_mats
        Vec::new(), // canvas_mats
        Vec::new(), // text_mats
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(), // text_segs
    );
    content["canvas_config"]["width"] = json!(request.width.max(1));
    content["canvas_config"]["height"] = json!(request.height.max(1));
    content["duration"] = json!(0);
    ensure_content_shape(&mut content)?;

    let meta = draft_meta::build(
        &draft_id,
        &draft_name,
        0,
        &forward_slash(&folder.to_string_lossy()),
        &forward_slash(&draft_store.to_string_lossy()),
    );

    let mut state = DraftState { folder, content, meta };
    save_draft_state(&mut state)
}

#[tauri::command]
pub fn save_draft(request: DraftRefRequest) -> Result<DraftSnapshot, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    save_draft_state(&mut state)
}

#[tauri::command]
pub fn get_draft(request: DraftRefRequest) -> Result<DraftSnapshot, String> {
    let state = load_draft_state(&request.draft_url)?;
    snapshot_from_state(&state)
}

#[derive(Serialize)]
pub struct LocalDraftInfo {
    pub id: String,
    pub name: String,
    pub folder_path: String,
    pub cover_path: String,
    pub duration_us: u64,
    pub created: u64,
    pub modified: u64,
}

#[tauri::command]
pub fn scan_drafts(draft_folder: String) -> Result<Vec<LocalDraftInfo>, String> {
    let draft_store = ensure_draft_store(&draft_folder)?;
    let mut drafts = Vec::new();

    if let Ok(entries) = fs::read_dir(&draft_store) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            
            let meta_path = path.join("draft_meta_info.json");
            if !meta_path.exists() {
                continue;
            }

            if let Ok(content) = fs::read_to_string(&meta_path) {
                if let Ok(meta) = serde_json::from_str::<Value>(&content) {
                    let id = meta.get("draft_id").and_then(Value::as_str).unwrap_or_default().to_string();
                    let name = meta.get("draft_name").and_then(Value::as_str).unwrap_or_default().to_string();
                    let folder_path = forward_slash(&path.to_string_lossy());
                    let cover = meta.get("draft_cover").and_then(Value::as_str).unwrap_or_default().to_string();
                    
                    let duration_us = meta.get("draft_duration").and_then(Value::as_u64).unwrap_or(0);
                    
                    let created = entry
                        .metadata()
                        .and_then(|m| m.created())
                        .map(|t| t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
                        .unwrap_or(0);
                        
                    let modified = meta.get("tm_draft_modified").and_then(Value::as_u64).unwrap_or(0) / 1000;

                    drafts.push(LocalDraftInfo {
                        id,
                        name,
                        folder_path,
                        cover_path: cover,
                        duration_us,
                        created,
                        modified,
                    });
                }
            }
        }
    }

    drafts.sort_by(|a, b| b.modified.cmp(&a.modified));
    Ok(drafts)
}

#[tauri::command]
pub fn delete_draft(folder_path: String) -> Result<(), String> {
    let path = PathBuf::from(folder_path);
    if path.is_dir() {
        fs::remove_dir_all(&path).map_err(|e| format!("Lỗi xóa thư mục {}: {}", path.display(), e))?;
    }
    // Also try to remove from root meta if needed
    // But CapCut will auto-repair root meta usually
    Ok(())
}


#[tauri::command]
pub fn add_videos(request: AddVideosRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "video", &request.track_name, request.new_track)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for clip in request.videos {
        let source_duration = video::get_duration_us(&clip.video_url);
        let speed = clamp(clip.speed, 0.25, 4.0);
        let target_duration = if clip.end > clip.start {
            clip.end.saturating_sub(clip.start)
        } else if clip.duration > 0 {
            clip.duration
        } else {
            ((source_duration as f64) / speed).round() as u64
        };
        let width = if clip.width > 0 { clip.width } else { DEFAULT_CANVAS_WIDTH };
        let height = if clip.height > 0 { clip.height } else { DEFAULT_CANVAS_HEIGHT };
        let (material_id, material) = materials::make_video_material(&clip.video_url, source_duration, true, width, height);
        ensure_material_array(&mut state.content, "videos")?.push(material);
        let (segment, _speed_id, speed_mat) = materials::make_video_segment(&material_id, source_duration, target_duration.max(1), clip.start, clamp(clip.volume, 0.0, 2.0), speed);
        ensure_material_array(&mut state.content, "speeds")?.push(speed_mat);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        material_ids.push(material_id);
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_audios(request: AddAudiosRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "audio", &request.track_name, request.new_track)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for clip in request.audios {
        let source_duration = audio::get_duration_us(&clip.audio_url);
        let target_duration = if clip.end > clip.start { clip.end.saturating_sub(clip.start) } else if clip.duration > 0 { clip.duration } else { source_duration };
        let (material_id, material) = materials::make_audio_material(&clip.audio_url, source_duration);
        ensure_material_array(&mut state.content, "audios")?.push(material);
        let (segment, _speed_id, speed_mat) = materials::make_audio_segment(&material_id, target_duration.max(1), clip.start, clamp(clip.volume, 0.0, 2.0));
        ensure_material_array(&mut state.content, "speeds")?.push(speed_mat);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        material_ids.push(material_id);
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_images(request: AddImagesRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "video", &request.track_name, request.new_track)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for clip in request.images {
        let duration = if clip.end > clip.start { clip.end.saturating_sub(clip.start) } else if clip.duration > 0 { clip.duration } else { 3_000_000 };
        let (img_width, img_height) = if clip.width > 0 && clip.height > 0 { (clip.width, clip.height) } else { img::get_dimensions(&clip.image_url) };
        let (material_id, material) = materials::make_video_material(&clip.image_url, duration, false, img_width, img_height);
        ensure_material_array(&mut state.content, "videos")?.push(material);
        let (segment, _speed_id, speed_mat) = materials::make_video_segment(&material_id, duration, duration, clip.start, 1.0, 1.0);
        ensure_material_array(&mut state.content, "speeds")?.push(speed_mat);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        material_ids.push(material_id);
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_sticker(request: AddStickerRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "sticker", &request.track_name, true)?;
    let track_id = track_id(&state.content, track_index)?;
    let (canvas_width, canvas_height) = canvas_size(&state.content);
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for sticker in request.stickers {
        let (material_id, material) = build_sticker_material(&sticker.sticker_id);
        ensure_material_array(&mut state.content, "stickers")?.push(material);
        let segment = build_sticker_segment(&sticker, &material_id, canvas_width, canvas_height);
        material_ids.push(material_id);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_captions(request: AddCaptionsRequest) -> Result<AddCaptionsResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "text", &request.track_name, true)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut text_ids = Vec::new();
    let mut segment_ids = Vec::new();
    let mut segment_infos = Vec::new();

    for caption in request.captions.iter() {
        let (text_id, text_material, extra_materials, extra_refs) = build_text_material(&request, caption);
        ensure_material_array(&mut state.content, "texts")?.push(text_material);
        for extra in extra_materials {
            let material_type = extra.get("type").and_then(Value::as_str).unwrap_or_default();
            match material_type {
                "sticker_animation" => ensure_material_array(&mut state.content, "material_animations")?.push(extra),
                _ => ensure_material_array(&mut state.content, "effects")?.push(extra),
            }
        }
        let segment = build_text_segment(&text_id, caption, &request, extra_refs);
        let segment_id = segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        text_ids.push(text_id);
        segment_ids.push(segment_id.clone());
        segment_infos.push(SegmentInfo { id: segment_id, start: caption.start, end: caption.end });
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddCaptionsResult { draft_url: snapshot.draft_url, track_id, text_ids, segment_ids, segment_infos })
}

fn build_custom_effect_material(item: &EffectApplyInput) -> Result<(String, Value), String> {
    if let Some(preset) = materials::find_effect_preset(&item.effect) {
        return Ok(materials::make_effect_material(preset, 0));
    }
    if item.effect_id.trim().is_empty() || item.resource_id.trim().is_empty() {
        return Err("Effect can key hoac effect_id/resource_id".to_string());
    }
    let material_id = uid();
    Ok((material_id.clone(), json!({
        "adjust_params": [],
        "apply_target_type": 0,
        "apply_time_range": Value::Null,
        "category_id": "",
        "category_name": "",
        "common_keyframes": [],
        "disable_effect_faces": [],
        "effect_id": item.effect_id,
        "formula_id": "",
        "id": material_id,
        "name": sanitize_name(&item.name, "Custom effect"),
        "platform": "all",
        "render_index": 11000,
        "resource_id": item.resource_id,
        "source_platform": 0,
        "time_range": Value::Null,
        "track_render_index": 0,
        "type": "video_effect",
        "value": 1.0,
        "version": ""
    })))
}

fn build_custom_filter_material(item: &FilterApplyInput) -> Result<(String, Value), String> {
    if let Some(preset) = materials::find_filter_preset(&item.filter) {
        return Ok(materials::make_filter_material(preset, item.intensity));
    }
    if item.effect_id.trim().is_empty() || item.resource_id.trim().is_empty() {
        return Err("Filter can key hoac effect_id/resource_id".to_string());
    }
    let material_id = uid();
    Ok((material_id.clone(), json!({
        "adjust_params": [],
        "algorithm_artifact_path": "",
        "apply_target_type": 0,
        "bloom_params": Value::Null,
        "category_id": "",
        "category_name": "",
        "color_match_info": { "source_feature_path": "", "target_feature_path": "", "target_image_path": "" },
        "effect_id": item.effect_id,
        "enable_skin_tone_correction": false,
        "exclusion_group": [],
        "face_adjust_params": [],
        "formula_id": "",
        "id": material_id,
        "intensity_key": "",
        "multi_language_current": "",
        "name": sanitize_name(&item.name, "Custom filter"),
        "panel_id": "",
        "platform": "all",
        "resource_id": item.resource_id,
        "source_platform": 1,
        "sub_type": "none",
        "time_range": Value::Null,
        "type": "filter",
        "value": clamp(item.intensity, 0.0, 1.0),
        "version": ""
    })))
}

#[tauri::command]
pub fn add_effects(request: AddEffectsRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "effect", &request.track_name, request.new_track)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for item in request.effects.iter() {
        let (material_id, material) = build_custom_effect_material(item)?;
        ensure_material_array(&mut state.content, "video_effects")?.push(material);
        material_ids.push(material_id.clone());

        if !item.segment_id.trim().is_empty() {
            if let Some((track_idx, segment_idx)) = find_segment_path(&state.content, &item.segment_id) {
                append_extra_material_ref(segment_mut(&mut state.content, track_idx, segment_idx)?, &material_id)?;
                segment_ids.push(item.segment_id.clone());
            }
            continue;
        }

        if item.end <= item.start {
            continue;
        }
        let segment = make_effect_or_filter_segment(&material_id, TimelineRange { start: item.start, end: item.end }, 10_000);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_filters(request: AddFiltersRequest) -> Result<AddMediaResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let track_index = ensure_track_index(&mut state.content, "filter", &request.track_name, request.new_track)?;
    let track_id = track_id(&state.content, track_index)?;
    let mut material_ids = Vec::new();
    let mut segment_ids = Vec::new();

    for item in request.filters.iter() {
        let (material_id, material) = build_custom_filter_material(item)?;
        ensure_material_array(&mut state.content, "effects")?.push(material);
        material_ids.push(material_id.clone());

        if !item.segment_id.trim().is_empty() {
            if let Some((track_idx, segment_idx)) = find_segment_path(&state.content, &item.segment_id) {
                append_extra_material_ref(segment_mut(&mut state.content, track_idx, segment_idx)?, &material_id)?;
                segment_ids.push(item.segment_id.clone());
            }
            continue;
        }

        if item.end <= item.start {
            continue;
        }
        let segment = make_effect_or_filter_segment(&material_id, TimelineRange { start: item.start, end: item.end }, 11_000);
        segment_ids.push(segment.get("id").and_then(Value::as_str).unwrap_or_default().to_string());
        track_segments_mut(&mut state.content, track_index)?.push(segment);
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMediaResult { draft_url: snapshot.draft_url, track_id, material_ids, segment_ids, duration_us: snapshot.duration_us })
}

#[tauri::command]
pub fn add_masks(request: AddMasksRequest) -> Result<AddMasksResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let preset = parse_mask_preset(&request.name).ok_or_else(|| "Khong tim thay loai mask".to_string())?;
    let mut mask_ids = Vec::new();
    let mut affected_segments = Vec::new();

    for segment_id in request.segment_ids.iter() {
        let Some((track_idx, segment_idx)) = find_segment_path(&state.content, segment_id) else { continue; };
        let material_id = state
            .content
            .get("tracks")
            .and_then(Value::as_array)
            .and_then(|tracks| tracks.get(track_idx))
            .and_then(|track| track.get("segments"))
            .and_then(Value::as_array)
            .and_then(|segments| segments.get(segment_idx))
            .and_then(|segment| segment.get("material_id"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let (media_width, media_height) = material_size(&state.content, &material_id);
        let mask = build_mask_material(preset, media_width, media_height, request.x, request.y, request.width, request.height, request.feather, request.rotation, request.invert, request.round_corner);
        let mask_id = mask.get("id").and_then(Value::as_str).unwrap_or_default().to_string();
        ensure_material_array(&mut state.content, "masks")?.push(mask);
        append_extra_material_ref(segment_mut(&mut state.content, track_idx, segment_idx)?, &mask_id)?;
        mask_ids.push(mask_id);
        affected_segments.push(segment_id.clone());
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddMasksResult { draft_url: snapshot.draft_url, masks_added: mask_ids.len(), affected_segments, mask_ids })
}

#[tauri::command]
pub fn add_keyframes(request: AddKeyframesRequest) -> Result<AddKeyframesResult, String> {
    let mut state = load_draft_state(&request.draft_url)?;
    let mut added = 0usize;
    let mut affected = Vec::new();

    for item in request.keyframes.iter() {
        let Some((track_idx, segment_idx)) = find_segment_path(&state.content, &item.segment_id) else { continue; };
        let track_type = track_type_at(&state.content, track_idx).unwrap_or_else(|| "video".to_string());
        let segment = segment_mut(&mut state.content, track_idx, segment_idx)?;
        let keyframe_list = add_or_merge_keyframe(segment, &item.property, item.offset.min(segment_duration(segment)), item.value)?;
        let bucket = match track_type.as_str() {
            "audio" => "audios",
            "text" => "texts",
            "sticker" => "stickers",
            "effect" => "effects",
            "filter" => "filters",
            _ => "videos",
        };
        append_manifest_keyframe(&mut state.content, bucket, &keyframe_list)?;
        if !affected.contains(&item.segment_id) {
            affected.push(item.segment_id.clone());
        }
        added += 1;
    }

    let snapshot = save_draft_state(&mut state)?;
    Ok(AddKeyframesResult { draft_url: snapshot.draft_url, keyframes_added: added, affected_segments: affected })
}

#[tauri::command]
pub fn add_text_style(request: TextStyleRequest) -> StyledTextResult {
    let payload = json!({
        "text": request.text,
        "styles": build_text_style_segments(&request.text, &request.keyword, request.font_size, &request.keyword_color, request.keyword_font_size)
    });
    StyledTextResult {
        text_style: serde_json::to_string(&payload).unwrap_or_else(|_| "{\"text\":\"\"}".to_string()),
        styles: payload,
    }
}

#[tauri::command]
pub fn easy_create_material(request: EasyCreateMaterialRequest) -> Result<EasyCreateMaterialResult, String> {
    let mut added_audio = false;
    let mut added_image = false;
    let mut added_video = false;
    let mut added_text = false;

    if !request.audio_url.trim().is_empty() {
        add_audios(AddAudiosRequest {
            draft_url: request.draft_url.clone(),
            audios: vec![AudioClipInput { audio_url: request.audio_url.clone(), start: 0, end: 0, duration: 0, volume: 1.0 }],
            track_name: String::new(),
            new_track: true,
        })?;
        added_audio = true;
    }
    if !request.video_url.trim().is_empty() {
        add_videos(AddVideosRequest {
            draft_url: request.draft_url.clone(),
            videos: vec![VideoClipInput { video_url: request.video_url.clone(), start: 0, end: 0, duration: 0, width: 0, height: 0, volume: 1.0, speed: 1.0 }],
            track_name: String::new(),
            new_track: true,
        })?;
        added_video = true;
    }
    if !request.img_url.trim().is_empty() {
        add_images(AddImagesRequest {
            draft_url: request.draft_url.clone(),
            images: vec![ImageClipInput { image_url: request.img_url.clone(), start: 0, end: 0, duration: 3_000_000, width: 0, height: 0 }],
            track_name: String::new(),
            new_track: true,
        })?;
        added_image = true;
    }
    if !request.text.trim().is_empty() {
        add_captions(AddCaptionsRequest {
            draft_url: request.draft_url.clone(),
            captions: vec![CaptionInput {
                start: 0,
                end: 5_000_000,
                text: request.text.clone(),
                keyword: String::new(),
                keyword_color: default_keyword_color(),
                keyword_border_color: String::new(),
                keyword_font_size: 0.0,
                font_size: request.font_size,
                in_animation: String::new(),
                out_animation: String::new(),
                loop_animation: String::new(),
                in_animation_duration: 0,
                out_animation_duration: 0,
                loop_animation_duration: 0,
                text_effect: String::new(),
            }],
            text_color: request.text_color.clone(),
            border_color: String::new(),
            alignment: 1,
            alpha: 1.0,
            font: String::new(),
            font_size: request.font_size,
            letter_spacing: 0.0,
            line_spacing: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            transform_x: 0.0,
            transform_y: request.text_transform_y,
            style_text: false,
            underline: false,
            italic: false,
            bold: false,
            has_shadow: false,
            shadow_info: None,
            text_effect: String::new(),
            track_name: String::new(),
        })?;
        added_text = true;
    }

    Ok(EasyCreateMaterialResult { draft_url: request.draft_url, added_audio, added_image, added_video, added_text })
}

#[tauri::command]
pub fn get_text_animations() -> Vec<AnimationInfo> {
    TEXT_ANIMATIONS.to_vec()
}

#[tauri::command]
pub fn get_image_animations() -> Vec<AnimationInfo> {
    IMAGE_ANIMATIONS.to_vec()
}

#[tauri::command]
pub fn get_text_effects(request: TextEffectsRequest) -> Vec<TextEffectInfo> {
    read_text_effects_from_file(&request.config_path).unwrap_or_else(fallback_text_effects)
}

#[tauri::command]
pub fn search_sticker(request: SearchStickerRequest) -> Vec<StickerInfo> {
    let mut stickers = read_stickers_from_file(&request.config_path).unwrap_or_else(fallback_stickers);
    let keyword = request.keyword.trim().to_lowercase();
    if !keyword.is_empty() {
        stickers.retain(|item| item.title.to_lowercase().contains(&keyword));
    }
    stickers.truncate(request.limit.max(1));
    stickers
}

#[tauri::command]
pub fn timelines(request: TimelinesRequest) -> TimelinesResult {
    let all = vec![TimelineRange { start: request.start, end: request.start.saturating_add(request.duration) }];
    if request.num == 0 || request.duration == 0 {
        return TimelinesResult { timelines: Vec::new(), all_timelines: all };
    }

    let mut ranges = Vec::new();
    if request.kind == 0 {
        let step = request.duration / request.num as u64;
        for index in 0..request.num {
            let start = request.start + step * index as u64;
            let end = if index + 1 == request.num { request.start + request.duration } else { request.start + step * (index as u64 + 1) };
            ranges.push(TimelineRange { start, end });
        }
    } else {
        let mut points = vec![request.start, request.start + request.duration];
        let mut seed = request.duration ^ request.start ^ request.num as u64;
        for _ in 0..request.num.saturating_sub(1) {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            points.push(request.start + (seed % request.duration.max(1)));
        }
        points.sort_unstable();
        points.dedup();
        for window in points.windows(2) {
            if let [start, end] = window {
                if end > start {
                    ranges.push(TimelineRange { start: *start, end: *end });
                }
            }
        }
    }

    TimelinesResult { timelines: ranges, all_timelines: all }
}

#[tauri::command]
pub fn audio_timelines(request: AudioTimelinesRequest) -> Result<AudioTimelinesResult, String> {
    let mut cursor = request.start;
    let mut ranges = Vec::new();
    for path in request.audio_urls {
        let duration = audio::get_duration_us(&path);
        let start = cursor;
        let end = cursor.saturating_add(duration);
        ranges.push(TimelineRange { start, end });
        cursor = end;
    }
    Ok(AudioTimelinesResult { timelines: ranges, total_duration_us: cursor.saturating_sub(request.start) })
}

#[tauri::command]
pub fn audio_infos(request: AudioInfosRequest) -> Vec<AudioInfo> {
    request.audio_urls.into_iter().zip(request.timelines.into_iter()).map(|(audio_url, range)| AudioInfo {
        audio_url,
        start: range.start,
        end: range.end,
        duration: range.end.saturating_sub(range.start),
        volume: request.volume,
    }).collect()
}

#[tauri::command]
pub fn imgs_infos(request: ImageInfosRequest) -> Vec<ImageInfo> {
    request.image_urls.into_iter().zip(request.timelines.into_iter()).map(|(image_url, range)| {
        let (width, height) = if request.width > 0 && request.height > 0 { (request.width, request.height) } else { img::get_dimensions(&image_url) };
        ImageInfo {
            image_url,
            start: range.start,
            end: range.end,
            width,
            height,
            mask: request.mask.clone(),
            transition: request.transition.clone(),
            transition_duration: if request.transition_duration > 0 { Some(request.transition_duration) } else { None },
        }
    }).collect()
}

#[tauri::command]
pub fn caption_infos(request: CaptionInfosRequest) -> Vec<CaptionInput> {
    request.texts.into_iter().zip(request.timelines.into_iter()).map(|(text, range)| CaptionInput {
        start: range.start,
        end: range.end,
        text,
        keyword: String::new(),
        keyword_color: default_keyword_color(),
        keyword_border_color: String::new(),
        keyword_font_size: 0.0,
        font_size: 0.0,
        in_animation: String::new(),
        out_animation: String::new(),
        loop_animation: String::new(),
        in_animation_duration: 0,
        out_animation_duration: 0,
        loop_animation_duration: 0,
        text_effect: String::new(),
    }).collect()
}

#[tauri::command]
pub fn effect_infos(request: EffectInfosRequest) -> Vec<EffectApplyInput> {
    request.effects.into_iter().zip(request.timelines.into_iter()).map(|(effect, range)| EffectApplyInput {
        segment_id: String::new(),
        start: range.start,
        end: range.end,
        effect,
        effect_id: String::new(),
        resource_id: String::new(),
        name: String::new(),
    }).collect()
}

#[tauri::command]
pub fn filter_infos(request: FilterInfosRequest) -> Vec<FilterApplyInput> {
    request.filters.into_iter().zip(request.timelines.into_iter()).map(|(filter, range)| FilterApplyInput {
        segment_id: String::new(),
        start: range.start,
        end: range.end,
        filter,
        effect_id: String::new(),
        resource_id: String::new(),
        name: String::new(),
        intensity: request.intensity,
    }).collect()
}

#[tauri::command]
pub fn keyframes_infos(request: KeyframesInfosRequest) -> Vec<KeyframeInput> {
    let len = request.segment_ids.len().min(request.properties.len()).min(request.offsets.len()).min(request.values.len());
    (0..len).map(|index| KeyframeInput {
        segment_id: request.segment_ids[index].clone(),
        property: request.properties[index].clone(),
        offset: request.offsets[index],
        value: request.values[index],
    }).collect()
}

#[tauri::command]
pub fn video_infos(request: VideoInfosRequest) -> Vec<VideoClipInput> {
    let _ = (&request.mask, &request.transition, request.transition_duration);
    request.video_urls.into_iter().zip(request.timelines.into_iter()).map(|(video_url, range)| VideoClipInput {
        video_url,
        start: range.start,
        end: range.end,
        duration: range.end.saturating_sub(range.start),
        width: request.width,
        height: request.height,
        volume: request.volume,
        speed: 1.0,
    }).collect()
}

#[tauri::command]
pub fn get_audio_duration(request: AudioDurationRequest) -> u64 {
    audio::get_duration_us(&request.audio_url)
}

#[tauri::command]
pub fn get_url(request: DraftRefRequest) -> Result<DraftUrlResult, String> {
    let snapshot = get_draft(request)?;
    Ok(DraftUrlResult { draft_url: snapshot.draft_url, draft_id: snapshot.draft_id, folder: snapshot.folder })
}

#[tauri::command]
pub fn str_to_list(request: StringListRequest) -> Vec<String> {
    parse_list_input(&request.input)
}

#[tauri::command]
pub fn str_list_to_objs(request: StringListToObjectsRequest) -> Vec<Value> {
    request.items.into_iter().map(|item| json!({ request.key.clone(): item })).collect()
}

#[tauri::command]
pub fn objs_to_str_list(request: ObjectsToStringListRequest) -> Vec<String> {
    request.items.into_iter().filter_map(|item| item.get(&request.key).and_then(Value::as_str).map(ToString::to_string)).collect()
}

#[tauri::command]
pub fn gen_video(request: DraftRefRequest) -> Result<RenderStatus, String> {
    let snapshot = get_draft(request)?;
    Ok(RenderStatus {
        task_id: format!("local-render-{}", &snapshot.draft_id),
        draft_url: snapshot.draft_url,
        status: "unsupported_local".to_string(),
        message: "Ban local nay chi tao/chinh draft CapCut. Render/export tu dong chua co engine local ben trong app.".to_string(),
    })
}

#[tauri::command]
pub fn gen_video_status(task_id: String) -> RenderStatus {
    RenderStatus {
        task_id,
        draft_url: String::new(),
        status: "unsupported_local".to_string(),
        message: "Render local chua duoc ho tro trong Tauri app nay.".to_string(),
    }
}

#[tauri::command]
pub fn gen_video_active_count() -> usize {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_root() -> PathBuf {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-output")
            .join(format!("local-api-{stamp}"))
    }

    #[test]
    fn create_draft_and_get_snapshot() {
        let root = unique_root();
        fs::create_dir_all(&root).expect("create root");

        let draft = create_draft(CreateDraftRequest {
            width: 1080,
            height: 1920,
            draft_name: "demo".to_string(),
            draft_folder: root.to_string_lossy().to_string(),
        })
        .expect("create draft");

        assert_eq!(draft.width, 1080);
        assert_eq!(draft.height, 1920);
        assert!(PathBuf::from(&draft.folder).join("draft_content.json").exists());

        let loaded = get_draft(DraftRefRequest {
            draft_url: draft.folder.clone(),
        })
        .expect("load draft");
        assert_eq!(loaded.draft_name, "demo");
    }

    #[test]
    fn add_images_captions_masks_and_keyframes_smoke() {
        let root = unique_root();
        fs::create_dir_all(&root).expect("create root");

        let draft = create_draft(CreateDraftRequest {
            width: 1920,
            height: 1080,
            draft_name: "smoke".to_string(),
            draft_folder: root.to_string_lossy().to_string(),
        })
        .expect("create draft");

        let media_dir = root.join("media");
        fs::create_dir_all(&media_dir).expect("create media dir");
        let image_path = media_dir.join("img.png");
        let img = image::RgbImage::from_fn(1280, 720, |x, y| image::Rgb([(x % 255) as u8, (y % 255) as u8, 120]));
        img.save(&image_path).expect("save img");

        let images = add_images(AddImagesRequest {
            draft_url: draft.folder.clone(),
            images: vec![ImageClipInput {
                image_url: image_path.to_string_lossy().to_string(),
                start: 0,
                end: 3_000_000,
                duration: 0,
                width: 0,
                height: 0,
            }],
            track_name: String::new(),
            new_track: false,
        })
        .expect("add images");
        assert_eq!(images.segment_ids.len(), 1);

        let captions = add_captions(AddCaptionsRequest {
            draft_url: draft.folder.clone(),
            captions: vec![CaptionInput {
                start: 0,
                end: 2_000_000,
                text: "Xin chao".to_string(),
                keyword: "chao".to_string(),
                keyword_color: "#ff7100".to_string(),
                keyword_border_color: String::new(),
                keyword_font_size: 18.0,
                font_size: 16.0,
                in_animation: "fade-in".to_string(),
                out_animation: String::new(),
                loop_animation: String::new(),
                in_animation_duration: 0,
                out_animation_duration: 0,
                loop_animation_duration: 0,
                text_effect: String::new(),
            }],
            text_color: "#ffffff".to_string(),
            border_color: String::new(),
            alignment: 1,
            alpha: 1.0,
            font: String::new(),
            font_size: 15.0,
            letter_spacing: 0.0,
            line_spacing: 0.0,
            scale_x: 1.0,
            scale_y: 1.0,
            transform_x: 0.0,
            transform_y: 0.0,
            style_text: false,
            underline: false,
            italic: false,
            bold: false,
            has_shadow: false,
            shadow_info: None,
            text_effect: String::new(),
            track_name: String::new(),
        })
        .expect("add captions");
        assert_eq!(captions.segment_ids.len(), 1);

        let masks = add_masks(AddMasksRequest {
            draft_url: draft.folder.clone(),
            segment_ids: images.segment_ids.clone(),
            name: "circle".to_string(),
            x: 0.0,
            y: 0.0,
            width: 400.0,
            height: 400.0,
            feather: 10.0,
            rotation: 0.0,
            invert: false,
            round_corner: 0.0,
        })
        .expect("add masks");
        assert_eq!(masks.mask_ids.len(), 1);

        let keyframes = add_keyframes(AddKeyframesRequest {
            draft_url: draft.folder.clone(),
            keyframes: vec![KeyframeInput {
                segment_id: images.segment_ids[0].clone(),
                property: "KFTypePositionX".to_string(),
                offset: 1_000_000,
                value: 0.25,
            }],
        })
        .expect("add keyframes");
        assert_eq!(keyframes.keyframes_added, 1);

        let state = load_draft_state(&draft.folder).expect("reload");
        assert!(state.content.get("materials").and_then(|value| value.get("texts")).and_then(Value::as_array).map(|items| !items.is_empty()).unwrap_or(false));
        assert!(state.content.get("materials").and_then(|value| value.get("masks")).and_then(Value::as_array).map(|items| !items.is_empty()).unwrap_or(false));
    }

    #[test]
    fn utility_builders_work() {
        let ranges = timelines(TimelinesRequest {
            duration: 10_000_000,
            num: 4,
            start: 0,
            kind: 0,
        });
        assert_eq!(ranges.timelines.len(), 4);

        let style = add_text_style(TextStyleRequest {
            text: "hello auto capcut".to_string(),
            keyword: "auto|capcut".to_string(),
            font_size: 12.0,
            keyword_color: "#ff7100".to_string(),
            keyword_font_size: 15.0,
        });
        assert!(style.text_style.contains("auto capcut"));
    }
}
