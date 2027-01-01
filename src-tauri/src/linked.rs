//! PDFs that stay where the user keeps them. The page stores only a link id for
//! them; this registry maps each id to the file's path. Only files the user
//! opened, or pointed to with "Show where", ever get an id, so the page can
//! never name a path of its own.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};

use serde::{Deserialize, Serialize};
use tauri::{ipc::Response, AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::language::{fill, t};

#[derive(Default, Serialize, Deserialize)]
struct Registry {
    next: u64,
    files: BTreeMap<String, PathBuf>,
    /// Links handed out since the app started. The page may still be storing
    /// one of them when it tidies up, so these are never forgotten then.
    #[serde(skip)]
    fresh: BTreeSet<String>,
}

impl Registry {
    fn keep(&mut self, ids: &[String]) -> bool {
        let before = self.files.len();
        let fresh = &self.fresh;
        self.files
            .retain(|id, _| ids.contains(id) || fresh.contains(id));
        self.files.len() != before
    }
}

#[derive(Default)]
pub struct LinkedFiles(Mutex<Option<Registry>>);

fn registry_path(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join("linked-files.json"))
}

impl LinkedFiles {
    fn with<T>(&self, app: &AppHandle, change: impl FnOnce(&mut Registry) -> (T, bool)) -> T {
        let mut guard = self.0.lock().unwrap();
        let registry = guard.get_or_insert_with(|| {
            registry_path(app)
                .and_then(|path| fs::read(path).ok())
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default()
        });
        let (result, changed) = change(registry);
        if changed {
            if let Some(path) = registry_path(app) {
                let written = path
                    .parent()
                    .map_or(Ok(()), fs::create_dir_all)
                    .and_then(|()| {
                        fs::write(&path, serde_json::to_vec(registry).unwrap_or_default())
                    });
                if let Err(error) = written {
                    eprintln!("Saving the linked files failed: {error}");
                }
            }
        }
        result
    }

    /// The id of a file the user opened; the same file keeps its id.
    pub fn register(&self, app: &AppHandle, path: &Path) -> String {
        let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        self.with(app, |registry| {
            if let Some((id, _)) = registry.files.iter().find(|(_, known)| **known == path) {
                let id = id.clone();
                registry.fresh.insert(id.clone());
                return (id, false);
            }
            registry.next += 1;
            let id = format!("f{}", registry.next);
            registry.files.insert(id.clone(), path);
            registry.fresh.insert(id.clone());
            (id, true)
        })
    }

    fn path(&self, app: &AppHandle, id: &str) -> Option<PathBuf> {
        self.with(app, |registry| (registry.files.get(id).cloned(), false))
    }
}

/// Milliseconds since 1970, as a web page counts a file's last change.
pub fn modified(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_millis() as u64)
}

const MISSING: &str = "missing";

/// When the file changed last; "missing" when it is no longer there.
#[tauri::command(async)]
pub fn linked_file_modified(
    app: AppHandle,
    state: State<'_, LinkedFiles>,
    id: String,
) -> Result<u64, String> {
    match state.path(&app, &id) {
        Some(path) if path.is_file() => Ok(modified(&path)),
        _ => Err(MISSING.into()),
    }
}

#[tauri::command(async)]
pub fn read_linked_file(
    app: AppHandle,
    state: State<'_, LinkedFiles>,
    id: String,
) -> Result<Response, String> {
    let path = state
        .path(&app, &id)
        .filter(|path| path.is_file())
        .ok_or(MISSING)?;
    fs::read(&path)
        .map(Response::new)
        .map_err(|error| fill("The file could not be read: {0}", &[&error]))
}

/// "Show where": the user picks the file again, and the link follows it.
#[tauri::command]
pub async fn locate_linked_file(
    app: AppHandle,
    state: State<'_, LinkedFiles>,
    id: String,
) -> Result<bool, String> {
    let Some(old) = state.path(&app, &id) else {
        return Ok(false);
    };
    let mut dialog = app
        .dialog()
        .file()
        .add_filter("PDF", &["pdf"])
        .set_title(t("Where is this PDF now?"));
    if let Some(folder) = old.parent().filter(|folder| folder.is_dir()) {
        dialog = dialog.set_directory(folder);
    }
    if let Some(name) = old.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        dialog = dialog.set_parent(&window);
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    dialog.pick_file(move |chosen| {
        let _ = sender.send(chosen);
    });
    let chosen = tauri::async_runtime::spawn_blocking(move || receiver.recv().ok().flatten())
        .await
        .map_err(|error| error.to_string())?;
    let Some(path) = chosen.and_then(|file| file.into_path().ok()) else {
        return Ok(false);
    };
    let path = fs::canonicalize(&path).unwrap_or(path);
    state.with(&app, |registry| {
        registry.files.insert(id, path);
        ((), true)
    });
    Ok(true)
}

/// Forget every link the page no longer stores, so no old path stays behind.
#[tauri::command(async)]
pub fn keep_linked_files(app: AppHandle, state: State<'_, LinkedFiles>, ids: Vec<String>) {
    state.with(&app, |registry| ((), registry.keep(&ids)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidying_keeps_stored_links_and_links_from_this_run() {
        let mut registry = Registry::default();
        for (id, name) in [
            ("f1", "old.pdf"),
            ("f2", "stored.pdf"),
            ("f3", "opening.pdf"),
        ] {
            registry.files.insert(id.into(), PathBuf::from(name));
        }
        registry.fresh.insert("f3".into());
        assert!(registry.keep(&["f2".into()]));
        assert_eq!(registry.files.keys().collect::<Vec<_>>(), ["f2", "f3"]);
        assert!(!registry.keep(&["f2".into()]));
    }
}
