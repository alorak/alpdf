mod files;
mod menu;
mod tray;

use std::time::Duration;

use serde_json::{json, Value};
#[cfg(target_os = "macos")]
use tauri::RunEvent;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_window_state::StateFlags;

pub(crate) const MAIN_WINDOW: &str = "main";

/// Everything native reaches the page through this one event.
pub(crate) fn host_action(app: &AppHandle, action: &str, data: Value) {
    let _ = app.emit_to(
        MAIN_WINDOW,
        "host-action",
        json!({ "action": action, "data": data }),
    );
}

pub(crate) fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Closing the window keeps the app running, as is usual on the Mac.
pub(crate) fn hide_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if window.is_fullscreen().unwrap_or(false) {
        // Hiding a full screen window directly leaves an empty black Space.
        let _ = window.set_fullscreen(false);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(900));
            let _ = window.hide();
        });
    } else {
        let _ = window.hide();
    }
}

/// Let the page store the last reading position first, but never hang on it.
pub(crate) fn request_quit(app: &AppHandle) {
    host_action(app, "quit", Value::Null);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(3));
        app.exit(0);
    });
}

#[tauri::command]
fn quit_now(app: AppHandle) {
    app.exit(0);
}

pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // A window hidden at quit must still appear on the next launch.
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE)
                .build(),
        )
        .manage(files::OpenedFiles::default())
        .manage(files::Saves::default())
        .manage(tray::TrayRecents::default())
        .invoke_handler(tauri::generate_handler![
            files::take_opened_files,
            files::read_opened_file,
            files::save_begin,
            files::save_write,
            files::save_finish,
            files::save_cancel,
            tray::set_recents,
            quit_now
        ])
        .setup(|app| {
            files::remove_stale_saves(app.handle());
            app.set_menu(menu::build(app.handle())?)?;
            tray::create(app.handle())?;
            // macOS delivers files as an event; elsewhere they are arguments.
            #[cfg(not(target_os = "macos"))]
            files::open(
                app.handle(),
                std::env::args_os().skip(1).map(Into::into).collect(),
                true,
            );
            Ok(())
        })
        // Menu bar and tray entries both arrive here.
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if !tray::handle(app, id) {
                menu::handle(app, id);
            }
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                hide_window(window.app_handle());
            }
        })
        .build(tauri::generate_context!())
        .expect("alpdf could not start");

    app.run(|_app, _event| match _event {
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            let paths = urls
                .iter()
                .filter_map(|url| url.to_file_path().ok())
                .collect();
            files::open(_app, paths, true);
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_window(_app),
        _ => {}
    });
}
