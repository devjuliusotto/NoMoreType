use anyhow::Context;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutConfig {
    pub accelerator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub onboarding_completed: bool,
    pub mode: crate::models::ModelMode,
    pub shortcut: ShortcutConfig,
    pub whisper_binary_path: Option<String>,
    pub auto_insert: bool,
    pub correction_enabled: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            mode: crate::models::ModelMode::Fast,
            shortcut: ShortcutConfig {
                accelerator: "Ctrl+Space".to_string(),
            },
            whisper_binary_path: None,
            auto_insert: true,
            correction_enabled: false,
        }
    }
}

pub struct SettingsStore {
    pub settings: AppSettings,
    path: PathBuf,
}

impl SettingsStore {
    pub fn load(app: &AppHandle) -> anyhow::Result<Self> {
        let path = settings_path(app)?;
        if !path.exists() {
            return Ok(Self {
                settings: AppSettings::default(),
                path,
            });
        }

        let bytes = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        let settings = serde_json::from_slice(&bytes).unwrap_or_default();
        Ok(Self { settings, path })
    }

    pub fn save(&self, _app: &AppHandle) -> anyhow::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_vec_pretty(&self.settings)?;
        fs::write(&self.path, json)?;
        Ok(())
    }
}

fn settings_path(app: &AppHandle) -> anyhow::Result<PathBuf> {
    Ok(app.path().app_config_dir()?.join("settings.json"))
}
