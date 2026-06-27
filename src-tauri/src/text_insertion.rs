use anyhow::Context;
use std::process::Command;
use tauri::AppHandle;
use tauri_plugin_clipboard_manager::ClipboardExt;

pub fn insert_text(app: &AppHandle, text: &str) -> anyhow::Result<()> {
    app.clipboard().write_text(text.to_string())?;
    paste_from_clipboard().context("paste clipboard into active app")?;
    Ok(())
}

fn paste_from_clipboard() -> anyhow::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^v')",
            ])
            .status()?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args(["-e", "tell application \"System Events\" to keystroke \"v\" using command down"])
            .status()?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("sh")
            .args(["-c", "command -v xdotool >/dev/null && xdotool key ctrl+v || true"])
            .status()?;
    }

    Ok(())
}
