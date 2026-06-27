mod audio;
mod commands;
mod models;
mod settings;
mod shortcuts;
mod text_insertion;
mod transcription;
mod tray;

use commands::*;
use settings::SettingsStore;
use std::sync::Mutex;
use tauri::Manager;

pub struct AppState {
    pub audio: Mutex<audio::AudioRecorder>,
    pub settings: Mutex<SettingsStore>,
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            tray::install(app.handle())?;
            let store = SettingsStore::load(app.handle())?;
            let state = AppState {
                audio: Mutex::new(audio::AudioRecorder::default()),
                settings: Mutex::new(store),
            };
            app.manage(state);
            shortcuts::register_default(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_profile,
            get_settings,
            save_settings,
            complete_onboarding,
            download_model,
            test_microphone,
            configure_shortcut,
            start_push_to_talk,
            stop_push_to_talk,
            insert_text,
            transcribe_latest_sample
        ])
        .run(tauri::generate_context!())
        .expect("error while running NoMoreType");
}
