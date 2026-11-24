#![allow(unused)]
#[doc(hidden)] pub mod errors;
#[doc(inline)] pub use errors::{Error, Result};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, ipc::Channel, tray::TrayIconBuilder};
use tauri_plugin_dialog::DialogExt;
use iocore::Path;

#[doc(hidden)] pub mod mp3_loader;
#[doc(inline)] pub use mp3_loader::{MP3Info, set_cover};

#[tauri::command(rename_all = "snake_case")]
fn open_file(app: AppHandle) -> Result<()> {
    app.dialog().file().add_filter("MP3 Files", &["mp3"]).pick_file(
        move |file_path| match file_path {
            Some(ref path) => {
                let path = Path::from(file_path.expect("filepath").to_string());
                let tags = MP3Info::load(&path).unwrap();
                app.emit("file-selected", &tags).unwrap();
                println!("{path}");
                println!("{tags:#?}");
            }
            None => {
                eprintln!("no path");
            }
        },
    );
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            window.open_devtools();
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
