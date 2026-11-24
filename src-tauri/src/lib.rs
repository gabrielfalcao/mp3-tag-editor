#![allow(unused)]
#[doc(hidden)]
pub mod errors;
#[doc(inline)]
pub use errors::{Error, Result};
use serde::{Deserialize, Serialize};
use tauri::{ipc::Channel, tray::TrayIconBuilder, AppHandle, Emitter, EventTarget, Manager};
use tauri_plugin_dialog::DialogExt;

#[doc(hidden)]
pub mod mp3_loader;
#[doc(inline)]
pub use mp3_loader::{set_cover, transform_image_to_base64_blob, BasicTags};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MP3Info {
    pub path: String,
    pub tags: BasicTags,
}
impl MP3Info {
    pub fn load(path: &Path) -> Result<MP3Info> {
        let tags = BasicTags::load(path)?;
        Ok(MP3Info { path, tags })
    }
}

#[tauri::command(rename_all = "snake_case")]
fn open_file(app: AppHandle) -> Result<MP3Info> {
    app.dialog()
        .file()
        .add_filter("MP3 Files", &["mp3"])
        .pick_file(move |file_path| match file_path {
            Some(path) => {
                let info = MP3Info::load(path).unwrap();
                app.emit("file-selected", info).unwrap();
                println!("{path}");
            }
            None => {
                eprintln!("no path");
            }
        });
    Ok(())
}
use iocore::Path;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // let window = app.get_webview_window("main").unwrap();
            // window.open_devtools();
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
