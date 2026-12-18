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
use tokio::sync::oneshot;

pub enum ChannelPayload {
    MP3Info(MP3Info),
    Cover { mime_type: String, bytes: Vec<u8> },
    Path(iocore::Path),
    File { path: Path, bytes: Vec<u8> },
    Error(String),
}
#[tauri::command]
async fn open_file(app: AppHandle) -> std::result::Result<Option<MP3Info>, String> {
    let (tx, rx) = oneshot::channel::<ChannelPayload>();

    // Non-blocking dialog: invokes the callback when the user picks or cancels
    app.dialog().file().add_filter("MP3 Files", &["mp3"]).pick_file(
        move |file_path| match file_path {
            Some(file_path) => match file_path.clone().into_path().map_err(|e| e.to_string()) {
                Ok(file_path) => {
                    let path = Path::from(file_path);
                    tx.send(ChannelPayload::Path(path));
                }
                Err(error) => {
                    let _ = tx.send(ChannelPayload::Error(format!(
                        "failed to read mp3 file {file_path:#?}: {error}"
                    )));

                    return;
                }
            },
            None => {
                let _ = tx
                    .send(ChannelPayload::Error(format!("failed to read mp3 file {file_path:#?}")));
                return;
            }
        },
    );

    let payload = rx.await.map_err(|_| "Dialog channel closed before selection".to_string())?;

    let tags = match payload {
        ChannelPayload::Error(error) => return Err(error),
        ChannelPayload::Path(path) => {
            let tags = MP3Info::load(&path).unwrap();
            tags
        }
        ChannelPayload::File { path, .. } => {
            let tags = MP3Info::load(&path).unwrap();
            tags
        }
        ChannelPayload::MP3Info(tags) => tags,
        _ => {
            unreachable!()
        }
    };
    Ok(Some(tags))
}

#[tauri::command(rename_all = "snake_case")]
async fn open_cover_file(
    app: AppHandle,
    mut tags: MP3Info,
) -> std::result::Result<Option<MP3Info>, String> {
    let (tx, rx) = oneshot::channel::<ChannelPayload>();
    app.dialog()
        .file()
        .add_filter("Image Files", &["png", "jpg", "jpeg", "webp"])
        .pick_file(move |file_path| match file_path {
            Some(file_path) => {
                let path = match file_path.clone().into_path().map_err(|e| e.to_string()) {
                    Ok(path) => Path::from(path),
                    Err(error) => {
                        let _ = tx.send(ChannelPayload::Error(format!(
                            "failed to read file path {file_path:#?}: {error}"
                        )));
                        return;
                    }
                };
                let bytes = match path.read_bytes() {
                    Ok(bytes) => bytes.to_vec(),
                    Err(error) => {
                        let _ = tx.send(ChannelPayload::Error(format!(
                            "failed to read path {path}: {error}"
                        )));
                        return;
                    }
                };
                let mime_type = if let Ok(guessed) = image::guess_format(&bytes) {
                    guessed.to_mime_type().to_string()
                } else {
                    let mime_type_error =
                        format!("could not guess mime type of cover picture: {path}");
                    tx.send(ChannelPayload::Error(mime_type_error));
                    return;
                };
                tx.send(ChannelPayload::Cover { mime_type, bytes });
                return;
            }
            None => {
                let _ = tx.send(ChannelPayload::Error(format!(
                    "failed to read cover file, dialog cancelled"
                )));
                return;
            }
        });

    match rx.await.map_err(|e| e.to_string())? {
        ChannelPayload::Error(error) => return Err(error),
        ChannelPayload::Cover { mime_type, bytes } => {
            tags.cover = bytes;
            tags.cover_mime_type = Some(mime_type);
            // tags.save().map_err(|e| e.to_string())?;
        }
        _ => {
            unreachable!()
        }
    }
    Ok(Some(tags))
}

#[tauri::command(rename_all = "snake_case")]
async fn save_file(app: AppHandle, mut info: MP3Info) -> Result<MP3Info> {
    info.save()?;
    println!("file saved in {path:#?}, reloading MP3Info", path = info.path.to_string());
    // let tags = MP3Info::load(&Path::from(&info.path))?;
    println!(
        "file saved in {path:#?}, returning same MP3Info, has cover: {has_cover}",
        path = info.path.to_string(),
        has_cover = info.cover.len() > 0,
    );
    Ok(info)
}
#[cfg(debug_assertions)]
fn open_devtools(app: &mut tauri::App) -> Result<()> {
    if cfg!(dev) {
        let window = app.get_webview_window("main").unwrap();
        window.open_devtools();
    }
    Ok(())
}

#[cfg(debug_assertions)]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logger(log::LevelFilter::Debug, None);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            //open_devtools(app)?;
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file, save_file, open_cover_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(not(debug_assertions))]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    setup_logger(log::LevelFilter::Debug, None);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![open_file, save_file, open_cover_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
