//! Calls into HostPlugin.kt.
#![cfg(target_os = "android")]

use std::path::Path;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    AppHandle, Manager, Wry,
};

pub struct Host(PluginHandle<Wry>);

pub trait HostExt {
    fn host(&self) -> &Host;
}

impl HostExt for AppHandle {
    fn host(&self) -> &Host {
        self.state::<Host>().inner()
    }
}

pub fn init() -> TauriPlugin<Wry> {
    Builder::new("alpdf-android")
        .setup(|app, api| {
            let handle = api.register_android_plugin("com.alorak.alpdf.host", "HostPlugin")?;
            app.manage(Host(handle));
            Ok(())
        })
        .build()
}

/// What the app that owns a file says about it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Description {
    /// It belongs to an earlier start of the app.
    pub already_opened: bool,
    name: Option<String>,
    mime: Option<String>,
}

impl Description {
    pub fn is_pdf(&self) -> bool {
        self.mime.as_deref() == Some("application/pdf")
            || self
                .name
                .as_deref()
                .is_some_and(|name| name.to_lowercase().ends_with(".pdf"))
    }

    pub fn file_name(self) -> String {
        self.name.unwrap_or_else(|| "document.pdf".into())
    }
}

impl Host {
    fn call<T: DeserializeOwned>(&self, command: &str, payload: impl Serialize) -> Result<T, String> {
        self.0
            .run_mobile_plugin(command, payload)
            .map_err(|error| error.to_string())
    }

    pub fn describe(&self, uri: &str) -> Result<Description, String> {
        self.call("describe", json!({ "uri": uri }))
    }

    /// Copy a file to the address the user has chosen.
    pub fn deliver(&self, file: &Path, uri: &str) -> Result<(), String> {
        self.call::<Value>("deliver", json!({ "path": file, "uri": uri }))
            .map(drop)
    }

    pub fn print(&self, file: &Path, name: &str) -> Result<(), String> {
        self.call::<Value>("print", json!({ "path": file, "name": name }))
            .map(drop)
    }

    pub fn set_appearance(&self, dark: bool, color: &str) -> Result<(), String> {
        self.call::<Value>("setAppearance", json!({ "dark": dark, "color": color }))
            .map(drop)
    }

    pub fn set_immersive(&self, on: bool) -> Result<(), String> {
        self.call::<Value>("setImmersive", json!({ "on": on }))
            .map(drop)
    }
}
