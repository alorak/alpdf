//! The window, the way out and the start of the Mac, Windows and Linux app.

use std::time::{Duration, Instant};

use serde_json::Value;
#[cfg(target_os = "macos")]
use tauri::RunEvent;
use tauri::{AppHandle, Manager, Theme, WebviewWindow, WindowEvent};
use tauri_plugin_window_state::StateFlags;

use crate::{
    files, host_action, language, linked, links, menu, print, tray, updates, MAIN_WINDOW,
};

pub(crate) fn show_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// On macOS closing the window keeps the app running, as Mac apps do: the Dock
/// icon and the menu bar icon bring it back. On Windows and Linux closing the
/// only window ends the app, after the page has stored the reading position.
pub(crate) fn close_window(app: &AppHandle) {
    hide_window(app);
    #[cfg(not(target_os = "macos"))]
    request_quit(app);
}

fn hide_window(app: &AppHandle) {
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

/// macOS has its own full screen menu entry; elsewhere there is none.
#[cfg(not(target_os = "macos"))]
pub(crate) fn toggle_fullscreen(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        let _ = window.set_fullscreen(!window.is_fullscreen().unwrap_or(false));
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

/// Works even when the page itself no longer responds.
pub(crate) fn reload(app: &AppHandle) {
    show_window(app);
    host_action(app, "flush", Value::Null);
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(400));
        if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
            let _ = window.reload();
        }
    });
}

/// Whether to bring the page back after macOS ended its process. A PDF that
/// crashes the page every time must not turn into an endless reload loop.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn may_recover(crashes: &mut Vec<Instant>, now: Instant) -> bool {
    crashes.retain(|earlier| now.duration_since(*earlier) < Duration::from_secs(60));
    crashes.push(now);
    crashes.len() <= 3
}

/// Anything but an explicit choice follows the system.
fn theme_from(choice: &str) -> Option<Theme> {
    match choice {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    }
}

#[tauri::command]
fn set_theme(window: WebviewWindow, choice: String) -> Result<(), String> {
    window
        .set_theme(theme_from(&choice))
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn is_fullscreen(window: WebviewWindow) -> bool {
    window.is_fullscreen().unwrap_or(false)
}

/// Some menu shortcuts reach the page first, which passes them back here.
#[tauri::command]
fn menu_action(app: AppHandle, action: String) {
    menu::handle(&app, &format!("menu:{action}"));
}

#[tauri::command]
fn quit_now(app: AppHandle) {
    app.exit(0);
}

pub(crate) fn start() {
    let builder = tauri::Builder::default();
    // Under memory pressure macOS ends the page process, which leaves a blank window.
    #[cfg(target_os = "macos")]
    let builder = {
        let crashes = std::sync::Mutex::new(Vec::new());
        builder.on_web_content_process_terminate(move |webview| {
            if may_recover(&mut crashes.lock().unwrap(), Instant::now()) {
                let _ = webview.reload();
            }
        })
    };
    // Two processes would write to the same archive, so a second launch only
    // passes its files to the first one. This has to be the first plugin.
    // macOS reuses the running app by itself, except for another copy of it.
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, folder| {
        show_window(app);
        files::open(
            app,
            files::from_arguments(args.into_iter().skip(1).map(Into::into), folder.as_ref()),
        );
    }));
    let app = builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_window_state::Builder::default()
                // A window hidden at quit must still appear on the next launch.
                .with_state_flags(StateFlags::all() & !StateFlags::VISIBLE)
                .build(),
        )
        .manage(files::OpenedFiles::default())
        .manage(files::Saves::default())
        .manage(linked::LinkedFiles::default())
        .manage(tray::TrayRecents::default())
        .manage(updates::Updates::default())
        .plugin(links::guard())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_updater::Builder::new()
                .pubkey(updates::public_key().unwrap_or_default())
                .build(),
        )
        .invoke_handler(tauri::generate_handler![
            files::take_opened_files,
            files::read_opened_file,
            files::save_begin,
            files::save_write,
            files::save_finish,
            files::save_cancel,
            linked::linked_file_modified,
            linked::read_linked_file,
            linked::locate_linked_file,
            linked::keep_linked_files,
            tray::set_recents,
            links::open_url,
            print::print_pdf,
            updates::restart_now,
            updates::check_for_updates,
            language::set_language,
            set_theme,
            is_fullscreen,
            menu_action,
            quit_now
        ])
        .setup(|app| {
            files::remove_stale_saves(app.handle());
            language::restore(app.handle());
            app.set_menu(menu::build(app.handle())?)?;
            tray::create(app.handle())?;
            updates::watch(app.handle());
            // macOS delivers files as an event; elsewhere they are arguments.
            #[cfg(not(target_os = "macos"))]
            files::open(
                app.handle(),
                files::from_arguments(
                    std::env::args_os().skip(1),
                    &std::env::current_dir().unwrap_or_default(),
                ),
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
                close_window(window.app_handle());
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
            files::open(_app, paths);
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => show_window(_app),
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_stops_after_repeated_crashes_and_resumes_later() {
        let start = Instant::now();
        let after = |seconds| start + Duration::from_secs(seconds);
        let mut crashes = Vec::new();
        assert!(may_recover(&mut crashes, after(0)));
        assert!(may_recover(&mut crashes, after(5)));
        assert!(may_recover(&mut crashes, after(10)));
        assert!(!may_recover(&mut crashes, after(15)));
        assert!(may_recover(&mut crashes, after(90)));
    }
}
