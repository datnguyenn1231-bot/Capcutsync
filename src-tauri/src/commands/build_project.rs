/// Build project command - core draft creation logic
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use uuid::Uuid;

use crate::capcut::constants::{get_projects_root, is_video, resolve_effect_cache_path};
use crate::capcut::{draft_content, draft_meta, materials, root_meta};
use crate::media::{audio, img, video};

#[derive(Serialize, Clone)]
pub struct BuildLog {
    pub message: String,
}

#[derive(Serialize, Clone)]
pub struct BuildProgress {
    pub current: usize,
    pub total: usize,
}

#[derive(Serialize)]
pub struct BuildResult {
    pub folder: String,
    pub total_duration_us: u64,
    pub media_count: usize,
    pub audio_count: usize,
}

#[derive(Serialize)]
pub struct BatchBuildResult {
    pub created: Vec<BuildResult>,
    pub skipped: Vec<String>,
    pub created_count: usize,
    pub skipped_count: usize,
}

fn default_image_duration_s() -> f64 {
    5.0
}

fn default_audio_volume() -> f64 {
    1.0
}

fn default_video_speed() -> f64 {
    1.0
}

fn default_transition_duration_s() -> f64 {
    1.0
}

fn default_filter_intensity() -> f64 {
    1.0
}

fn default_audio_fade_s() -> f64 {
    0.0
}

fn default_bgm_volume() -> f64 {
    0.5
}

#[derive(Deserialize, Clone)]
pub struct BuildRequest {
    #[serde(default)]
    pub media_files: Vec<String>,
    #[serde(default)]
    pub audio_files: Vec<String>,
    pub project_name: String,
    pub draft_folder: String,
    #[serde(default = "default_image_duration_s")]
    pub default_image_duration_s: f64,
    #[serde(default = "default_audio_volume")]
    pub audio_volume: f64,
    #[serde(default = "default_video_speed")]
    pub video_speed: f64,
    #[serde(default)]
    pub transition_preset: String,
    #[serde(default = "default_transition_duration_s")]
    pub transition_duration_s: f64,
    #[serde(default)]
    pub filter_preset: String,
    #[serde(default = "default_filter_intensity")]
    pub filter_intensity: f64,
    #[serde(default)]
    pub effect_preset: String,
    #[serde(default)]
    pub animation_in: String,
    #[serde(default)]
    pub animation_out: String,
    #[serde(default)]
    pub animation_loop: String,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_in_s: f64,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_out_s: f64,
    #[serde(default)]
    pub audio_effect_preset: String,
    #[serde(default)]
    pub srt_file: String,
    #[serde(default)]
    pub bgm_file: String,
    #[serde(default = "default_bgm_volume")]
    pub bgm_volume: f64,
}

#[derive(Deserialize)]
pub struct QuickCreateLocalRequest {
    pub paths: Vec<String>,
    pub project_name: String,
    pub draft_folder: String,
    #[serde(default = "default_image_duration_s")]
    pub default_image_duration_s: f64,
    #[serde(default = "default_audio_volume")]
    pub audio_volume: f64,
    #[serde(default = "default_video_speed")]
    pub video_speed: f64,
    #[serde(default)]
    pub transition_preset: String,
    #[serde(default = "default_transition_duration_s")]
    pub transition_duration_s: f64,
    #[serde(default)]
    pub filter_preset: String,
    #[serde(default = "default_filter_intensity")]
    pub filter_intensity: f64,
    #[serde(default)]
    pub effect_preset: String,
    #[serde(default)]
    pub animation_in: String,
    #[serde(default)]
    pub animation_out: String,
    #[serde(default)]
    pub animation_loop: String,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_in_s: f64,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_out_s: f64,
    #[serde(default)]
    pub audio_effect_preset: String,
    #[serde(default)]
    pub srt_file: String,
    #[serde(default)]
    pub bgm_file: String,
    #[serde(default = "default_bgm_volume")]
    pub bgm_volume: f64,
}

#[derive(Clone)]
struct SrtEntry {
    start_us: u64,
    end_us: u64,
    text: String,
}

/// Parse SRT timestamp "HH:MM:SS,mmm" → microseconds
fn parse_srt_timestamp(ts: &str) -> Option<u64> {
    let ts = ts.trim();
    let parts: Vec<&str> = ts.split(':').collect();
    if parts.len() != 3 { return None; }
    let h: u64 = parts[0].parse().ok()?;
    let m: u64 = parts[1].parse().ok()?;
    let sec_parts: Vec<&str> = parts[2].split(',').collect();
    if sec_parts.len() != 2 { return None; }
    let s: u64 = sec_parts[0].parse().ok()?;
    let ms: u64 = sec_parts[1].parse().ok()?;
    Some((h * 3600 + m * 60 + s) * 1_000_000 + ms * 1_000)
}

/// Parse SRT file → Vec<SrtEntry>
fn parse_srt(path: &str) -> Result<Vec<SrtEntry>, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("Cannot read SRT file: {e}"))?;
    let mut entries = Vec::new();
    let mut lines = content.lines().peekable();

    while lines.peek().is_some() {
        // Skip empty lines and sequence numbers
        while let Some(line) = lines.peek() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.parse::<u32>().is_ok() {
                lines.next();
            } else {
                break;
            }
        }

        // Timestamp line: "00:00:01,000 --> 00:00:05,000"
        let Some(ts_line) = lines.next() else { break; };
        let arrow_parts: Vec<&str> = ts_line.split("-->").collect();
        if arrow_parts.len() != 2 { continue; }
        let Some(start_us) = parse_srt_timestamp(arrow_parts[0]) else { continue; };
        let Some(end_us) = parse_srt_timestamp(arrow_parts[1]) else { continue; };

        // Text lines (until empty line or EOF)
        let mut text_parts = Vec::new();
        while let Some(line) = lines.peek() {
            if line.trim().is_empty() { break; }
            text_parts.push(lines.next().unwrap().trim().to_string());
        }
        
        if !text_parts.is_empty() && end_us > start_us {
            // Remove HTML tags like <i>, </i>, <b>, </b>
            let text = text_parts.join("\n")
                .replace("<i>", "").replace("</i>", "")
                .replace("<b>", "").replace("</b>", "")
                .replace("<u>", "").replace("</u>", "");
            entries.push(SrtEntry { start_us, end_us, text });
        }
    }

    if entries.is_empty() {
        return Err("SRT file is empty or cannot be parsed".to_string());
    }
    Ok(entries)
}

/// Build a simple text material for SRT subtitle
fn make_srt_text_material(text: &str) -> (String, Value) {
    let material_id = uid();
    let content_json = json!({
        "styles": [{
            "fill": {
                "content": {
                    "solid": { "color": [1.0, 1.0, 1.0] }
                }
            },
            "font": { "id": "", "path": "" },
            "range": [0, text.chars().count()],
            "size": 8.0,
            "strokes": [{
                "content": { "solid": { "alpha": 1.0, "color": [0.0, 0.0, 0.0] } },
                "width": 0.04
            }],
            "useLetterColor": false,
            "bold": false,
            "italic": false,
            "underline": false
        }],
        "text": text
    });
    let text_material = json!({
        "id": material_id,
        "content": serde_json::to_string(&content_json).unwrap_or_else(|_| "{\"text\":\"\"}".to_string()),
        "typesetting": 0,
        "alignment": 1,
        "letter_spacing": 0.0,
        "line_spacing": 0.02,
        "line_feed": 1,
        "line_max_width": 0.82,
        "force_apply_line_max_width": false,
        "check_flag": 7,
        "type": "subtitle",
        "global_alpha": 1.0
    });
    (material_id, text_material)
}

/// Build text segment for SRT
fn make_srt_text_segment(material_id: &str, start: u64, end: u64) -> Value {
    json!({
        "cartoon": false,
        "clip": {
            "alpha": 1.0,
            "flip": { "horizontal": false, "vertical": false },
            "rotation": 0.0,
            "scale": { "x": 1.0, "y": 1.0 },
            "transform": { "x": 0.0, "y": 0.75 }
        },
        "common_keyframes": [],
        "enable_adjust": false,
        "enable_color_correct_adjust": false,
        "enable_color_curves": true,
        "enable_color_match_adjust": false,
        "enable_color_wheels": true,
        "enable_lut": true,
        "enable_smart_color_adjust": false,
        "extra_material_refs": [],
        "group_id": "",
        "hdr_settings": null,
        "id": uid(),
        "intensifies_audio": false,
        "is_placeholder": false,
        "is_tone_modify": false,
        "keyframe_refs": [],
        "last_nonzero_volume": 1.0,
        "material_id": material_id,
        "render_index": 14000,
        "reverse": false,
        "source_timerange": { "duration": end - start, "start": 0 },
        "speed": 1.0,
        "target_timerange": { "duration": end - start, "start": start },
        "template_id": "",
        "template_scene": "default",
        "track_attribute": 0,
        "track_render_index": 0,
        "uniform_scale": { "on": true, "value": 1.0 },
        "visible": true,
        "volume": 1.0
    })
}

#[derive(Deserialize)]
pub struct QuickCreateProjectFoldersRequest {
    pub folders: Vec<String>,
    pub draft_folder: String,
    #[serde(default)]
    pub project_name_prefix: String,
    #[serde(default = "default_image_duration_s")]
    pub default_image_duration_s: f64,
    #[serde(default = "default_audio_volume")]
    pub audio_volume: f64,
    #[serde(default = "default_video_speed")]
    pub video_speed: f64,
    #[serde(default)]
    pub transition_preset: String,
    #[serde(default = "default_transition_duration_s")]
    pub transition_duration_s: f64,
    #[serde(default)]
    pub filter_preset: String,
    #[serde(default = "default_filter_intensity")]
    pub filter_intensity: f64,
    #[serde(default)]
    pub effect_preset: String,
    #[serde(default)]
    pub animation_in: String,
    #[serde(default)]
    pub animation_out: String,
    #[serde(default)]
    pub animation_loop: String,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_in_s: f64,
    #[serde(default = "default_audio_fade_s")]
    pub audio_fade_out_s: f64,
    #[serde(default)]
    pub audio_effect_preset: String,
    #[serde(default)]
    pub shared_audio_files: Vec<String>,
}

fn uid() -> String {
    Uuid::new_v4().to_string().to_uppercase()
}

fn emit_log(app: Option<&AppHandle>, msg: &str) {
    if let Some(app) = app {
        let _ = app.emit("build-log", BuildLog { message: msg.to_string() });
    }
}

fn emit_progress(app: Option<&AppHandle>, current: usize, total: usize) {
    if let Some(app) = app {
        let _ = app.emit("build-progress", BuildProgress { current, total });
    }
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn seconds_to_us(seconds: f64, min: f64, max: f64) -> u64 {
    let clamped = clamp(seconds, min, max);
    (clamped * 1_000_000.0).round() as u64
}

fn segment_duration_us(segment: &serde_json::Value) -> u64 {
    segment
        .get("target_timerange")
        .and_then(|range| range.get("duration"))
        .and_then(|duration| duration.as_u64())
        .unwrap_or(0)
}

fn compute_video_timing(source_dur: u64, paired_audio_dur: Option<u64>, speed: f64) -> (u64, u64) {
    let speed = clamp(speed, 0.5, 2.0);

    if let Some(audio_dur) = paired_audio_dur {
        let desired_source_dur = ((audio_dur as f64) * speed).round() as u64;
        let source = source_dur.min(desired_source_dur.max(1));
        let target = ((source as f64 / speed).round() as u64).max(1);
        (source, target)
    } else {
        let target = ((source_dur as f64 / speed).round() as u64).max(1);
        (source_dur, target)
    }
}

fn sanitize_project_name(name: &str) -> String {
    let safe_name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .collect();

    if safe_name.is_empty() {
        "Project".to_string()
    } else {
        safe_name
    }
}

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
            Some(prev_d) if prev_d == d => current.push(ch),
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

fn sort_natural(files: &mut [String]) {
    files.sort_by(|a, b| natural_sort_key(a).cmp(&natural_sort_key(b)));
}

fn attach_animations(
    seg: &mut serde_json::Value,
    duration: u64,
    anim_in: Option<materials::AnimationPreset>,
    anim_out: Option<materials::AnimationPreset>,
    anim_loop: Option<materials::AnimationPreset>,
    animation_mats: &mut Vec<serde_json::Value>
) {
    if anim_in.is_none() && anim_out.is_none() && anim_loop.is_none() {
        return;
    }
    let mut entries = Vec::new();
    if let Some(p) = anim_in {
        entries.push(materials::AnimationEntry {
            name: p.name.to_string(),
            effect_id: p.effect_id.to_string(),
            resource_id: p.resource_id.to_string(),
            anim_type: p.anim_type.to_string(),
            start: 0,
            duration: p.default_duration_us.min(duration),
        });
    }
    if let Some(p) = anim_out {
        let d = p.default_duration_us.min(duration);
        entries.push(materials::AnimationEntry {
            name: p.name.to_string(),
            effect_id: p.effect_id.to_string(),
            resource_id: p.resource_id.to_string(),
            anim_type: p.anim_type.to_string(),
            start: duration.saturating_sub(d),
            duration: d,
        });
    }
    if let Some(p) = anim_loop {
        entries.push(materials::AnimationEntry {
            name: p.name.to_string(),
            effect_id: p.effect_id.to_string(),
            resource_id: p.resource_id.to_string(),
            anim_type: p.anim_type.to_string(),
            start: 0,
            duration: p.default_duration_us.min(duration),
        });
    }
    if !entries.is_empty() {
        let (id, mat) = materials::make_animation_material(entries);
        animation_mats.push(mat);
        materials::attach_extra_material(seg, &id);
    }
}

/// Write the auxiliary CapCut files that the desktop app expects
fn write_auxiliary_files(folder: &Path) {
    // attachment_pc_common.json
    let attachment = serde_json::json!({
        "pc_feature_flag": 0,
        "template_item_infos": [],
        "unlock_template_ids": []
    });
    let _ = fs::write(
        folder.join("attachment_pc_common.json"),
        serde_json::to_string_pretty(&attachment).unwrap_or_default(),
    );

    // draft_agency_config.json
    let agency = serde_json::json!({
        "marterials": null,
        "use_converter": false,
        "video_resolution": 720
    });
    let _ = fs::write(
        folder.join("draft_agency_config.json"),
        serde_json::to_string_pretty(&agency).unwrap_or_default(),
    );
}

fn build_project_internal(app: Option<&AppHandle>, request: BuildRequest) -> Result<BuildResult, String> {
    let media_files = request.media_files;
    let audios = request.audio_files;
    let name = request.project_name;
    let draft_folder = request.draft_folder;
    let default_image_duration_us = seconds_to_us(request.default_image_duration_s, 1.0, 20.0);
    let audio_volume = clamp(request.audio_volume, 0.0, 2.0);
    let video_speed = clamp(request.video_speed, 0.5, 2.0);
    let transition_duration_us = seconds_to_us(request.transition_duration_s, 0.2, 4.0);
    let transition_preset = materials::find_transition_preset(&request.transition_preset);
    let filter_preset = materials::find_filter_preset(&request.filter_preset);
    let effect_preset = materials::find_effect_preset(&request.effect_preset);
    let filter_intensity = clamp(request.filter_intensity, 0.0, 1.0);
    
    let anim_in = materials::find_animation_preset(&request.animation_in);
    let anim_out = materials::find_animation_preset(&request.animation_out);
    let anim_loop = materials::find_animation_preset(&request.animation_loop);

    let audio_fade_in_us = seconds_to_us(request.audio_fade_in_s, 0.0, 5.0);
    let audio_fade_out_us = seconds_to_us(request.audio_fade_out_s, 0.0, 5.0);
    let audio_effect_preset = materials::find_audio_effect_preset(&request.audio_effect_preset);

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let proj_id = uid();
    let draft_abs = fs::canonicalize(&draft_folder)
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| draft_folder.clone());
    let root_abs = get_projects_root(&draft_abs);

    emit_log(app, &format!("[Draft] {draft_abs}"));
    emit_log(app, &format!("[ID] {}...", &proj_id[..8]));
    emit_log(
        app,
        &format!(
            "[Advanced] image {:.1}s | audio {}% | video {:.2}x | transition {} | filter {} | effect {}",
            default_image_duration_us as f64 / 1e6,
            (audio_volume * 100.0).round() as u64,
            video_speed,
            transition_preset.map(|preset| preset.name).unwrap_or("Tat"),
            filter_preset.map(|preset| preset.name).unwrap_or("Tat"),
            effect_preset.map(|preset| preset.name).unwrap_or("Tat")
        ),
    );

    // ── Cache status check ──
    let mut cache_warnings: Vec<String> = Vec::new();
    if let Some(preset) = transition_preset {
        if resolve_effect_cache_path(preset.resource_id).is_empty() {
            cache_warnings.push(format!("Transition '{}' ({})", preset.name, preset.resource_id));
        }
    }
    if let Some(preset) = filter_preset {
        if resolve_effect_cache_path(preset.resource_id).is_empty() {
            cache_warnings.push(format!("Filter '{}' ({})", preset.name, preset.resource_id));
        }
    }
    if let Some(preset) = effect_preset {
        if resolve_effect_cache_path(preset.resource_id).is_empty() {
            cache_warnings.push(format!("Effect '{}' ({})", preset.name, preset.resource_id));
        }
    }
    for anim in [anim_in, anim_out, anim_loop].iter().flatten() {
        if resolve_effect_cache_path(anim.resource_id).is_empty() {
            cache_warnings.push(format!("Animation '{}' ({})", anim.name, anim.resource_id));
        }
    }
    if !cache_warnings.is_empty() {
        emit_log(app, &format!(
            "[CACHE] ⚠ {} resource chưa có trong cache CapCut:",
            cache_warnings.len()
        ));
        for w in &cache_warnings {
            emit_log(app, &format!("  → {}", w));
        }
        emit_log(app, "[CACHE] Hãy mở CapCut và dùng thủ công mỗi effect/filter/transition 1 lần để cache, hoặc chọn loại khác đã có sẵn.");
    } else {
        let mut cached_count = 0;
        if transition_preset.is_some() { cached_count += 1; }
        if filter_preset.is_some() { cached_count += 1; }
        if effect_preset.is_some() { cached_count += 1; }
        cached_count += [anim_in, anim_out, anim_loop].iter().filter(|a| a.is_some()).count();
        if cached_count > 0 {
            emit_log(app, &format!("[CACHE] ✓ Tất cả {} resource đã có trong cache", cached_count));
        }
    }

    let mut vid_mats = Vec::new();
    let mut aud_mats = Vec::new();
    let mut speed_mats = Vec::new();
    let mut filter_mats = Vec::new();
    let mut effect_mats = Vec::new();
    let mut animation_mats = Vec::new();
    let mut audio_fade_mats = Vec::new();
    let mut audio_effect_mats = Vec::new();
    let mut vid_segs = Vec::new();
    let mut aud_segs = Vec::new();
    let mut filter_segs: Vec<serde_json::Value> = Vec::new();
    let mut effect_segs: Vec<serde_json::Value> = Vec::new();
    let mut transition_mats = Vec::new();
    let mut cursor: u64 = 0;
    let mut audio_idx: usize = 0;
    let total = media_files.len();

    for (i, media) in media_files.iter().enumerate() {
        let is_vid = is_video(media);

        if is_vid {
            let source_dur = video::get_duration_us(media);
            let (vmid, vm) = materials::make_video_material(media, source_dur, true, 1920, 1080);
            vid_mats.push(vm);

            if audio_idx < audios.len() {
                let mp3 = &audios[audio_idx];
                let aud_dur = audio::get_duration_us(mp3);
                let (segment_source_dur, segment_target_dur) =
                    compute_video_timing(source_dur, Some(aud_dur), video_speed);

                let (amid, am) = materials::make_audio_material(mp3, aud_dur);
                aud_mats.push(am);
                let (aud_seg, aud_speed_id, aud_speed_mat) =
                    materials::make_audio_segment(&amid, segment_target_dur, cursor, audio_volume);
                aud_segs.push(aud_seg);
                speed_mats.push(aud_speed_mat);
                let _ = aud_speed_id; // referenced inside the segment
                audio_idx += 1;

                let media_name = Path::new(media).file_name().unwrap_or_default().to_string_lossy();
                let mp3_name = Path::new(mp3).file_name().unwrap_or_default().to_string_lossy();
                emit_log(
                    app,
                    &format!(
                        "  [{:03}] VIDEO {} <-> {} ({:.2}s @ {:.2}x)",
                        i + 1,
                        media_name,
                        mp3_name,
                        segment_target_dur as f64 / 1e6,
                        video_speed
                    ),
                );

                let (mut vid_seg, _vid_speed_id, vid_speed_mat) = materials::make_video_segment(
                    &vmid,
                    segment_source_dur,
                    segment_target_dur,
                    cursor,
                    1.0,
                    video_speed,
                );
                attach_animations(&mut vid_seg, segment_target_dur, anim_in, anim_out, anim_loop, &mut animation_mats);
                vid_segs.push(vid_seg);
                speed_mats.push(vid_speed_mat);
                cursor += segment_target_dur;
            } else {
                let (segment_source_dur, segment_target_dur) =
                    compute_video_timing(source_dur, None, video_speed);

                let media_name = Path::new(media).file_name().unwrap_or_default().to_string_lossy();
                emit_log(
                    app,
                    &format!(
                        "  [{:03}] VIDEO {} ({:.2}s @ {:.2}x)",
                        i + 1,
                        media_name,
                        segment_target_dur as f64 / 1e6,
                        video_speed
                    ),
                );

                let (mut vid_seg, _vid_speed_id, vid_speed_mat) = materials::make_video_segment(
                    &vmid,
                    segment_source_dur,
                    segment_target_dur,
                    cursor,
                    1.0,
                    video_speed,
                );
                attach_animations(&mut vid_seg, segment_target_dur, anim_in, anim_out, anim_loop, &mut animation_mats);
                vid_segs.push(vid_seg);
                speed_mats.push(vid_speed_mat);
                cursor += segment_target_dur;
            }
        } else {
            let (dur, mp3) = if audio_idx < audios.len() {
                let mp3 = &audios[audio_idx];
                let dur = audio::get_duration_us(mp3);
                audio_idx += 1;
                (dur, Some(mp3.clone()))
            } else {
                (default_image_duration_us, None)
            };

            let (w, h) = img::get_dimensions(media);
            let (vmid, vm) = materials::make_video_material(media, dur, false, w, h);
            vid_mats.push(vm);
            let (mut vid_seg, _vid_speed_id, vid_speed_mat) =
                materials::make_video_segment(&vmid, dur, dur, cursor, 1.0, 1.0);
            attach_animations(&mut vid_seg, dur, anim_in, anim_out, anim_loop, &mut animation_mats);
            vid_segs.push(vid_seg);
            speed_mats.push(vid_speed_mat);

            if let Some(ref mp3) = mp3 {
                let (amid, am) = materials::make_audio_material(mp3, dur);
                aud_mats.push(am);
                let (aud_seg, _aud_speed_id, aud_speed_mat) =
                    materials::make_audio_segment(&amid, dur, cursor, audio_volume);
                aud_segs.push(aud_seg);
                speed_mats.push(aud_speed_mat);

                let media_name = Path::new(media).file_name().unwrap_or_default().to_string_lossy();
                let mp3_name = Path::new(mp3).file_name().unwrap_or_default().to_string_lossy();
                emit_log(
                    app,
                    &format!("  [{:03}] IMAGE {} <-> {} ({:.2}s)", i + 1, media_name, mp3_name, dur as f64 / 1e6),
                );
            } else {
                let media_name = Path::new(media).file_name().unwrap_or_default().to_string_lossy();
                emit_log(
                    app,
                    &format!("  [{:03}] IMAGE {} (default {:.2}s)", i + 1, media_name, dur as f64 / 1e6),
                );
            }

            cursor += dur;
        }

        emit_progress(app, i + 1, total);
    }

    if let Some(preset) = transition_preset {
        if vid_segs.len() > 1 {
            let cut_count = vid_segs.len() - 1;

            for index in 0..cut_count {
                let max_allowed_duration = segment_duration_us(&vid_segs[index])
                    .min(segment_duration_us(&vid_segs[index + 1]));
                let effective_duration = transition_duration_us.min(max_allowed_duration);
                let (transition_id, transition_mat) =
                    materials::make_transition(preset, Some(effective_duration));
                materials::attach_extra_material(&mut vid_segs[index], &transition_id);
                transition_mats.push(transition_mat);
            }

            emit_log(
                app,
                &format!(
                    "[Transition] {} ({:.2}s) on {} cuts",
                    preset.name,
                    transition_duration_us as f64 / 1e6,
                    cut_count
                ),
            );
        } else {
            emit_log(app, "[Transition] Bo qua vi project chi co 1 media");
        }
    }

    let total_us = cursor;

    if total_us > 0 && !vid_segs.is_empty() {
        // ── Filters: attach material ref to video segments + create filter track segments ──
        if let Some(preset) = filter_preset {
            let mut seg_cursor: u64 = 0;
            for segment in &mut vid_segs {
                let seg_dur = segment_duration_us(segment);
                let (filter_id, filter_mat) = materials::make_filter_material(preset, filter_intensity);
                // Attach to video segment's extra_material_refs
                materials::attach_extra_material(segment, &filter_id);
                // Also create a filter segment on a separate filter track
                let filter_seg = serde_json::json!({
                    "cartoon": false,
                    "clip": null,
                    "common_keyframes": [],
                    "enable_adjust": false,
                    "enable_color_correct_adjust": false,
                    "enable_color_curves": true,
                    "enable_color_match_adjust": false,
                    "enable_color_wheels": true,
                    "enable_lut": true,
                    "enable_smart_color_adjust": false,
                    "extra_material_refs": [],
                    "group_id": "",
                    "hdr_settings": null,
                    "id": uid(),
                    "intensifies_audio": false,
                    "is_placeholder": false,
                    "is_tone_modify": false,
                    "keyframe_refs": [],
                    "last_nonzero_volume": 1.0,
                    "material_id": filter_id,
                    "render_index": 0,
                    "reverse": false,
                    "source_timerange": { "duration": seg_dur, "start": 0 },
                    "speed": 1.0,
                    "target_timerange": { "duration": seg_dur, "start": seg_cursor },
                    "template_id": "",
                    "template_scene": "default",
                    "track_attribute": 0,
                    "track_render_index": 0,
                    "visible": true,
                    "volume": 1.0
                });
                filter_segs.push(filter_seg);
                filter_mats.push(filter_mat);
                seg_cursor += seg_dur;
            }
            emit_log(
                app,
                &format!(
                    "[Filter] {} ({}%) trên {} clip",
                    preset.name,
                    (filter_intensity * 100.0).round() as u64,
                    vid_segs.len()
                ),
            );
        }

        // ── Effects: attach material ref to video segments + create effect track segments ──
        if let Some(preset) = effect_preset {
            let mut seg_cursor: u64 = 0;
            for segment in &mut vid_segs {
                let seg_dur = segment_duration_us(segment);
                let (effect_id, effect_mat) = materials::make_effect_material(preset, 0);
                // Attach to video segment's extra_material_refs
                materials::attach_extra_material(segment, &effect_id);
                // Also create an effect segment on a separate effect track
                let effect_seg = serde_json::json!({
                    "cartoon": false,
                    "clip": null,
                    "common_keyframes": [],
                    "enable_adjust": false,
                    "enable_color_correct_adjust": false,
                    "enable_color_curves": true,
                    "enable_color_match_adjust": false,
                    "enable_color_wheels": true,
                    "enable_lut": true,
                    "enable_smart_color_adjust": false,
                    "extra_material_refs": [],
                    "group_id": "",
                    "hdr_settings": null,
                    "id": uid(),
                    "intensifies_audio": false,
                    "is_placeholder": false,
                    "is_tone_modify": false,
                    "keyframe_refs": [],
                    "last_nonzero_volume": 1.0,
                    "material_id": effect_id,
                    "render_index": 11000,
                    "reverse": false,
                    "source_timerange": { "duration": seg_dur, "start": 0 },
                    "speed": 1.0,
                    "target_timerange": { "duration": seg_dur, "start": seg_cursor },
                    "template_id": "",
                    "template_scene": "default",
                    "track_attribute": 0,
                    "track_render_index": 0,
                    "visible": true,
                    "volume": 1.0
                });
                effect_segs.push(effect_seg);
                effect_mats.push(effect_mat);
                seg_cursor += seg_dur;
            }
            emit_log(app, &format!("[Effect] {} trên {} clip", preset.name, vid_segs.len()));
        }
    }

    let safe_name = sanitize_project_name(&name);

    let mut folder = Path::new(&draft_abs).join(&safe_name);
    if folder.exists() {
        folder = Path::new(&draft_abs).join(format!("{}_{}", safe_name, ts));
    }
    fs::create_dir_all(&folder).map_err(|e| format!("Cannot create folder: {e}"))?;

    let folder_str = folder.to_string_lossy().to_string();
    emit_log(app, &format!("[Folder] {folder_str}"));

    let cover_path = folder.join("draft_cover.jpg");
    if let Some(first) = media_files.first() {
        if is_video(first) {
            let cover_img = ::image::RgbImage::from_fn(960, 540, |_, _| ::image::Rgb([30u8, 30, 40]));
            let _ = cover_img.save(&cover_path);
        } else if let Ok(opened) = ::image::open(first) {
            let thumb = opened.thumbnail(960, 540);
            let _ = thumb.save(&cover_path);
        }
        emit_log(app, "[Cover] draft_cover.jpg");
    }

    // Write auxiliary files (attachment_pc_common.json, draft_agency_config.json)
    write_auxiliary_files(&folder);

    // ── SRT subtitle import ──
    let mut text_mats = Vec::new();
    let mut text_segs = Vec::new();
    if !request.srt_file.is_empty() {
        match parse_srt(&request.srt_file) {
            Ok(entries) => {
                emit_log(app, &format!("[SRT] Đã parse {} subtitle từ {}", entries.len(), 
                    Path::new(&request.srt_file).file_name().unwrap_or_default().to_string_lossy()));
                for entry in &entries {
                    let (mat_id, mat) = make_srt_text_material(&entry.text);
                    text_mats.push(mat);
                    let seg = make_srt_text_segment(&mat_id, entry.start_us, entry.end_us);
                    text_segs.push(seg);
                }
            }
            Err(e) => {
                emit_log(app, &format!("[SRT] ⚠ Lỗi parse SRT: {}", e));
            }
        }
    }

    // ── Background Music (BGM) ──
    let mut bgm_mats: Vec<serde_json::Value> = Vec::new();
    let mut bgm_segs: Vec<serde_json::Value> = Vec::new();
    let bgm_volume = clamp(request.bgm_volume, 0.0, 2.0);
    if !request.bgm_file.is_empty() && total_us > 0 {
        let bgm_dur = audio::get_duration_us(&request.bgm_file);
        if bgm_dur > 0 {
            let effective_dur = bgm_dur.min(total_us);
            let (bgm_mid, bgm_mat) = materials::make_audio_material(&request.bgm_file, bgm_dur);
            bgm_mats.push(bgm_mat);
            let (bgm_seg, _bgm_speed_id, bgm_speed_mat) =
                materials::make_audio_segment(&bgm_mid, effective_dur, 0, bgm_volume);
            bgm_segs.push(bgm_seg);
            speed_mats.push(bgm_speed_mat);
            let bgm_name = Path::new(&request.bgm_file).file_name().unwrap_or_default().to_string_lossy();
            emit_log(app, &format!(
                "[BGM] {} ({:.1}s, {}%)",
                bgm_name, effective_dur as f64 / 1e6, (bgm_volume * 100.0).round() as u64
            ));
        } else {
            emit_log(app, "[BGM] ⚠ Không đọc được thời lượng file BGM");
        }
    }

    let mut content = draft_content::build(
        &proj_id,
        &name,
        total_us,
        vid_mats,
        {
            // Merge main audio mats + bgm mats
            let mut all_aud = aud_mats;
            all_aud.extend(bgm_mats);
            all_aud
        },
        transition_mats,
        filter_mats,
        effect_mats,
        speed_mats,
        animation_mats,
        Vec::new(), // audio_fade_mats
        Vec::new(), // audio_effect_mats
        Vec::new(), // canvas_mats
        text_mats,
        vid_segs,
        aud_segs,
        filter_segs,
        effect_segs,
        text_segs,
    );

    // ── Insert BGM as a separate audio track ──
    if !bgm_segs.is_empty() {
        if let Some(tracks) = content.get_mut("tracks").and_then(|v| v.as_array_mut()) {
            tracks.push(json!({
                "attribute": 0, "flag": 0, "id": Uuid::new_v4().to_string().to_uppercase(),
                "is_default_name": true, "name": "", "segments": bgm_segs, "type": "audio"
            }));
        }
    }

    // ── Attach audio fade & effect to audio segments after building ──
    if audio_fade_in_us > 0 || audio_fade_out_us > 0 {
        let (fade_id, fade_mat) = materials::make_audio_fade(audio_fade_in_us, audio_fade_out_us);
        audio_fade_mats.push(fade_mat);
        // Attach to all audio segments via extra_material_refs
        if let Some(tracks) = content.get_mut("tracks").and_then(Value::as_array_mut) {
            for track in tracks.iter_mut() {
                if track.get("type").and_then(Value::as_str) == Some("audio") {
                    if let Some(segs) = track.get_mut("segments").and_then(Value::as_array_mut) {
                        for seg in segs.iter_mut() {
                            if let Some(refs) = seg.get_mut("extra_material_refs").and_then(Value::as_array_mut) {
                                refs.push(json!(fade_id));
                            }
                        }
                    }
                }
            }
        }
        emit_log(app, &format!("[AudioFade] in={:.1}s out={:.1}s", audio_fade_in_us as f64 / 1e6, audio_fade_out_us as f64 / 1e6));
    }

    if let Some(ae_preset) = audio_effect_preset {
        let (ae_id, ae_mat) = materials::make_audio_effect(ae_preset);
        audio_effect_mats.push(ae_mat);
        // Attach to all audio segments
        if let Some(tracks) = content.get_mut("tracks").and_then(Value::as_array_mut) {
            for track in tracks.iter_mut() {
                if track.get("type").and_then(Value::as_str) == Some("audio") {
                    if let Some(segs) = track.get_mut("segments").and_then(Value::as_array_mut) {
                        for seg in segs.iter_mut() {
                            if let Some(refs) = seg.get_mut("extra_material_refs").and_then(Value::as_array_mut) {
                                refs.push(json!(ae_id));
                            }
                        }
                    }
                }
            }
        }
        emit_log(app, &format!("[AudioEffect] {}", ae_preset.name));
    }

    // Update materials in content
    if !audio_fade_mats.is_empty() {
        if let Some(arr) = content.get_mut("materials").and_then(|m| m.get_mut("audio_fades")).and_then(|v| v.as_array_mut()) {
            arr.extend(audio_fade_mats);
        }
    }
    if !audio_effect_mats.is_empty() {
        if let Some(arr) = content.get_mut("materials").and_then(|m| m.get_mut("audio_effects")).and_then(|v| v.as_array_mut()) {
            arr.extend(audio_effect_mats);
        }
    }

    let content_str = serde_json::to_string_pretty(&content).map_err(|e| format!("JSON error: {e}"))?;

    fs::write(folder.join("draft_content.json"), &content_str)
        .map_err(|e| format!("Write draft_content error: {e}"))?;
    fs::write(folder.join("draft_info.json"), &content_str)
        .map_err(|e| format!("Write draft_info error: {e}"))?;

    emit_log(app, "[Saved] draft_content.json + draft_info.json");

    let meta = draft_meta::build(&proj_id, &name, total_us, &folder_str, &draft_abs);

    let meta_str = serde_json::to_string_pretty(&meta).map_err(|e| format!("JSON error: {e}"))?;
    fs::write(folder.join("draft_meta_info.json"), &meta_str)
        .map_err(|e| format!("Write draft_meta error: {e}"))?;

    root_meta::insert_entry(&root_abs, &meta).map_err(|e| format!("root_meta error: {e}"))?;

    emit_log(app, "[Saved] draft_meta_info.json + root_meta_info.json + aux files");

    Ok(BuildResult {
        folder: folder_str,
        total_duration_us: total_us,
        media_count: media_files.len(),
        audio_count: audios.len(),
    })
}

#[tauri::command]
pub async fn build_project(app: AppHandle, request: BuildRequest) -> Result<BuildResult, String> {
    build_project_internal(Some(&app), request)
}

/// Sync version for HTTP server (no Tauri AppHandle / events)
pub fn build_project_sync(request: BuildRequest) -> Result<BuildResult, String> {
    build_project_internal(None, request)
}

#[tauri::command]
pub async fn quick_create_local(app: AppHandle, request: QuickCreateLocalRequest) -> Result<BuildResult, String> {
    let detected = crate::commands::scan::auto_detect_inputs(request.paths);

    if detected.media_files.is_empty() {
        return Err("Khong tim thay media trong du lieu dau vao".to_string());
    }

    let build_request = BuildRequest {
        media_files: detected.media_files,
        audio_files: detected.audio_files,
        project_name: request.project_name,
        draft_folder: request.draft_folder,
        default_image_duration_s: request.default_image_duration_s,
        audio_volume: request.audio_volume,
        video_speed: request.video_speed,
        transition_preset: request.transition_preset,
        transition_duration_s: request.transition_duration_s,
        filter_preset: request.filter_preset,
        filter_intensity: request.filter_intensity,
        effect_preset: request.effect_preset,
        animation_in: request.animation_in,
        animation_out: request.animation_out,
        animation_loop: request.animation_loop,
        audio_fade_in_s: request.audio_fade_in_s,
        audio_fade_out_s: request.audio_fade_out_s,
        audio_effect_preset: request.audio_effect_preset,
        srt_file: String::new(),
        bgm_file: request.bgm_file,
        bgm_volume: request.bgm_volume,
    };

    emit_log(
        Some(&app),
        &format!("[QuickLocal] {} media | {} audio", build_request.media_files.len(), build_request.audio_files.len()),
    );

    build_project_internal(Some(&app), build_request)
}

#[tauri::command]
pub async fn quick_create_project_folders(
    app: AppHandle,
    request: QuickCreateProjectFoldersRequest,
) -> Result<BatchBuildResult, String> {
    let mut created = Vec::new();
    let mut skipped = Vec::new();

    for folder in request.folders {
        let detected = crate::commands::scan::auto_detect_inputs(vec![folder.clone()]);

        if detected.media_files.is_empty() {
            skipped.push(format!("{folder} | Khong co media"));
            continue;
        }

        let mut audio_files = if detected.audio_files.is_empty() {
            request.shared_audio_files.clone()
        } else {
            detected.audio_files
        };
        sort_natural(&mut audio_files);

        let folder_name = Path::new(&folder)
            .file_name()
            .map(|value| value.to_string_lossy().to_string())
            .unwrap_or_else(|| "Project".to_string());

        let project_name = if request.project_name_prefix.trim().is_empty() {
            sanitize_project_name(&folder_name)
        } else {
            sanitize_project_name(&format!("{}_{}", request.project_name_prefix.trim(), folder_name))
        };

        emit_log(Some(&app), &format!("[QuickFolder] {folder_name}"));

        let build_request = BuildRequest {
            media_files: detected.media_files,
            audio_files,
            project_name,
            draft_folder: request.draft_folder.clone(),
            default_image_duration_s: request.default_image_duration_s,
            audio_volume: request.audio_volume,
            video_speed: request.video_speed,
            transition_preset: request.transition_preset.clone(),
            transition_duration_s: request.transition_duration_s,
            filter_preset: request.filter_preset.clone(),
            filter_intensity: request.filter_intensity,
            effect_preset: request.effect_preset.clone(),
            animation_in: request.animation_in.clone(),
            animation_out: request.animation_out.clone(),
            animation_loop: request.animation_loop.clone(),
            audio_fade_in_s: request.audio_fade_in_s,
            audio_fade_out_s: request.audio_fade_out_s,
            audio_effect_preset: request.audio_effect_preset.clone(),
            srt_file: String::new(),
            bgm_file: String::new(),
            bgm_volume: 0.5,
        };

        match build_project_internal(Some(&app), build_request) {
            Ok(result) => created.push(result),
            Err(error) => skipped.push(format!("{folder} | {error}")),
        }
    }

    Ok(BatchBuildResult {
        created_count: created.len(),
        skipped_count: skipped.len(),
        created,
        skipped,
    })
}

#[tauri::command]
pub fn get_filters() -> Vec<materials::PresetInfo> {
    materials::list_filter_presets()
}

#[tauri::command]
pub fn get_effects() -> Vec<materials::PresetInfo> {
    materials::list_effect_presets()
}

#[tauri::command]
pub fn get_transitions() -> Vec<materials::PresetInfo> {
    materials::list_transition_presets()
}

#[derive(Serialize)]
pub struct CacheStatusEntry {
    pub key: String,
    pub name: String,
    pub resource_id: String,
    pub cached: bool,
    pub cache_path: String,
    pub category: String,
}

#[tauri::command]
pub fn check_cache_status() -> Vec<CacheStatusEntry> {
    let mut entries = Vec::new();

    // Transitions
    for key in ["blend", "dissolve", "slide-left", "blur", "flash-white", "flash-black", "glitch", "color-dissolve", "slide-up", "zoom-in"] {
        if let Some(preset) = materials::find_transition_preset(key) {
            let cache_path = resolve_effect_cache_path(preset.resource_id);
            entries.push(CacheStatusEntry {
                key: key.to_string(),
                name: preset.name.to_string(),
                resource_id: preset.resource_id.to_string(),
                cached: !cache_path.is_empty(),
                cache_path,
                category: "transition".to_string(),
            });
        }
    }

    // Filters
    for preset in materials::list_filter_presets() {
        if let Some(fp) = materials::find_filter_preset(preset.key) {
            let cache_path = resolve_effect_cache_path(fp.resource_id);
            entries.push(CacheStatusEntry {
                key: fp.key.to_string(),
                name: fp.name.to_string(),
                resource_id: fp.resource_id.to_string(),
                cached: !cache_path.is_empty(),
                cache_path,
                category: "filter".to_string(),
            });
        }
    }

    // Effects
    for preset in materials::list_effect_presets() {
        if let Some(ep) = materials::find_effect_preset(preset.key) {
            let cache_path = resolve_effect_cache_path(ep.resource_id);
            entries.push(CacheStatusEntry {
                key: ep.key.to_string(),
                name: ep.name.to_string(),
                resource_id: ep.resource_id.to_string(),
                cached: !cache_path.is_empty(),
                cache_path,
                category: "effect".to_string(),
            });
        }
    }

    // Animations
    for preset in materials::list_animation_presets() {
        if let Some(ap) = materials::find_animation_preset(preset.key) {
            let cache_path = resolve_effect_cache_path(ap.resource_id);
            entries.push(CacheStatusEntry {
                key: ap.key.to_string(),
                name: ap.name.to_string(),
                resource_id: ap.resource_id.to_string(),
                cached: !cache_path.is_empty(),
                cache_path,
                category: "animation".to_string(),
            });
        }
    }

    entries
}

#[cfg(test)]
mod tests {
    use super::{build_project_internal, compute_video_timing, BuildRequest};
    use serde_json::Value;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_dir() -> PathBuf {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join("test-output")
            .join(format!("build-project-{ts}"))
    }

    #[test]
    fn compute_video_timing_respects_speed_without_audio() {
        let (source, target) = compute_video_timing(12_000_000, None, 1.2);
        assert_eq!(source, 12_000_000);
        assert_eq!(target, 10_000_000);
    }

    #[test]
    fn compute_video_timing_keeps_audio_length_when_possible() {
        let (source, target) = compute_video_timing(12_000_000, Some(5_000_000), 1.2);
        assert_eq!(source, 6_000_000);
        assert_eq!(target, 5_000_000);
    }

    #[test]
    fn build_project_smoke_images_with_auto_materials() {
        let root = unique_test_dir();
        let draft_root = root.join("Projects").join("com.lveditor.draft");
        fs::create_dir_all(&draft_root).expect("create draft root");

        let media_dir = root.join("media");
        fs::create_dir_all(&media_dir).expect("create media dir");

        for index in 1..=2 {
            let image_path = media_dir.join(format!("img{index}.png"));
            let img = image::RgbImage::from_fn(1280, 720, |x, y| {
                let base = (index as u8) * 40;
                image::Rgb([base, (x % 255) as u8, (y % 255) as u8])
            });
            img.save(&image_path).expect("save image");
        }

        let request = BuildRequest {
            media_files: vec![
                media_dir.join("img1.png").to_string_lossy().to_string(),
                media_dir.join("img2.png").to_string_lossy().to_string(),
            ],
            audio_files: vec![],
            project_name: "smoke".to_string(),
            draft_folder: draft_root.to_string_lossy().to_string(),
            default_image_duration_s: 3.0,
            audio_volume: 1.0,
            video_speed: 1.0,
            transition_preset: "blend".to_string(),
            transition_duration_s: 0.5,
            filter_preset: "lofi-ii".to_string(),
            filter_intensity: 1.0,
            effect_preset: "light-glitch".to_string(),
            animation_in: String::new(),
            animation_out: String::new(),
            animation_loop: String::new(),
            audio_fade_in_s: 0.0,
            audio_fade_out_s: 0.0,
            audio_effect_preset: String::new(),
            srt_file: String::new(),
        };

        let result = build_project_internal(None, request).expect("build project");
        let draft_path = PathBuf::from(&result.folder).join("draft_content.json");
        assert!(draft_path.exists(), "draft_content.json should exist");

        let json: Value = serde_json::from_str(&fs::read_to_string(&draft_path).expect("read draft"))
            .expect("parse draft json");

        // Verify speeds materials are populated (2 images = 2 speed entries)
        assert_eq!(json["materials"]["speeds"].as_array().map(|items| items.len()), Some(2));
        // Verify create_time is non-zero
        assert!(json["create_time"].as_u64().unwrap_or(0) > 0);
        assert!(json["update_time"].as_u64().unwrap_or(0) > 0);
        // Verify transitions and effects
        assert_eq!(json["materials"]["transitions"].as_array().map(|items| items.len()), Some(1));
        assert_eq!(json["materials"]["effects"].as_array().map(|items| items.len()), Some(2));
        assert_eq!(json["materials"]["video_effects"].as_array().map(|items| items.len()), Some(2));

        // Verify auxiliary files exist
        let aux_path = PathBuf::from(&result.folder).join("attachment_pc_common.json");
        assert!(aux_path.exists(), "attachment_pc_common.json should exist");
        let agency_path = PathBuf::from(&result.folder).join("draft_agency_config.json");
        assert!(agency_path.exists(), "draft_agency_config.json should exist");
    }
}
