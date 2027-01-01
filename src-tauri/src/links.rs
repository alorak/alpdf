use tauri::{
    plugin::{Builder, TauriPlugin},
    AppHandle, Url, Wry,
};
use tauri_plugin_opener::OpenerExt;

use crate::language::t;

/// Links inside a PDF are untrusted: only web and mail addresses leave the app.
fn is_external(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https" | "mailto")
}

/// Pages the window itself may show: the app, and Vite while developing. A blob
/// address only counts when the app made it, as for a PDF printed on Windows.
fn is_app_page(url: &Url) -> bool {
    match url.scheme() {
        "tauri" | "about" => true,
        "blob" => Url::parse(url.path()).is_ok_and(|inner| inner.scheme() != "blob" && is_app_page(&inner)),
        "http" | "https" => {
            url.host_str() == Some("tauri.localhost")
                || (cfg!(debug_assertions) && url.host_str() == Some("127.0.0.1"))
        }
        _ => false,
    }
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    let url = Url::parse(&url).map_err(|_| t("Invalid address."))?;
    if !is_external(&url) {
        return Err(t("Addresses of this kind are not opened.").into());
    }
    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|error| error.to_string())
}

/// Dropping or opening a link must never replace the app inside its own window.
pub fn guard() -> TauriPlugin<Wry> {
    Builder::new("navigation-guard")
        .on_navigation(|_webview, url| is_app_page(url))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_mail_addresses_leave_the_app() {
        for url in ["https://example.com", "http://a.b/c?d=1", "mailto:a@b.c"] {
            assert!(is_external(&Url::parse(url).unwrap()), "{url}");
        }
        for url in [
            "file:///etc/passwd",
            "javascript:alert(1)",
            "tauri://localhost",
            "x-apple:y",
        ] {
            assert!(!is_external(&Url::parse(url).unwrap()), "{url}");
        }
    }

    #[test]
    fn the_window_only_shows_the_app() {
        assert!(is_app_page(
            &Url::parse("tauri://localhost/index.html").unwrap()
        ));
        assert!(!is_app_page(&Url::parse("https://example.com").unwrap()));
        assert!(!is_app_page(&Url::parse("file:///tmp/a.pdf").unwrap()));
        assert!(is_app_page(
            &Url::parse("blob:http://tauri.localhost/0b6e5e2c").unwrap()
        ));
        assert!(!is_app_page(
            &Url::parse("blob:https://example.com/0b6e5e2c").unwrap()
        ));
    }
}
