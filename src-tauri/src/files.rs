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
#[cfg(desktop)]
use serde_json::Value;
use tauri::{
    ipc::{InvokeBody, Request, Response},
    AppHandle, Manager, State,
};
use tauri_plugin_dialog::DialogExt;

use crate::language::{fill, t};
#[cfg(desktop)]
use crate::{host_action, show_window};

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
    paths: Mutex<HashMap<u32, Source>>,
}

/// Android names files by address and only lets the app open them right away.
#[cfg(desktop)]
type Source = PathBuf;
#[cfg(target_os = "android")]
type Source = File;

impl OpenedFiles {
    /// `link` names a file that stays on the disk (see linked.rs), and
    /// `modified` is when it changed last, in milliseconds since 1970.
    pub fn add(&self, name: String, source: Source, link: Option<String>, modified: u64) {
        let id = next_id();
        self.paths.lock().unwrap().insert(id, source);
        self.waiting.lock().unwrap().push(OpenedFile { id, name, link, modified });
    }
}

#[derive(Clone, Serialize)]
pub struct OpenedFile {
    id: u32,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    link: Option<String>,
    modified: u64,
}

/// PDFs, and the books and scans the page opens as PDFs (EPUB, MOBI, DjVu).
pub const DOCUMENT_EXTENSIONS: [&str; 8] =
    ["pdf", "epub", "mobi", "azw3", "azw", "prc", "djvu", "djv"];

#[cfg(desktop)]
fn is_document(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        DOCUMENT_EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    }) && path.is_file()
}

/// Files named on the command line. Relative names belong to the folder the
/// command was run in, which is not the folder of an app that already runs.
#[cfg(desktop)]
pub fn from_arguments(
    arguments: impl Iterator<Item = std::ffi::OsString>,
    folder: &Path,
) -> Vec<PathBuf> {
    arguments.map(|argument| folder.join(argument)).collect()
}

#[cfg(desktop)]
pub fn open(app: &AppHandle, paths: Vec<PathBuf>) {
    let state = app.state::<OpenedFiles>();
    let mut added = false;
    for path in paths.into_iter().filter(|path| is_document(path)) {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let link = app.state::<crate::linked::LinkedFiles>().register(app, &path);
        let modified = crate::linked::modified(&path);
        state.add(name, path, Some(link), modified);
        added = true;
    }
    if added {
        show_window(app);
        host_action(app, "open-files", Value::Null);
    }
}

/// "Open PDF…" from the menu. The page cannot open its own file picker without a
/// click inside the page, so the panel is native.
#[cfg(desktop)]
pub fn pick(app: &AppHandle) {
    show_window(app);
    let mut dialog = app
        .dialog()
        .file()
        .add_filter(t("PDF and e-books"), &DOCUMENT_EXTENSIONS);
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        dialog = dialog.set_parent(&window);
    }
    let app = app.clone();
    dialog.pick_file(move |chosen| {
        if let Some(path) = chosen.and_then(|file| file.into_path().ok()) {
            open(&app, vec![path]);
        }
    });
}

#[tauri::command]
pub fn take_opened_files(state: State<'_, OpenedFiles>) -> Vec<OpenedFile> {
    std::mem::take(&mut *state.waiting.lock().unwrap())
}

#[cfg(desktop)]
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

/// The next part of the file; an empty one at its end. A whole large PDF does
/// not fit into the memory Android grants the native side of an app.
#[cfg(target_os = "android")]
#[tauri::command(async)]
pub fn read_opened_part(state: State<'_, OpenedFiles>, id: u32) -> Result<Response, String> {
    use std::io::Read;
    let mut files = state.paths.lock().unwrap();
    let file = files
        .get_mut(&id)
        .ok_or(t("The file is no longer available."))?;
    let mut part = Vec::new();
    let read = file.take(PART_BYTES).read_to_end(&mut part);
    if !matches!(read, Ok(1..)) {
        files.remove(&id);
    }
    read.map(|_| Response::new(part))
        .map_err(|error| fill("The file could not be read: {0}", &[&error]))
}

#[cfg(target_os = "android")]
const PART_BYTES: u64 = 4 * 1024 * 1024;

// ---- Saving --------------------------------------------------------------

/// Files are completed in the cache folder first, so a failed export never
/// damages an older backup with the same name.
#[derive(Default)]
pub struct Saves(Mutex<HashMap<u32, Save>>);

pub struct Save {
    file: File,
    pub staged: PathBuf,
    target: Target,
    written: u64,
}

#[cfg(desktop)]
type Target = PathBuf;
/// Nothing is chosen for a file that only goes to the printer.
#[cfg(target_os = "android")]
type Target = Option<tauri_plugin_dialog::FilePath>;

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
    state: State<'_, Saves>,
    file_name: String,
) -> Result<Option<u32>, String> {
    let mut dialog = app.dialog().file().set_file_name(&file_name);
    #[cfg(desktop)]
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        dialog = dialog.set_parent(&window);
    }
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
    #[cfg(desktop)]
    let target = target.into_path().map_err(|error| error.to_string())?;
    #[cfg(target_os = "android")]
    let target = Some(target);
    stage(&app, &state, target).map(Some)
}

pub fn stage(app: &AppHandle, state: &Saves, target: Target) -> Result<u32, String> {
    let folder = staging_folder(app)?;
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
    Ok(id)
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
    append(&state, id, bytes)
}

/// On Android the page can only send text; plain bytes would become a list of numbers.
#[cfg(target_os = "android")]
#[tauri::command(async)]
pub fn save_write_text(state: State<'_, Saves>, id: u32, data: String) -> Result<(), String> {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let bytes = STANDARD
        .decode(data)
        .map_err(|_| t("Invalid data to save."))?;
    append(&state, id, &bytes)
}

fn append(state: &Saves, id: u32, bytes: &[u8]) -> Result<(), String> {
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

impl Saves {
    pub fn take(&self, id: u32) -> Result<Save, String> {
        let save = self.0.lock().unwrap().remove(&id);
        save.ok_or(t("The file being saved was not found.").into())
    }
}

#[tauri::command(async)]
pub fn save_finish(
    app: AppHandle,
    state: State<'_, Saves>,
    id: u32,
    size: u64,
) -> Result<(), String> {
    let save = state.take(id)?;
    #[cfg(desktop)]
    let (result, _) = (finish(&save, size), app);
    #[cfg(target_os = "android")]
    let result = complete(&save, size)
        .and_then(|()| crate::android::deliver(&app, &save.staged, save.target.as_ref()));
    if save.staged.exists() {
        let _ = fs::remove_file(&save.staged);
    }
    result
}

pub fn complete(save: &Save, size: u64) -> Result<(), String> {
    if save.written != size {
        return Err(t("The file was written incompletely; saving was cancelled.").into());
    }
    save.file.sync_all().map_err(|error| error.to_string())
}

#[cfg(desktop)]
fn finish(save: &Save, size: u64) -> Result<(), String> {
    complete(save, size)?;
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

#[cfg(all(test, desktop))]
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
        assert!(!is_document(Path::new("/does/not/exist.pdf")));
        assert!(!is_document(&std::env::current_exe().unwrap()));
    }

    #[test]
    fn books_and_scans_are_opened_too() {
        let folder = std::env::temp_dir().join(format!("alpdf-books-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        let names = [
            ("a.epub", true),
            ("b.MOBI", true),
            ("c.azw3", true),
            ("d.djvu", true),
            ("e.txt", false),
        ];
        for (name, opened) in names {
            let path = folder.join(name);
            fs::write(&path, b"x").unwrap();
            assert_eq!(is_document(&path), opened, "{name}");
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
