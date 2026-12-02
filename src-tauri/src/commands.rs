//! Discord sayfasindan (remote origin) cagrilabilen komutlar.
//!
//! Sadece bu komutlar `capabilities/discord-remote.json` uzerinden
//! discord.com'a acilir; fs/shell gibi yetkiler kapalidir.

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::config::{AppState, Settings};

#[derive(Serialize)]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub tauri_version: String,
    pub platform: String,
}

/// Arayuzun surum bilgisini gostermesi icin.
#[tauri::command]
pub fn mascord_app_info() -> AppInfo {
    AppInfo {
        name: "Mascord".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        tauri_version: tauri::VERSION.to_string(),
        platform: std::env::consts::OS.to_string(),
    }
}

#[tauri::command]
pub fn mascord_get_settings(state: State<'_, AppState>) -> Settings {
    state.snapshot()
}

#[tauri::command]
pub fn mascord_set_settings(
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    state.save(&settings).map_err(|err| err.to_string())?;
    Ok(state.snapshot())
}

/// Tray'den veya deep link'ten pencereyi one getirmek icin.
#[tauri::command]
pub fn mascord_show_window(app: AppHandle) {
    crate::show_main_window(&app);
}

#[tauri::command]
pub fn mascord_quit(app: AppHandle) {
    app.exit(0);
}
