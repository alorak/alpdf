use serde_json::{json, Value};
use tauri::{
    menu::{IsMenuItem, Menu, MenuBuilder, MenuItem, SubmenuBuilder, HELP_SUBMENU_ID},
    AppHandle, Wry,
};

use crate::{
    close_window, files, host_action, language::t, links, reload, request_quit, show_window, updates,
};

// Without www the site has no valid certificate.
const WEBSITE: &str = "https://www.alorak.com";

/// Entries that only trigger the matching action inside the page.
const PAGE_ACTIONS: &[&str] = &[
    "library",
    "backup",
    "search",
    "zoom-in",
    "zoom-out",
    "fit-page",
    "fit-width",
    "presentation",
    "print",
    "pdf-info",
    "save-pdf",
];

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str, keys: Option<&str>| {
        MenuItem::with_id(app, format!("menu:{id}"), text, true, keys)
    };

    #[cfg(target_os = "macos")]
    let mut application =
        SubmenuBuilder::new(app, "alpdf").item(&item("about", t("About alpdf"), None)?);
    #[cfg(target_os = "macos")]
    if updates::public_key().is_some() {
        application = application.item(&item("update", t("Check for Updates…"), None)?);
    }
    #[cfg(target_os = "macos")]
    let application = application
        .separator()
        .hide_with_text(t("Hide alpdf"))
        .hide_others_with_text(t("Hide Others"))
        .show_all_with_text(t("Show All"))
        .separator()
        .item(&item("quit", t("Quit alpdf"), Some("CmdOrCtrl+Q"))?)
        .build()?;
    let file = SubmenuBuilder::new(app, t("File"))
        .item(&item("open", t("Open PDF…"), Some("CmdOrCtrl+O"))?)
        .item(&item("library", t("Library"), Some("CmdOrCtrl+Shift+L"))?)
        .separator()
        .item(&item("print", t("Print…"), Some("CmdOrCtrl+P"))?)
        .item(&item("pdf-info", t("PDF Details…"), Some("CmdOrCtrl+I"))?)
        .item(&item("save-pdf", t("Save PDF with Notes…"), Some("CmdOrCtrl+Shift+S"))?)
        .item(&item("backup", t("Back Up Everything…"), None)?)
        .separator()
        .item(&item("close", t("Close Window"), Some("CmdOrCtrl+W"))?);
    #[cfg(not(target_os = "macos"))]
    let file = file.item(&item("quit", t("Quit"), Some("CmdOrCtrl+Q"))?);
    let file = file.build()?;
    let edit = SubmenuBuilder::new(app, t("Edit"));
    // Copy and paste shortcuts only work on macOS while these entries exist.
    // Elsewhere the page handles them itself.
    #[cfg(target_os = "macos")]
    let edit = edit
        .undo_with_text(t("Undo"))
        .redo_with_text(t("Redo"))
        .separator()
        .cut_with_text(t("Cut"))
        .copy_with_text(t("Copy"))
        .paste_with_text(t("Paste"))
        .select_all_with_text(t("Select All"))
        .separator();
    let edit = edit
        .item(&item("search", t("Find…"), Some("CmdOrCtrl+F"))?)
        .build()?;
    let view = SubmenuBuilder::new(app, t("View"))
        .item(&item("zoom-in", t("Zoom In"), Some("CmdOrCtrl+="))?)
        .item(&item("zoom-out", t("Zoom Out"), Some("CmdOrCtrl+-"))?)
        .item(&item("fit-page", t("Fit Page"), Some("CmdOrCtrl+0"))?)
        .item(&item("fit-width", t("Fit Width"), Some("CmdOrCtrl+1"))?)
        .separator()
        .item(&item("reload", t("Reload"), Some("CmdOrCtrl+R"))?)
        .separator()
        .item(&item(
            "presentation",
            t("Presentation Mode"),
            Some("CmdOrCtrl+Shift+P"),
        )?);
    #[cfg(target_os = "macos")]
    let view = view.fullscreen_with_text(t("Full Screen"));
    #[cfg(not(target_os = "macos"))]
    let view = view.item(&item("fullscreen", t("Full Screen"), Some("F11"))?);
    let view = view.build()?;
    #[cfg(target_os = "macos")]
    let window = SubmenuBuilder::new(app, t("Window"))
        .minimize_with_text(t("Minimize"))
        .maximize_with_text(t("Zoom"))
        .separator()
        .item(&item("show", t("Show alpdf"), None)?)
        .build()?;

    // This id lets macOS add its menu search field.
    let help = SubmenuBuilder::with_id(app, HELP_SUBMENU_ID, t("Help"))
        .item(&item("website", "alorak.com", None)?)
        .item(&item("about", t("About"), None)?)
        .build()?;

    #[cfg(target_os = "macos")]
    let menus: [&dyn IsMenuItem<Wry>; 6] = [&application, &file, &edit, &view, &window, &help];
    #[cfg(not(target_os = "macos"))]
    let menus: [&dyn IsMenuItem<Wry>; 4] = [&file, &edit, &view, &help];
    MenuBuilder::new(app).items(&menus).build()
}

pub fn handle(app: &AppHandle, id: &str) {
    let Some(action) = id.strip_prefix("menu:") else {
        return;
    };
    match action {
        "open" => files::pick(app),
        "show" => show_window(app),
        "close" => close_window(app),
        "quit" => request_quit(app),
        "reload" => reload(app),
        "update" => updates::check_from_menu(app),
        // The page shows it, because the native panels have no links.
        "about" => {
            show_window(app);
            let version = app.package_info().version.to_string();
            let updates = updates::public_key().is_some();
            host_action(
                app,
                "about",
                json!({ "version": version, "updates": updates }),
            );
        }
        "website" => {
            if let Err(error) = links::open_url(app.clone(), WEBSITE.into()) {
                eprintln!("Opening the website failed: {error}");
            }
        }
        #[cfg(not(target_os = "macos"))]
        "fullscreen" => crate::toggle_fullscreen(app),
        _ if PAGE_ACTIONS.contains(&action) => {
            show_window(app);
            host_action(app, action, Value::Null);
        }
        _ => {}
    }
}
