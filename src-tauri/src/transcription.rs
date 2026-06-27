use crate::models;
use crate::settings::AppSettings;
use anyhow::{anyhow, Context};
use std::path::PathBuf;
use std::process::Command;
use tauri::AppHandle;

pub async fn transcribe(
    app: &AppHandle,
    settings: &AppSettings,
    sample_path: PathBuf,
) -> anyhow::Result<String> {
    let model_path = models::model_path(app, settings.mode)?;
    let binary = settings
        .whisper_binary_path
        .clone()
        .or_else(|| find_whisper_binary());

    let Some(binary) = binary else {
        // MVP stub: keeps the app usable before the bundled whisper.cpp binary is added.
        // Replace by packaging whisper-cli per OS and storing its path in settings.
        return Ok("Texto transcrito localmente aparecera aqui quando o whisper.cpp estiver configurado.".to_string());
    };

    if !model_path.exists() {
        return Err(anyhow!(
            "Model not found at {}. Download a model first.",
            model_path.display()
        ));
    }

    let output = tokio::task::spawn_blocking(move || {
        Command::new(binary)
            .arg("-m")
            .arg(model_path)
            .arg("-f")
            .arg(sample_path)
            .arg("-nt")
            .arg("-otxt")
            .output()
    })
    .await
    .context("whisper task failed")??;

    if !output.status.success() {
        return Err(anyhow!(
            "whisper.cpp failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if stdout.is_empty() {
        Ok("".to_string())
    } else {
        Ok(stdout)
    }
}

fn find_whisper_binary() -> Option<String> {
    let file_name = if cfg!(target_os = "windows") {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    };

    std::env::var_os("PATH").and_then(|path| {
        std::env::split_paths(&path)
            .map(|dir| dir.join(file_name))
            .find(|candidate| candidate.exists())
            .map(|candidate| candidate.to_string_lossy().to_string())
    })
}
