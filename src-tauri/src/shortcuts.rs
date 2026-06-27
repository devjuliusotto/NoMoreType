use crate::settings::ShortcutConfig;
use tauri::{AppHandle, Emitter};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub fn register_default(app: &AppHandle) -> anyhow::Result<()> {
    register(
        app,
        ShortcutConfig {
            accelerator: "Ctrl+Space".to_string(),
        },
    )
}

pub fn register(app: &AppHandle, shortcut: ShortcutConfig) -> anyhow::Result<()> {
    let manager = app.global_shortcut();
    manager.unregister_all()?;

    let accelerator = shortcut.accelerator.clone();
    manager.on_shortcut(accelerator.as_str(), move |app, _shortcut, event| {
        let event_name = match event.state() {
            ShortcutState::Pressed => "push-to-talk-pressed",
            ShortcutState::Released => "push-to-talk-released",
        };
        let _ = app.emit(event_name, ());
    })?;

    Ok(())
}
