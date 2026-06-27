use crate::models::{self, DownloadProgress, ModelMode};
use crate::settings::{AppSettings, ShortcutConfig};
use crate::transcription;
use crate::{shortcuts, text_insertion, AppState};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

#[derive(Debug, Serialize)]
pub struct SystemProfile {
    os: String,
    arch: String,
    cpu_cores: usize,
    recommended_mode: ModelMode,
    whisper_binary_hint: String,
}

#[derive(Debug, Serialize)]
pub struct MicrophoneTest {
    ok: bool,
    device_name: Option<String>,
    sample_rate: Option<u32>,
    message: String,
}

#[tauri::command]
pub fn get_system_profile() -> SystemProfile {
    let cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let recommended_mode = if cores >= 8 {
        ModelMode::Quality
    } else {
        ModelMode::Fast
    };

    SystemProfile {
        os: std::env::consts::OS.to_string(),
        arch: std::env::consts::ARCH.to_string(),
        cpu_cores: cores,
        recommended_mode,
        whisper_binary_hint: models::whisper_binary_hint(),
    }
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> Result<AppSettings, String> {
    let state = app.state::<AppState>();
    let settings = state
        .settings
        .lock()
        .map_err(|e| e.to_string())?
        .settings
        .clone();
    Ok(settings)
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: AppSettings) -> Result<AppSettings, String> {
    let state = app.state::<AppState>();
    let mut store = state.settings.lock().map_err(|e| e.to_string())?;
    store.settings = settings;
    store.save(&app).map_err(|e| e.to_string())?;
    Ok(store.settings.clone())
}

#[tauri::command]
pub fn complete_onboarding(app: AppHandle) -> Result<AppSettings, String> {
    let state = app.state::<AppState>();
    let mut store = state.settings.lock().map_err(|e| e.to_string())?;
    store.settings.onboarding_completed = true;
    store.save(&app).map_err(|e| e.to_string())?;
    Ok(store.settings.clone())
}

#[tauri::command]
pub async fn download_model(app: AppHandle, mode: ModelMode) -> Result<String, String> {
    let progress_app = app.clone();
    models::download_model(&app, mode, move |progress: DownloadProgress| {
        let _ = progress_app.emit("model-download-progress", progress);
    })
    .await
    .map(|p| p.to_string_lossy().to_string())
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn test_microphone() -> MicrophoneTest {
    match crate::audio::AudioRecorder::probe_default_input() {
        Ok(info) => MicrophoneTest {
            ok: true,
            device_name: Some(info.device_name),
            sample_rate: Some(info.sample_rate),
            message: "Microphone ready".to_string(),
        },
        Err(error) => MicrophoneTest {
            ok: false,
            device_name: None,
            sample_rate: None,
            message: error.to_string(),
        },
    }
}

#[tauri::command]
pub fn configure_shortcut(app: AppHandle, shortcut: ShortcutConfig) -> Result<AppSettings, String> {
    shortcuts::register(&app, shortcut.clone()).map_err(|e| e.to_string())?;
    let state = app.state::<AppState>();
    let mut store = state.settings.lock().map_err(|e| e.to_string())?;
    store.settings.shortcut = shortcut;
    store.save(&app).map_err(|e| e.to_string())?;
    Ok(store.settings.clone())
}

#[tauri::command]
pub fn start_push_to_talk(app: AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let sample_path = crate::audio::sample_path(&app).map_err(|e| e.to_string())?;
    let result = state
        .audio
        .lock()
        .map_err(|e| e.to_string())?
        .start(sample_path)
        .map_err(|e| e.to_string());
    result
}

#[tauri::command]
pub async fn stop_push_to_talk(app: AppHandle) -> Result<String, String> {
    let path = {
        let state = app.state::<AppState>();
        let path = state
            .audio
            .lock()
            .map_err(|e| e.to_string())?
            .stop()
            .map_err(|e| e.to_string())?;
        path
    };

    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn transcribe_latest_sample(app: AppHandle) -> Result<String, String> {
    let settings = {
        let state = app.state::<AppState>();
        let settings = state
            .settings
            .lock()
            .map_err(|e| e.to_string())?
            .settings
            .clone();
        settings
    };
    let sample = crate::audio::sample_path(&app).map_err(|e| e.to_string())?;
    transcription::transcribe(&app, &settings, sample)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn insert_text(app: AppHandle, text: String) -> Result<(), String> {
    text_insertion::insert_text(&app, &text).map_err(|e| e.to_string())
}
