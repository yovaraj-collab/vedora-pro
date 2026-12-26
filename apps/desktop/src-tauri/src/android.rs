//! Bridge to the Kotlin plugin (`android/VedoraAndroidPlugin.kt`).
//!
//! Android hands out `content://` documents, while the PDF engine works on files.
//! Kotlin copies a document into private storage and remembers where it came from;
//! `sync` writes the finished file back to that document.
use serde::de::DeserializeOwned;
use tauri::{
    AppHandle, Manager, Runtime, State, Wry,
    plugin::{Builder, PluginHandle, TauriPlugin},
};

pub struct AndroidBridge<R: Runtime>(PluginHandle<R>);

pub fn bridge(app: &AppHandle) -> State<'_, AndroidBridge<Wry>> {
    app.state::<AndroidBridge<Wry>>()
}

impl<R: Runtime> AndroidBridge<R> {
    fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        args: serde_json::Value,
    ) -> Result<T, String> {
        self.0
            .run_mobile_plugin(method, args)
            .map_err(|error| error.to_string())
    }

    pub fn import_file(&self, uri: &str) -> Result<String, String> {
        self.call("importFile", serde_json::json!({ "uri": uri }))
    }

    pub fn prepare_output(&self, uri: &str, name: &str) -> Result<String, String> {
        self.call(
            "prepareOutput",
            serde_json::json!({ "uri": uri, "name": name }),
        )
    }

    pub fn prepare_output_dir(&self) -> Result<String, String> {
        self.call("prepareOutputDir", serde_json::json!({}))
    }

    pub fn sync(&self, path: &str) -> Result<(), String> {
        self.call::<serde_json::Value>("syncFile", serde_json::json!({ "path": path }))
            .map(|_| ())
    }

    pub fn take_launch_files(&self) -> Result<Vec<String>, String> {
        self.call("takeLaunchFiles", serde_json::json!({}))
    }

    pub fn open_url(&self, url: &str) -> Result<(), String> {
        self.call::<serde_json::Value>("openUrl", serde_json::json!({ "url": url }))
            .map(|_| ())
    }

    pub fn print_pdf(&self, path: &str, name: &str) -> Result<(), String> {
        self.call::<serde_json::Value>(
            "printPdf",
            serde_json::json!({ "path": path, "name": name }),
        )
        .map(|_| ())
    }
}

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("vedora-android")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("com.yovaraj.vedorapro", "VedoraAndroidPlugin")?;
            app.manage(AndroidBridge(handle));
            Ok(())
        })
        .build()
}
