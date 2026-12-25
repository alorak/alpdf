use std::{
    collections::HashMap,
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU32, Ordering},
        Mutex,
    },
};

use serde::Serialize;
use serde_json::Value;
use tauri::{
    ipc::{InvokeBody, Request, Response},
    AppHandle, Manager, State, WebviewWindow,
};
use tauri_plugin_dialog::DialogExt;

use crate::{
    host_action,
    language::{fill, t},
    show_window,
};

static NEXT_ID: AtomicU32 = AtomicU32::new(1);

fn next_id() -> u32 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

// ---- Opening -------------------------------------------------------------

/// PDFs chosen by the user outside the page. The page only receives ids, so it
/// can never ask for a path of its own.
#[derive(Default)]
pub struct OpenedFiles {
    waiting: Mutex<Vec<OpenedFile>>,
    paths: Mutex<HashMap<u32, PathBuf>>,
}

#[derive(Clone, Serialize)]
pub struct OpenedFile {
    id: u32,
    name: String,
    /// From Finder or another file manager: must not replace the PDF of the active workspace.
    external: bool,
}

fn is_pdf(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        && path.is_file()
}

/// Files named on the command line. Relative names belong to the folder the
/// command was run in, which is not the folder of an app that already runs.
#[cfg(not(target_os = "macos"))]
pub fn from_arguments(
    arguments: impl Iterator<Item = std::ffi::OsString>,
    folder: &Path,
) -> Vec<PathBuf> {
    arguments.map(|argument| folder.join(argument)).collect()
}

pub fn open(app: &AppHandle, paths: Vec<PathBuf>, external: bool) {
    let state = app.state::<OpenedFiles>();
    let mut added = false;
    for path in paths.into_iter().filter(|path| is_pdf(path)) {
        let id = next_id();
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        state.paths.lock().unwrap().insert(id, path);
        state
            .waiting
            .lock()
            .unwrap()
            .push(OpenedFile { id, name, external });
        added = true;
    }
    if added {
        show_window(app);
        host_action(app, "open-files", Value::Null);
    }
}

/// "Open PDF…" from the menu. The page cannot open its own file picker without a
/// click inside the page, so the panel is native.
pub fn pick(app: &AppHandle) {
    show_window(app);
    let mut dialog = app.dialog().file().add_filter("PDF", &["pdf"]);
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        dialog = dialog.set_parent(&window);
    }
    let app = app.clone();
    dialog.pick_file(move |chosen| {
        if let Some(path) = chosen.and_then(|file| file.into_path().ok()) {
            open(&app, vec![path], false);
        }
    });
}

#[tauri::command]
pub fn take_opened_files(state: State<'_, OpenedFiles>) -> Vec<OpenedFile> {
    std::mem::take(&mut *state.waiting.lock().unwrap())
}

#[tauri::command(async)]
pub fn read_opened_file(state: State<'_, OpenedFiles>, id: u32) -> Result<Response, String> {
    let path = state
        .paths
        .lock()
        .unwrap()
        .remove(&id)
        .ok_or(t("The file is no longer available."))?;
    fs::read(&path)
        .map(Response::new)
        .map_err(|error| fill("The file could not be read: {0}", &[&error]))
}

// ---- Saving --------------------------------------------------------------

/// Files are completed in the cache folder first, so a failed export never
/// damages an older backup with the same name.
#[derive(Default)]
pub struct Saves(Mutex<HashMap<u32, Save>>);

struct Save {
    file: File,
    staged: PathBuf,
    target: PathBuf,
    written: u64,
}

fn staging_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_cache_dir()
        .map(|folder| folder.join("saves"))
        .map_err(|error| error.to_string())
}

pub fn remove_stale_saves(app: &AppHandle) {
    if let Ok(folder) = staging_folder(app) {
        let _ = fs::remove_dir_all(folder);
    }
}

#[tauri::command]
pub async fn save_begin(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, Saves>,
    file_name: String,
) -> Result<Option<u32>, String> {
    let mut dialog = app
        .dialog()
        .file()
        .set_parent(&window)
        .set_file_name(&file_name);
    if let Some(extension) = Path::new(&file_name).extension().and_then(|e| e.to_str()) {
        dialog = dialog.add_filter(extension, &[extension]);
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    dialog.save_file(move |chosen| {
        let _ = sender.send(chosen);
    });
    let chosen = tauri::async_runtime::spawn_blocking(move || receiver.recv().ok().flatten())
        .await
        .map_err(|error| error.to_string())?;
    let Some(target) = chosen else {
        return Ok(None);
    };
    let target = target.into_path().map_err(|error| error.to_string())?;
    let folder = staging_folder(&app)?;
    fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let id = next_id();
    let staged = folder.join(id.to_string());
    let file = File::create(&staged).map_err(|error| error.to_string())?;
    state.0.lock().unwrap().insert(
        id,
        Save {
            file,
            staged,
            target,
            written: 0,
        },
    );
    Ok(Some(id))
}

#[tauri::command(async)]
pub fn save_write(request: Request<'_>, state: State<'_, Saves>) -> Result<(), String> {
    let id: u32 = request
        .headers()
        .get("save-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse().ok())
        .ok_or(t("Invalid save request."))?;
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(t("Invalid data to save.").into());
    };
    let mut saves = state.0.lock().unwrap();
    let save = saves
        .get_mut(&id)
        .ok_or(t("The file being saved was not found."))?;
    save.file
        .write_all(bytes)
        .map_err(|error| error.to_string())?;
    save.written += bytes.len() as u64;
    Ok(())
}

#[tauri::command(async)]
pub fn save_finish(state: State<'_, Saves>, id: u32, size: u64) -> Result<(), String> {
    let save = state
        .0
        .lock()
        .unwrap()
        .remove(&id)
        .ok_or(t("The file being saved was not found."))?;
    let result = finish(&save, size);
    if save.staged.exists() {
        let _ = fs::remove_file(&save.staged);
    }
    result
}

fn finish(save: &Save, size: u64) -> Result<(), String> {
    if save.written != size {
        return Err(t("The file was written incompletely; saving was cancelled.").into());
    }
    save.file.sync_all().map_err(|error| error.to_string())?;
    // A rename is not possible onto another disk or a network folder.
    fs::rename(&save.staged, &save.target)
        .or_else(|_| fs::copy(&save.staged, &save.target).map(|_| ()))
        .map_err(|error| fill("The file could not be written: {0}", &[&error]))
}

#[tauri::command(async)]
pub fn save_cancel(state: State<'_, Saves>, id: u32) {
    if let Some(save) = state.0.lock().unwrap().remove(&id) {
        let _ = fs::remove_file(save.staged);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn save_in(folder: &Path, content: &[u8]) -> Save {
        fs::create_dir_all(folder).unwrap();
        let staged = folder.join("staged");
        let mut file = File::create(&staged).unwrap();
        file.write_all(content).unwrap();
        Save {
            file,
            staged,
            target: folder.join("backup.pdfworkspace"),
            written: content.len() as u64,
        }
    }

    #[test]
    fn incomplete_save_keeps_the_previous_backup() {
        let folder = std::env::temp_dir().join(format!("alpdf-test-{}", std::process::id()));
        let save = save_in(&folder, b"half");
        fs::write(&save.target, b"previous").unwrap();
        assert!(finish(&save, 8).is_err());
        assert_eq!(fs::read(&save.target).unwrap(), b"previous");
        assert!(finish(&save, 4).is_ok());
        assert_eq!(fs::read(&save.target).unwrap(), b"half");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn relative_arguments_belong_to_the_calling_folder() {
        let folder = std::env::temp_dir();
        let absolute = folder.join("b.pdf");
        let arguments = ["a.pdf".into(), absolute.clone().into_os_string()];
        assert_eq!(
            from_arguments(arguments.into_iter(), &folder),
            [folder.join("a.pdf"), absolute]
        );
    }

    #[test]
    fn only_existing_pdf_files_are_opened() {
        assert!(!is_pdf(Path::new("/does/not/exist.pdf")));
        assert!(!is_pdf(&std::env::current_exe().unwrap()));
    }
}
