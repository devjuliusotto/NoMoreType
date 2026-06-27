use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ModelMode {
    Fast,
    Quality,
    OfflineComplete,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub mode: ModelMode,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub percent: Option<f32>,
}

impl ModelMode {
    pub fn file_name(self) -> &'static str {
        match self {
            ModelMode::Fast => "ggml-base.bin",
            ModelMode::Quality => "ggml-small.bin",
            ModelMode::OfflineComplete => "ggml-medium.bin",
        }
    }

    fn url(self) -> &'static str {
        match self {
            ModelMode::Fast => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base.bin"
            }
            ModelMode::Quality => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.bin"
            }
            ModelMode::OfflineComplete => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-medium.bin"
            }
        }
    }
}

pub fn model_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    Ok(app.path().app_data_dir()?.join("models"))
}

pub fn model_path(app: &AppHandle, mode: ModelMode) -> anyhow::Result<PathBuf> {
    Ok(model_dir(app)?.join(mode.file_name()))
}

pub async fn download_model<F>(
    app: &AppHandle,
    mode: ModelMode,
    mut on_progress: F,
) -> anyhow::Result<PathBuf>
where
    F: FnMut(DownloadProgress) + Send + 'static,
{
    let target = model_path(app, mode)?;
    if target.exists() {
        return Ok(target);
    }

    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }

    let partial = target.with_extension("bin.part");
    let url = mode.url().to_string();
    let result = tokio::task::spawn_blocking(move || -> anyhow::Result<PathBuf> {
        let mut response = reqwest::blocking::get(url)?.error_for_status()?;
        let total = response.content_length();
        let mut file = fs::File::create(&partial)?;
        let mut downloaded = 0_u64;
        let mut buffer = [0_u8; 64 * 1024];

        loop {
            let read = std::io::Read::read(&mut response, &mut buffer)?;
            if read == 0 {
                break;
            }
            file.write_all(&buffer[..read])?;
            downloaded += read as u64;
            on_progress(DownloadProgress {
                mode,
                downloaded_bytes: downloaded,
                total_bytes: total,
                percent: total.map(|t| downloaded as f32 / t as f32),
            });
        }

        fs::rename(&partial, &target)?;
        Ok(target)
    })
    .await
    .context("model download task failed")??;

    Ok(result)
}

pub fn whisper_binary_hint() -> String {
    match std::env::consts::OS {
        "windows" => "whisper-cli.exe from whisper.cpp".to_string(),
        "macos" => "whisper-cli from whisper.cpp, preferably Metal build".to_string(),
        _ => "whisper-cli from whisper.cpp".to_string(),
    }
}
