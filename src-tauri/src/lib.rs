//! Mascord cekirdegi.
//!
//! Discord'u isletim sisteminin webview'inde acar (Tauri), sayfaya
//! `injected/mascord.js` bootstrap'ini enjekte eder ve tray/pencere/ayar
//! islerini Rust tarafinda yurutur.

mod commands;
mod config;
mod injection;
mod tray;

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};

/// Mascord'un actigi ana adres.
pub const DISCORD_URL: &str = "https://discord.com/app";

/// Ana pencereyi gosterir, yoksa olusturur; tray ve enjeksiyon tarafindan kullanilir.
pub fn show_main_window(app: &AppHandle) {
    match app.get_webview_window("main") {
        Some(window) => {
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
        None => {
            let _ = create_main_window(app);
        }
    }
}

/// Discord'u barindiran ana pencereyi olusturur.
fn create_main_window(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let url = DISCORD_URL
        .parse()
        .expect("DISCORD_URL gecerli bir adres olmali");

    WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
        .title("Mascord")
        .inner_size(1280.0, 800.0)
        .min_inner_size(900.0, 540.0)
        .resizable(true)
        .center()
        .initialization_script(injection::BOOTSTRAP)
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::mascord_app_info,
            commands::mascord_get_settings,
            commands::mascord_set_settings,
            commands::mascord_show_window,
            commands::mascord_quit,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            config::init(&handle)?;

            let settings = config::settings(&handle);
            if settings.tray_enabled {
                tray::create(&handle)?;
            }

            let window = create_main_window(&handle)?;
            if settings.start_minimized {
                window.hide()?;
            }

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle();
                if config::settings(app).close_to_tray {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("Mascord baslatilamadi");
}
