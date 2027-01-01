#[cfg(target_os = "android")]
mod android;
#[cfg(desktop)]
mod desktop;
mod files;
mod language;
mod links;
#[cfg(desktop)]
mod linked;
#[cfg(desktop)]
mod menu;
#[cfg(desktop)]
mod print;
#[cfg(desktop)]
mod tray;
#[cfg(desktop)]
mod updates;

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

#[cfg(desktop)]
pub(crate) use desktop::*;

pub(crate) const MAIN_WINDOW: &str = "main";

/// Everything native reaches the page through this one event.
pub(crate) fn host_action(app: &AppHandle, action: &str, data: Value) {
    let _ = app.emit_to(
        MAIN_WINDOW,
        "host-action",
        json!({ "action": action, "data": data }),
    );
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(desktop)]
    desktop::start();
    #[cfg(target_os = "android")]
    android::start();
}
