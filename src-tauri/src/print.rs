use percent_encoding::percent_decode_str;
use tauri::{
    ipc::{InvokeBody, Request},
    WebviewWindow,
};

use crate::language::t;

/// Print a PDF with the system's own print panel: PDFKit on macOS, Poppler in
/// the GTK print dialog on Linux. Both print the original vector content, so the
/// result does not depend on how the page was drawn on screen.
#[tauri::command(async)]
pub fn print_pdf(request: Request<'_>, window: WebviewWindow) -> Result<(), String> {
    let header = |name: &str| {
        request
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(|value| percent_decode_str(value).decode_utf8_lossy().into_owned())
    };
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err(t("Invalid print data.").into());
    };
    let job = Job {
        bytes: bytes.clone(),
        name: header("print-name").unwrap_or_else(|| "alpdf".into()),
        password: header("print-password"),
    };
    let (sender, receiver) = std::sync::mpsc::channel();
    let target = window.clone();
    window
        .run_on_main_thread(move || {
            let _ = sender.send(show(&target, job));
        })
        .map_err(|error| error.to_string())?;
    receiver.recv().map_err(|error| error.to_string())?
}

struct Job {
    bytes: Vec<u8>,
    name: String,
    password: Option<String>,
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn show(_window: &WebviewWindow, job: Job) -> Result<(), String> {
    let _ = (job.bytes, job.name, job.password);
    Err(t("Printing is only supported on macOS.").into())
}

#[cfg(target_os = "linux")]
fn show(window: &WebviewWindow, job: Job) -> Result<(), String> {
    let parent = window.gtk_window().map_err(|error| error.to_string())?;
    linux::show(&parent, &job.bytes, &job.name, job.password.as_deref())
}

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
fn show(window: &WebviewWindow, job: Job) -> Result<(), String> {
    let pointer = window.ns_window().map_err(|error| error.to_string())?;
    // Safety: Tauri returns the live NSWindow of this window, and this runs on the main thread.
    let window = unsafe { &*pointer.cast::<objc2_app_kit::NSWindow>() };
    native::show(window, &job.bytes, &job.name, job.password.as_deref())
}

#[cfg(target_os = "macos")]
mod native;
