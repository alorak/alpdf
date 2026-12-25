use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::{
    image::Image,
    menu::{Menu, MenuBuilder, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, State, Wry,
};

use crate::{files, host_action, language::t, request_quit, show_window};

const TRAY_ID: &str = "main";
const LIMIT: usize = 5;
const MAX_LABEL: usize = 56;

#[derive(Default)]
pub struct TrayRecents(Mutex<Recents>);

#[derive(Clone, Default, Deserialize)]
pub struct Recents {
    pdfs: Vec<RecentPdf>,
    bookmarks: Vec<RecentBookmark>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentPdf {
    workspace_id: u32,
    file_name: String,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentBookmark {
    workspace_id: u32,
    document_name: String,
    page: u32,
    title: String,
    text: String,
}

/// One line, and with "&" doubled because menus treat a single one as a shortcut mark.
fn label(text: &str, max: usize) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let short = if line.chars().count() > max {
        let start: String = line.chars().take(max - 1).collect();
        format!("{}…", start.trim_end())
    } else {
        line
    };
    short.replace('&', "&&")
}

fn bookmark_label(bookmark: &RecentBookmark) -> String {
    let page = format!("{} {}", t("Page"), bookmark.page);
    if bookmark.text.trim().is_empty() {
        format!("{page} · {}", label(&bookmark.title, 44))
    } else {
        format!(
            "{page} · “{}” · {}",
            label(&bookmark.text, 32),
            label(&bookmark.title, 24)
        )
    }
}

fn build_menu(app: &AppHandle, recents: &Recents) -> tauri::Result<Menu<Wry>> {
    let heading = |text: &str| MenuItem::new(app, text, false, None::<&str>);
    let mut menu = MenuBuilder::new(app).item(&heading(t("Recently Opened PDFs"))?);
    for (index, pdf) in recents.pdfs.iter().take(LIMIT).enumerate() {
        menu = menu.text(
            format!("tray:pdf:{index}"),
            label(&pdf.file_name, MAX_LABEL),
        );
    }
    if recents.pdfs.is_empty() {
        menu = menu.item(&heading(t("No PDF opened yet"))?);
    }
    menu = menu.separator().item(&heading(t("Recent Bookmarks"))?);
    for (index, bookmark) in recents.bookmarks.iter().take(LIMIT).enumerate() {
        menu = menu.text(format!("tray:bookmark:{index}"), bookmark_label(bookmark));
    }
    if recents.bookmarks.is_empty() {
        menu = menu.item(&heading(t("No bookmarks yet"))?);
    }
    menu.separator()
        .text("tray:open", t("Open PDF…"))
        .text("tray:show", t("Show alpdf"))
        .separator()
        .text("tray:quit", t("Quit"))
        .build()
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let tray = TrayIconBuilder::with_id(TRAY_ID);
    #[cfg(target_os = "macos")]
    let tray = tray.icon_templated(Image::from_bytes(include_bytes!("../icons/tray.png"))?);
    // Only macOS recolors a black icon, which would vanish on a dark panel.
    #[cfg(not(target_os = "macos"))]
    let tray = tray.icon(Image::from_bytes(include_bytes!("../icons/32x32.png"))?);
    tray.tooltip("alpdf")
        .menu(&build_menu(app, &Recents::default())?)
        .show_menu_on_left_click(true)
        .build(app)?;
    Ok(())
}

#[tauri::command]
pub fn set_recents(
    app: AppHandle,
    state: State<'_, TrayRecents>,
    recents: Recents,
) -> Result<(), String> {
    *state.0.lock().unwrap() = recents;
    refresh(&app).map_err(|error| error.to_string())
}

/// Shows the current entries in the current language.
pub fn refresh(app: &AppHandle) -> tauri::Result<()> {
    let recents = app.state::<TrayRecents>().0.lock().unwrap().clone();
    let menu = build_menu(app, &recents)?;
    match app.tray_by_id(TRAY_ID) {
        Some(tray) => tray.set_menu(Some(menu)),
        None => Ok(()),
    }
}

pub fn handle(app: &AppHandle, id: &str) -> bool {
    let Some(entry) = id.strip_prefix("tray:") else {
        return false;
    };
    let recents = app.state::<TrayRecents>().0.lock().unwrap().clone();
    let (kind, index) = entry.split_once(':').unwrap_or((entry, ""));
    let index = index.parse::<usize>().unwrap_or(usize::MAX);
    match kind {
        "open" => files::pick(app),
        "quit" => request_quit(app),
        "pdf" => {
            show_window(app);
            if let Some(pdf) = recents.pdfs.get(index) {
                host_action(app, "recent-pdf", json!(pdf));
            }
        }
        "bookmark" => {
            show_window(app);
            if let Some(bookmark) = recents.bookmarks.get(index) {
                host_action(app, "bookmark", json!(bookmark));
            }
        }
        _ => show_window(app),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_fit_on_one_line() {
        assert_eq!(label("Ar&Ge\n raporu.pdf", 56), "Ar&&Ge raporu.pdf");
        assert_eq!(label("çğıöşü çğıöşü", 8), "çğıöşü…");
    }

    #[test]
    fn bookmark_labels_name_page_text_and_file() {
        let mut bookmark: RecentBookmark = serde_json::from_value(json!({
            "workspaceId": 3, "documentName": "a.pdf", "page": 12, "title": "a.pdf", "text": ""
        }))
        .unwrap();
        assert_eq!(bookmark_label(&bookmark), "Page 12 · a.pdf");
        bookmark.text = "vekil model".into();
        assert_eq!(
            bookmark_label(&bookmark),
            "Page 12 · “vekil model” · a.pdf"
        );
    }
}
