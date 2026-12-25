use serde_json::Value;
use tauri::{
    menu::{AboutMetadata, Menu, MenuBuilder, MenuItem, SubmenuBuilder},
    AppHandle, Wry,
};

use crate::{files, hide_window, host_action, reload, request_quit, show_window, updates};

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
];

pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let item = |id: &str, text: &str, keys: Option<&str>| {
        MenuItem::with_id(app, format!("menu:{id}"), text, true, keys)
    };

    let mut application = SubmenuBuilder::new(app, "alpdf").about_with_text(
        "alpdf Hakkında",
        Some(AboutMetadata {
            name: Some("alpdf".into()),
            version: Some(app.package_info().version.to_string()),
            ..Default::default()
        }),
    );
    if updates::public_key().is_some() {
        application = application.item(&item("update", "Güncellemeleri Denetle…", None)?);
    }
    let application = application
        .separator()
        .hide_with_text("alpdf'i Gizle")
        .hide_others_with_text("Diğerlerini Gizle")
        .show_all_with_text("Tümünü Göster")
        .separator()
        .item(&item("quit", "alpdf'ten Çık", Some("CmdOrCtrl+Q"))?)
        .build()?;
    let file = SubmenuBuilder::new(app, "Dosya")
        .item(&item("open", "PDF Aç…", Some("CmdOrCtrl+O"))?)
        .item(&item("library", "Library", Some("CmdOrCtrl+Shift+L"))?)
        .separator()
        .item(&item("print", "Yazdır…", Some("CmdOrCtrl+P"))?)
        .item(&item("backup", "Tümünü Yedekle…", None)?)
        .separator()
        .item(&item("close", "Pencereyi Kapat", Some("CmdOrCtrl+W"))?)
        .build()?;
    // Copy and paste shortcuts only work on macOS while these entries exist.
    let edit = SubmenuBuilder::new(app, "Düzen")
        .undo_with_text("Geri Al")
        .redo_with_text("Yinele")
        .separator()
        .cut_with_text("Kes")
        .copy_with_text("Kopyala")
        .paste_with_text("Yapıştır")
        .select_all_with_text("Tümünü Seç")
        .separator()
        .item(&item("search", "Bul…", Some("CmdOrCtrl+F"))?)
        .build()?;
    let view = SubmenuBuilder::new(app, "Görünüm")
        .item(&item("zoom-in", "Yakınlaştır", Some("CmdOrCtrl+="))?)
        .item(&item("zoom-out", "Uzaklaştır", Some("CmdOrCtrl+-"))?)
        .item(&item("fit-page", "Sayfayı Sığdır", Some("CmdOrCtrl+0"))?)
        .item(&item("fit-width", "Genişliğe Sığdır", Some("CmdOrCtrl+1"))?)
        .separator()
        .item(&item("reload", "Yeniden Yükle", Some("CmdOrCtrl+R"))?)
        .separator()
        .item(&item(
            "presentation",
            "Sunum Modu",
            Some("CmdOrCtrl+Shift+P"),
        )?)
        .fullscreen_with_text("Tam Ekran")
        .build()?;
    let window = SubmenuBuilder::new(app, "Pencere")
        .minimize_with_text("Simge Durumuna Küçült")
        .maximize_with_text("Büyüt")
        .separator()
        .item(&item("show", "alpdf'i Göster", None)?)
        .build()?;

    MenuBuilder::new(app)
        .items(&[&application, &file, &edit, &view, &window])
        .build()
}

pub fn handle(app: &AppHandle, id: &str) {
    let Some(action) = id.strip_prefix("menu:") else {
        return;
    };
    match action {
        "open" => files::pick(app),
        "show" => show_window(app),
        "close" => hide_window(app),
        "quit" => request_quit(app),
        "reload" => reload(app),
        "update" => updates::check_from_menu(app),
        _ if PAGE_ACTIONS.contains(&action) => {
            show_window(app);
            host_action(app, action, Value::Null);
        }
        _ => {}
    }
}
