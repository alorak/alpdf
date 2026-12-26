//! The start of the Android app and what works differently there: files are
//! addresses that belong to other apps, and printing goes through the system.

use std::{fs, path::Path};

use alpdf_android::HostExt;
use serde_json::Value;
use tauri::{AppHandle, Manager, RunEvent, State, Url};
use tauri_plugin_dialog::FilePath;
use tauri_plugin_fs::{FsExt, OpenOptions};

use crate::{
    files::{self, OpenedFiles, Saves},
    host_action, language,
    language::{fill, t},
    links,
};

pub fn start() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(alpdf_android::init())
        .plugin(links::guard())
        .manage(OpenedFiles::default())
        .manage(Saves::default())
        .invoke_handler(tauri::generate_handler![
            files::take_opened_files,
            files::read_opened_part,
            files::save_begin,
            files::save_write_text,
            files::save_finish,
            files::save_cancel,
            links::open_url,
            language::set_language,
            print_begin,
            print_finish,
            set_appearance,
            set_immersive
        ])
        .setup(|app| {
            files::remove_stale_saves(app.handle());
            language::restore(app.handle());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("alpdf could not start")
        .run(|app, event| {
            if let RunEvent::Opened { urls } = event {
                // The answers come from the main thread, so do not wait on it.
                let app = app.clone();
                std::thread::spawn(move || open(&app, urls));
            }
        });
}

/// PDFs opened with or shared to alpdf from another app.
fn open(app: &AppHandle, urls: Vec<Url>) {
    let mut added = false;
    for url in urls.into_iter().filter(|url| url.scheme() == "content") {
        let Ok(about) = app.host().describe(url.as_str()) else {
            continue;
        };
        if about.already_opened || !about.is_pdf() {
            continue;
        }
        let mut options = OpenOptions::new();
        options.read(true);
        match app.fs().open(FilePath::Url(url), options) {
            Ok(file) => {
                app.state::<OpenedFiles>().add(about.file_name(), file);
                added = true;
            }
            Err(error) => eprintln!("Opening a file from another app failed: {error}"),
        }
    }
    if added {
        host_action(app, "open-files", Value::Null);
    }
}

/// Copy a completed file to the place the user has chosen.
pub fn deliver(app: &AppHandle, staged: &Path, target: Option<&FilePath>) -> Result<(), String> {
    let target = target.ok_or(t("The file being saved was not found."))?;
    let mut options = OpenOptions::new();
    options.write(true).truncate(true);
    let copy = || {
        let mut output = app.fs().open(target.clone(), options)?;
        std::io::copy(&mut fs::File::open(staged)?, &mut output)?;
        output.sync_all()
    };
    copy().map_err(|error: std::io::Error| fill("The file could not be written: {0}", &[&error]))
}

/// Android cannot print a PDF it has no password for.
#[tauri::command]
fn print_begin(app: AppHandle, state: State<'_, Saves>, locked: bool) -> Result<u32, String> {
    if locked {
        return Err(t("The PDF is password protected.").into());
    }
    files::stage(&app, &state, None)
}

#[tauri::command(async)]
fn print_finish(
    app: AppHandle,
    state: State<'_, Saves>,
    id: u32,
    size: u64,
    name: String,
) -> Result<(), String> {
    let save = state.take(id)?;
    files::complete(&save, size)?;
    // Printing continues after this; the file goes away with the next start.
    app.host().print(&save.staged, &name)
}

/// The bars of the system take the colours of the page.
#[tauri::command(async)]
fn set_appearance(app: AppHandle, dark: bool, color: String) -> Result<(), String> {
    app.host().set_appearance(dark, &color)
}

/// A presentation fills the whole screen.
#[tauri::command(async)]
fn set_immersive(app: AppHandle, on: bool) -> Result<(), String> {
    app.host().set_immersive(on)
}
