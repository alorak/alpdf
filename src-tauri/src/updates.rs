use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};

use serde_json::{json, Value};
use tauri::{async_runtime::block_on, AppHandle, Manager, Url, Wry};
use tauri_plugin_dialog::{
    DialogExt, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind,
};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{
    host_action,
    language::{fill, t},
    links, show_window, MAIN_WINDOW,
};

/// Set while building a release. Builds without the key do not look for updates.
const PUBLIC_KEY: Option<&str> = option_env!("ALPDF_UPDATER_PUBKEY");
const ENDPOINT: Option<&str> = option_env!("ALPDF_UPDATER_ENDPOINT");
const RELEASES: &str = "https://github.com/alorak/alpdf/releases/latest/download/latest.json";
const DOWNLOAD_PAGE: &str = "https://github.com/alorak/alpdf/releases/latest";

/// Every release lists the Mac. Releases made before Windows and Linux could
/// update themselves list nothing else, and neither does a release built
/// without the update key; there the app only says that there is a new version
/// and opens the download page.
const LISTED_TARGET: &str = "darwin-aarch64";
/// Time for the page to store the reading position before the installer runs.
/// On Windows the installer ends this process at once.
const SAVE_BEFORE_INSTALL: Duration = Duration::from_millis(1500);

const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_secs(12 * 60 * 60);

#[derive(Default)]
pub struct Updates {
    running: AtomicBool,
    /// Not offered again by the automatic check until the next launch.
    postponed: Mutex<Option<String>>,
}

fn configured(value: Option<&'static str>) -> Option<&'static str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

pub fn public_key() -> Option<&'static str> {
    configured(PUBLIC_KEY)
}

/// Look for a new version shortly after launch and twice a day while running.
pub fn watch(app: &AppHandle) {
    if public_key().is_none() {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST_CHECK);
        loop {
            check(&app, false);
            std::thread::sleep(CHECK_EVERY);
        }
    });
}

/// "Check for Updates…" also reports when there is nothing to do.
pub fn check_from_menu(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || check(&app, true));
}

/// The button in Help → About, which waits for the end of the check.
#[tauri::command]
pub async fn check_for_updates(app: AppHandle) {
    let _ = tauri::async_runtime::spawn_blocking(move || check(&app, true)).await;
}

/// Blocks its thread while waiting for the network and for answers.
fn check(app: &AppHandle, manual: bool) {
    let state = app.state::<Updates>();
    if state.running.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Err(problem) = run(app, manual) {
        eprintln!("Update failed: {problem}");
        // A failed background check (for example without internet) stays silent.
        if manual || problem.accepted {
            inform(
                app,
                t("Could not update"),
                &problem.text,
                MessageDialogKind::Warning,
            );
        }
    }
    state.running.store(false, Ordering::SeqCst);
}

struct Problem {
    text: String,
    accepted: bool,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.text)
    }
}

fn run(app: &AppHandle, manual: bool) -> Result<(), Problem> {
    let before = |error: tauri_plugin_updater::Error| Problem {
        text: format!(
            "{}\n\n{error}",
            t("Could not check for a new version. Check your internet connection.")
        ),
        accepted: false,
    };
    let after = |error: tauri_plugin_updater::Error| Problem {
        text: format!(
            "{}\n\n{error}",
            t("The new version could not be installed; the current one keeps working.")
        ),
        accepted: true,
    };
    let endpoint =
        Url::parse(configured(ENDPOINT).unwrap_or(RELEASES)).expect("valid update address");
    let updater = |target: Option<&str>| {
        let mut builder = app.updater_builder();
        if let Some(target) = target {
            builder = builder.target(target);
        }
        builder
            .endpoints(vec![endpoint.clone()])
            .and_then(|builder| builder.build())
    };
    let checked = block_on(updater(None).map_err(before)?.check());
    let (found, installable) = match checked {
        Err(tauri_plugin_updater::Error::TargetNotFound(_))
        | Err(tauri_plugin_updater::Error::TargetsNotFound(_)) => {
            let listed = block_on(updater(Some(LISTED_TARGET)).map_err(before)?.check());
            (listed.map_err(before)?, false)
        }
        other => (other.map_err(before)?, true),
    };
    let Some(update) = found else {
        if manual {
            let version = &app.package_info().version;
            let text = fill("You have the latest version ({0}).", &[version]);
            inform(
                app,
                t("alpdf is up to date"),
                &text,
                MessageDialogKind::Info,
            );
        }
        return Ok(());
    };
    let state = app.state::<Updates>();
    if !manual && state.postponed.lock().unwrap().as_deref() == Some(&update.version) {
        return Ok(());
    }
    if !installable {
        return offer_download(app, manual, &update);
    }
    if cfg!(target_os = "macos") && std::env::current_exe().is_ok_and(|path| !is_installed(&path)) {
        let text = t("There is a new version, but alpdf cannot be updated where it is now. Move alpdf to the Applications folder and open it again.");
        return Err(Problem {
            text: text.into(),
            accepted: manual,
        });
    }

    let text = question(
        &update.current_version,
        &update.version,
        update.body.as_deref(),
    );
    let accepted = message(app, text)
        .title(t("A new version is ready"))
        .buttons(MessageDialogButtons::OkCancelCustom(
            t("Update and Restart").into(),
            t("Later").into(),
        ))
        .blocking_show();
    if !accepted {
        *state.postponed.lock().unwrap() = Some(update.version.clone());
        return Ok(());
    }

    let notify = |text: String| host_action(app, "notify", json!(text));
    let mut received = 0u64;
    let mut shown = 0u64;
    // The signature is verified here, before anything on disk changes.
    let bytes = block_on(update.download(
        |chunk, total| {
            received += chunk as u64;
            let percent = total.map_or(0, |total| 100 * received / total.max(1));
            if percent >= shown {
                notify(fill("Downloading update: {0}%", &[&percent]));
                shown = percent + 10;
            }
        },
        || {},
    ))
    .map_err(after)?;
    host_action(app, "flush", Value::Null);
    std::thread::sleep(SAVE_BEFORE_INSTALL);
    // Linux asks for the password of the computer to install a deb or rpm package.
    update.install(bytes).map_err(after)?;
    restart(app);
    Ok(())
}

/// A short notice after the automatic check, once per launch; a question when asked for.
fn offer_download(app: &AppHandle, manual: bool, update: &Update) -> Result<(), Problem> {
    if !manual {
        let text = fill(
            "alpdf {0} is available. You can download it from Help → About.",
            &[&update.version],
        );
        host_action(app, "notify", json!(text));
        let state = app.state::<Updates>();
        *state.postponed.lock().unwrap() = Some(update.version.clone());
        return Ok(());
    }
    let text = question(
        &update.current_version,
        &update.version,
        update.body.as_deref(),
    );
    let accepted = message(app, text)
        .title(t("A new version is ready"))
        .buttons(MessageDialogButtons::OkCancelCustom(
            t("Download").into(),
            t("Later").into(),
        ))
        .blocking_show();
    if accepted {
        links::open_url(app.clone(), DOWNLOAD_PAGE.into()).map_err(|text| Problem {
            text,
            accepted: true,
        })?;
    }
    Ok(())
}

fn restart(app: &AppHandle) {
    // The page stores the reading position and then asks for the restart itself.
    host_action(app, "restart", Value::Null);
    std::thread::sleep(Duration::from_secs(3));
    app.request_restart();
}

#[tauri::command]
pub fn restart_now(app: AppHandle) {
    app.request_restart();
}

/// macOS runs a download opened in place from a read-only disk image or copy.
fn is_installed(executable: &Path) -> bool {
    let path = executable.to_string_lossy();
    !path.starts_with("/Volumes/") && !path.contains("/AppTranslocation/")
}

fn question(current: &str, new: &str, notes: Option<&str>) -> String {
    let mut text = fill("alpdf {0} is available. You have {1}.", &[&new, &current]);
    let notes = notes.unwrap_or_default().trim();
    if !notes.is_empty() {
        let short: String = notes.chars().take(500).collect();
        text.push_str("\n\n");
        text.push_str(short.trim_end());
        if notes.chars().count() > 500 {
            text.push('…');
        }
    }
    text
}

/// Attached to the window; on its own only while the app is hidden in the background.
fn message(app: &AppHandle, text: impl Into<String>) -> MessageDialogBuilder<Wry> {
    let dialog = app.dialog().message(text);
    match app.get_webview_window(MAIN_WINDOW) {
        Some(window) if window.is_visible().unwrap_or(false) => dialog.parent(&window),
        _ => dialog,
    }
}

fn inform(app: &AppHandle, title: &str, text: &str, kind: MessageDialogKind) {
    show_window(app);
    message(app, text).title(title).kind(kind).blocking_show();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unset_build_variables_disable_updates() {
        assert_eq!(configured(None), None);
        assert_eq!(configured(Some("")), None);
        assert_eq!(configured(Some(" key\n")), Some("key"));
        assert!(Url::parse(RELEASES).is_ok() && Url::parse(DOWNLOAD_PAGE).is_ok());
    }

    #[test]
    fn read_only_locations_are_not_updated() {
        assert!(is_installed(Path::new(
            "/Applications/alpdf.app/Contents/MacOS/alpdf"
        )));
        assert!(!is_installed(Path::new(
            "/Volumes/alpdf/alpdf.app/Contents/MacOS/alpdf"
        )));
        assert!(!is_installed(Path::new(
            "/private/var/folders/x/AppTranslocation/1/d/alpdf.app/Contents/MacOS/alpdf"
        )));
    }

    #[test]
    fn long_release_notes_are_shortened() {
        assert_eq!(
            question("0.1.0", "0.2.0", Some(" ")),
            "alpdf 0.2.0 is available. You have 0.1.0."
        );
        let long = question("0.1.0", "0.2.0", Some(&"ş".repeat(900)));
        assert!(long.ends_with('…') && long.chars().count() < 560);
    }
}
