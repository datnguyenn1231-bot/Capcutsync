#![recursion_limit = "512"]

mod capcut;
mod commands;
mod media;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::scan::scan_media,
            commands::scan::scan_audio,
            commands::scan::auto_detect_inputs,
            commands::scan::detect_projects,
            commands::build_project::build_project,
            commands::build_project::quick_create_local,
            commands::build_project::quick_create_project_folders,
            commands::build_project::get_filters,
            commands::build_project::get_effects,
            commands::build_project::get_transitions,
            commands::local_api::create_draft,
            commands::local_api::save_draft,
            commands::local_api::get_draft,
            commands::local_api::add_videos,
            commands::local_api::add_audios,
            commands::local_api::add_images,
            commands::local_api::add_sticker,
            commands::local_api::add_captions,
            commands::local_api::add_effects,
            commands::local_api::add_filters,
            commands::local_api::add_masks,
            commands::local_api::add_keyframes,
            commands::local_api::add_text_style,
            commands::local_api::easy_create_material,
            commands::local_api::get_text_animations,
            commands::local_api::get_image_animations,
            commands::local_api::get_text_effects,
            commands::local_api::search_sticker,
            commands::local_api::timelines,
            commands::local_api::audio_timelines,
            commands::local_api::audio_infos,
            commands::local_api::imgs_infos,
            commands::local_api::caption_infos,
            commands::local_api::effect_infos,
            commands::local_api::filter_infos,
            commands::local_api::keyframes_infos,
            commands::local_api::video_infos,
            commands::local_api::get_audio_duration,
            commands::local_api::get_url,
            commands::local_api::str_to_list,
            commands::local_api::str_list_to_objs,
            commands::local_api::objs_to_str_list,
            commands::local_api::gen_video,
            commands::local_api::gen_video_status,
            commands::local_api::gen_video_active_count,
            commands::repair::repair_all,
            commands::auto_export::auto_export,
            commands::auto_export::cancel_export,
            commands::auto_export::shutdown_system,
            commands::auto_export::cancel_shutdown,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
