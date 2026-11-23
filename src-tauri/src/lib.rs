#![allow(unused)]
#[doc(hidden)]
pub mod errors;
#[doc(inline)]
pub use errors::{Error, Result};
use serde::{Deserialize, Serialize};
use tauri::{ipc::Channel, tray::TrayIconBuilder, AppHandle, Emitter, EventTarget};
use tauri_plugin_dialog::DialogExt;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MP3Info {
    pub path: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Info {
    pub name: String,
    pub age: i32,
}

#[tauri::command(rename_all = "snake_case")]
fn get_info(app: AppHandle) -> std::result::Result<Info, String> {
    let info = Info {
        name: format!("foobar"),
        age: 37,
    };
    app.emit("info-sent", &info).map_err(|e| e.to_string())?;
    Ok(info)
}

#[tauri::command(rename_all = "snake_case")]
fn open_file(app: AppHandle) -> Result<()> {
    app.dialog()
        .file()
        .add_filter("MP3 Files", &["mp3"])
        .pick_file(move |file_path| match file_path {
            Some(path) => {
                let info = MP3Info {
                    path: path.to_string(),
                };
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
            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .build(app)?;
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file, get_info])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
