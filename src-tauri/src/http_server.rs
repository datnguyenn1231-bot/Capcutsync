/// Embedded HTTP server — serves the same endpoints as Python FastAPI on localhost:30000
/// This allows external tools (Coze, n8n, scripts) to create drafts programmatically.

use axum::{
    extract::Json,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

use crate::commands::local_api;
use crate::commands::build_project;

/// Generic JSON wrapper that converts Result<T, String> → HTTP response
fn ok_or_err<T: serde::Serialize>(result: Result<T, String>) -> impl IntoResponse {
    match result {
        Ok(data) => (StatusCode::OK, Json(json!({ "status": "ok", "data": data }))).into_response(),
        Err(msg) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "status": "error", "message": msg })),
        )
            .into_response(),
    }
}

pub fn build_router() -> Router {
    let cors = CorsLayer::permissive();

    Router::new()
        // ── Health ──
        .route("/", get(health))
        .route("/api/v1/health", get(health))
        // ── Draft management ──
        .route("/api/v1/create_draft", post(h_create_draft))
        .route("/api/v1/save_draft", post(h_save_draft))
        .route("/api/v1/get_draft", post(h_get_draft))
        // ── Media ──
        .route("/api/v1/add_videos", post(h_add_videos))
        .route("/api/v1/add_audios", post(h_add_audios))
        .route("/api/v1/add_images", post(h_add_images))
        .route("/api/v1/add_sticker", post(h_add_sticker))
        // ── Text ──
        .route("/api/v1/add_captions", post(h_add_captions))
        .route("/api/v1/add_text_style", post(h_add_text_style))
        // ── Effects ──
        .route("/api/v1/add_effects", post(h_add_effects))
        .route("/api/v1/add_filters", post(h_add_filters))
        .route("/api/v1/add_masks", post(h_add_masks))
        .route("/api/v1/add_keyframes", post(h_add_keyframes))
        // ── Combo ──
        .route("/api/v1/easy_create_material", post(h_easy_create_material))
        // ── Lookup ──
        .route("/api/v1/get_text_animations", get(h_get_text_animations))
        .route("/api/v1/get_image_animations", get(h_get_image_animations))
        .route("/api/v1/get_text_effects", post(h_get_text_effects))
        .route("/api/v1/search_sticker", post(h_search_sticker))
        // ── Timeline helpers ──
        .route("/api/v1/timelines", post(h_timelines))
        .route("/api/v1/audio_timelines", post(h_audio_timelines))
        .route("/api/v1/audio_infos", post(h_audio_infos))
        .route("/api/v1/imgs_infos", post(h_imgs_infos))
        .route("/api/v1/caption_infos", post(h_caption_infos))
        .route("/api/v1/effect_infos", post(h_effect_infos))
        .route("/api/v1/filter_infos", post(h_filter_infos))
        .route("/api/v1/video_infos", post(h_video_infos))
        .route("/api/v1/keyframes_infos", post(h_keyframes_infos))
        // ── Utilities ──
        .route("/api/v1/get_audio_duration", post(h_get_audio_duration))
        .route("/api/v1/get_url", post(h_get_url))
        .route("/api/v1/str_to_list", post(h_str_to_list))
        .route("/api/v1/str_list_to_objs", post(h_str_list_to_objs))
        .route("/api/v1/objs_to_str_list", post(h_objs_to_str_list))
        // ── Render ──
        .route("/api/v1/gen_video", post(h_gen_video))
        .route("/api/v1/gen_video_status", post(h_gen_video_status))
        .route("/api/v1/gen_video_active_count", get(h_gen_video_active_count))
        // ── Builder endpoints ──
        .route("/api/v1/build_project", post(h_build_project))
        .route("/api/v1/get_filters", get(h_get_filters))
        .route("/api/v1/get_effects", get(h_get_effects))
        .route("/api/v1/get_transitions", get(h_get_transitions))
        .layer(cors)
}

/// Start the HTTP server on port 30000
pub async fn start_server() {
    let app = build_router();
    let addr = "0.0.0.0:30000";
    log::info!("[HTTP] Starting embedded API server on http://localhost:30000");

    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            log::warn!("[HTTP] Cannot bind port 30000: {e} — API server disabled");
            return;
        }
    };

    if let Err(e) = axum::serve(listener, app).await {
        log::error!("[HTTP] Server error: {e}");
    }
}

// ═══════════════════════════════════════════════════════════════
// Handlers — thin wrappers that deserialize JSON and call local_api
// ═══════════════════════════════════════════════════════════════

async fn health() -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "engine": "CapCutSync Rust (Axum)",
        "version": "2.0",
        "endpoints": 39
    }))
}

// ── Draft ──

async fn h_create_draft(Json(req): Json<local_api::CreateDraftRequest>) -> impl IntoResponse {
    ok_or_err(local_api::create_draft(req))
}

async fn h_save_draft(Json(req): Json<local_api::DraftRefRequest>) -> impl IntoResponse {
    ok_or_err(local_api::save_draft(req))
}

async fn h_get_draft(Json(req): Json<local_api::DraftRefRequest>) -> impl IntoResponse {
    ok_or_err(local_api::get_draft(req))
}

// ── Media ──

async fn h_add_videos(Json(req): Json<local_api::AddVideosRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_videos(req))
}

async fn h_add_audios(Json(req): Json<local_api::AddAudiosRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_audios(req))
}

async fn h_add_images(Json(req): Json<local_api::AddImagesRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_images(req))
}

async fn h_add_sticker(Json(req): Json<local_api::AddStickerRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_sticker(req))
}

// ── Text ──

async fn h_add_captions(Json(req): Json<local_api::AddCaptionsRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_captions(req))
}

async fn h_add_text_style(Json(req): Json<local_api::TextStyleRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::add_text_style(req) }))
}

// ── Effects ──

async fn h_add_effects(Json(req): Json<local_api::AddEffectsRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_effects(req))
}

async fn h_add_filters(Json(req): Json<local_api::AddFiltersRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_filters(req))
}

async fn h_add_masks(Json(req): Json<local_api::AddMasksRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_masks(req))
}

async fn h_add_keyframes(Json(req): Json<local_api::AddKeyframesRequest>) -> impl IntoResponse {
    ok_or_err(local_api::add_keyframes(req))
}

// ── Combo ──

async fn h_easy_create_material(Json(req): Json<local_api::EasyCreateMaterialRequest>) -> impl IntoResponse {
    ok_or_err(local_api::easy_create_material(req))
}

// ── Lookup ──

async fn h_get_text_animations() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::get_text_animations() }))
}

async fn h_get_image_animations() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::get_image_animations() }))
}

async fn h_get_text_effects(Json(req): Json<local_api::TextEffectsRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::get_text_effects(req) }))
}

async fn h_search_sticker(Json(req): Json<local_api::SearchStickerRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::search_sticker(req) }))
}

// ── Timeline helpers ──

async fn h_timelines(Json(req): Json<local_api::TimelinesRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::timelines(req) }))
}

async fn h_audio_timelines(Json(req): Json<local_api::AudioTimelinesRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::audio_timelines(req) }))
}

async fn h_audio_infos(Json(req): Json<local_api::AudioInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::audio_infos(req) }))
}

async fn h_imgs_infos(Json(req): Json<local_api::ImageInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::imgs_infos(req) }))
}

async fn h_caption_infos(Json(req): Json<local_api::CaptionInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::caption_infos(req) }))
}

async fn h_effect_infos(Json(req): Json<local_api::EffectInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::effect_infos(req) }))
}

async fn h_filter_infos(Json(req): Json<local_api::FilterInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::filter_infos(req) }))
}

async fn h_video_infos(Json(req): Json<local_api::VideoInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::video_infos(req) }))
}

async fn h_keyframes_infos(Json(req): Json<local_api::KeyframesInfosRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::keyframes_infos(req) }))
}

// ── Utilities ──

async fn h_get_audio_duration(Json(req): Json<local_api::AudioDurationRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::get_audio_duration(req) }))
}

async fn h_get_url(Json(req): Json<local_api::DraftRefRequest>) -> impl IntoResponse {
    ok_or_err(local_api::get_url(req))
}

async fn h_str_to_list(Json(req): Json<local_api::StringListRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::str_to_list(req) }))
}

async fn h_str_list_to_objs(Json(req): Json<local_api::StringListToObjectsRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::str_list_to_objs(req) }))
}

async fn h_objs_to_str_list(Json(req): Json<local_api::ObjectsToStringListRequest>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::objs_to_str_list(req) }))
}

// ── Render ──

async fn h_gen_video(Json(req): Json<local_api::DraftRefRequest>) -> impl IntoResponse {
    ok_or_err(local_api::gen_video(req))
}

async fn h_gen_video_status(Json(req): Json<serde_json::Value>) -> impl IntoResponse {
    let task_id = req.get("task_id").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    Json(json!({ "status": "ok", "data": local_api::gen_video_status(task_id) }))
}

async fn h_gen_video_active_count() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": local_api::gen_video_active_count() }))
}

// ── Builder ──

async fn h_build_project(Json(req): Json<build_project::BuildRequest>) -> impl IntoResponse {
    let result = tokio::task::spawn_blocking(move || {
        crate::commands::build_project::build_project_sync(req)
    }).await;
    match result {
        Ok(inner) => ok_or_err(inner).into_response(),
        Err(e) => ok_or_err::<()>(Err(format!("Task error: {e}"))).into_response(),
    }
}

async fn h_get_filters() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": build_project::get_filters() }))
}

async fn h_get_effects() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": build_project::get_effects() }))
}

async fn h_get_transitions() -> impl IntoResponse {
    Json(json!({ "status": "ok", "data": build_project::get_transitions() }))
}
