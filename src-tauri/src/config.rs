use std::fs;
use std::io;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// Mascord'un kullanici ayarlari (`%APPDATA%/app.mascord.desktop/settings.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Pencere kapatilinca uygulama tray'de kalsin.
    pub close_to_tray: bool,
    /// Uygulama tray'de baslasin (pencere gizli).
    pub start_minimized: bool,
    /// Sistem tepsisi ikonu olusturulsun.
    pub tray_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            close_to_tray: true,
            start_minimized: false,
            tray_enabled: true,
        }
    }
}

pub struct AppState {
    settings: Mutex<Settings>,
    path: PathBuf,
}

impl AppState {
    pub fn snapshot(&self) -> Settings {
        match self.settings.lock() {
            Ok(guard) => guard.clone(),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self, next: &Settings) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = serde_json::to_string_pretty(next).map_err(io::Error::other)?;
        fs::write(&self.path, body)?;
        if let Ok(mut guard) = self.settings.lock() {
            *guard = next.clone();
        }
        Ok(())
    }
}

/// Ayarlari diskten okur ve uygulama durumuna kaydeder.
pub fn init(app: &AppHandle) -> io::Result<()> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|err| io::Error::other(err.to_string()))?;
    let path = dir.join("settings.json");

    let settings = fs::read_to_string(&path)
        .ok()
        .and_then(|body| serde_json::from_str::<Settings>(&body).ok())
        .unwrap_or_default();

    app.manage(AppState {
        settings: Mutex::new(settings),
        path,
    });

    Ok(())
}

/// Gecerli ayarlarin kopyasi.
pub fn settings(app: &AppHandle) -> Settings {
    app.state::<AppState>().snapshot()
}
