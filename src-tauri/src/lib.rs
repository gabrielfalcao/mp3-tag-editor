#![allow(unused)]
#[doc(hidden)] pub mod errors;
#[doc(hidden)] pub mod logging;
#[doc(inline)]
pub use logging::{
    color_for_level,
    rgb_from_fern_color,
    setup_logger,
    style_from_fern_color,
    timestamp,
};
#[doc(hidden)] pub mod mp3_loader;
use std::sync::mpsc::channel;

use base64::prelude::*;
#[doc(inline)] pub use errors::{Error, Result};
use iocore::Path;
#[doc(inline)] pub use mp3_loader::{MP3Info, set_cover};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, EventTarget, Manager, ipc::Channel, tray::TrayIconBuilder};
use tauri_plugin_dialog::DialogExt;
#[tauri::command(rename_all = "snake_case")]
async fn open_file(app: AppHandle) -> Result<()> {
    app.dialog().file().add_filter("MP3 Files", &["mp3"]).pick_file(
        move |file_path| match file_path {
            Some(ref path) => {
                let path = Path::from(file_path.expect("filepath").to_string());
                let tags = MP3Info::load(&path).unwrap();
                app.emit("file-selected", &tags).unwrap();
                println!("opening file: {path}");
            }
            None => {
                eprintln!("no file loaded");
            }
        },
    );
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn open_cover_file(app: AppHandle, mut tags: MP3Info) -> Result<()> {
    let (sender, receiver) = channel();
    app.dialog()
        .file()
        .add_filter("Image Files", &["png", "jpg", "jpeg", "webp"])
        .pick_file(move |file_path| match file_path {
            Some(ref path) => {
                let path = Path::from(file_path.expect("filepath").to_string());
                let data = path.read_bytes().unwrap();
                let mime_type = if let Ok(guessed) = image::guess_format(&data) {
                    guessed.to_mime_type()
                } else {
                    log::error!("could not guess mime type of cover picture: {path}");
                    let mime_type_error =
                        format!("could not guess mime type of cover picture: {path}");
                    sender.send(Error::RuntimeError(mime_type_error.clone()));
                    "unknown"
                }
                .to_string();
                tags.set_cover(&path);
                app.emit("cover-selected", &tags).unwrap();
                println!("selected cover file: {path}");
            }
            None => {
                eprintln!("no cover file loaded");
            }
        });
    match receiver.recv() {
        Ok(error) => return Err(error),
        Err(e) => {
            log::error!("failed to receive channel data: {e}");
        }
    }
    Ok(())
}

#[tauri::command(rename_all = "snake_case")]
async fn save_file(app: AppHandle, mut info: MP3Info) -> Result<()> {
    dbg!(&info.title);
    dbg!(&info.artist);
    dbg!(&info.album);
    dbg!(&info.cover);
    dbg!(&info.cover_base64);
    dbg!(&info.path);
    // let cover_base64_parts = if let Some(cover_base64) = &info.cover_base64 {
    //     cover_base64.split(",").map(|s| s.to_string()).collect::<Vec<String>>()
    // } else {
    //     Vec::<String>::new()
    // };
    //     let cover_base64 = cover_base64_parts[1].to_string();
    //     let color_bytes = BASE64_STANDARD
    //         .decode(cover_base64.as_bytes())
    //         .map_err(|e| Error::Base64Error(e.to_string()))?;
    // info.cover = color_bytes.to_vec();
    let path = Path::from(&info.path);
    info.save()?;
    println!("file saved in {path:#?}", path = path.to_string());
    app.emit("file-saved", &info).unwrap();
    Ok(())
}
// fn open_devtools(app: &mut tauri::App) -> Result<()> {
//     if cfg!(dev) {
//         let window = app.get_webview_window("main").unwrap();
//         window.open_devtools();
//     }
//     Ok(())
// }

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logger(log::LevelFilter::Debug, None);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // open_devtools(app)?;
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file, save_file, open_cover_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
