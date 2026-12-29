#![allow(unused)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example
use std::{
    fs,
    fs::File,
    io::{BufReader, BufWriter, Cursor},
    path::{Path, PathBuf},
};

use icns::{IconFamily, Image};
use id3::{
    Frame,
    Tag,
    TagLike,
    Version,
    frame::{Content, Picture, PictureType},
};
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader, imageops::FilterType};
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};

use crate::{Error, Result};
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct MP3Info {
    pub title: String,
    pub album: String,
    pub album_artist: Option<String>,
    pub artist: String,

    pub cover: Vec<u8>,
    pub cover_description: Option<String>,
    pub cover_mime_type: Option<String>,

    pub filename: String,
    pub location: String,
    pub path: String,
}

impl MP3Info {
    pub fn set_cover(&mut self, cover_path: &Path) -> Result<()> {
        let cover_bytes = fs::read(&cover_path).map_err(|e| Error::RuntimeError(e.to_string()))?;
        let reader = ImageReader::open(&cover_path.to_path_buf())
            .unwrap()
            .with_guessed_format()
            .map_err(|e| Error::RuntimeError(e.to_string()))?;
        let mime_type = match reader.format() {
            Some(mime) => mime.to_mime_type(),
            None => {
                return Err(Error::RuntimeError(format!(
                    "cannot detect image format of image at {path}",
                    path = cover_path.display(),
                )));
            }
        };
        self.cover = cover_bytes.clone();
        self.cover_mime_type = Some(mime_type.to_string());
        self.save().map_err(|e| Error::RuntimeError(e.to_string()))?;
        Ok(())
    }
    pub fn save(&self) -> Result<()> {
        let path = PathBuf::from(&self.path);
        let mut tag = Tag::read_from_path(&path).unwrap_or_else(|e| Tag::new());
        let cover_bytes = if self.cover.is_empty() {
            let picture = tag
                .pictures()
                .find(|pic| pic.picture_type == PictureType::CoverFront)
                .or_else(|| tag.pictures().next());
            let cover_bytes =
                if let Some(pic) = picture { pic.data.to_vec() } else { self.cover.to_vec() };
            cover_bytes
        } else {
            self.cover.to_vec()
        };
        let cover_path = if cover_bytes.len() > 0 {
            let mut hasher = Sha3_256::new();
            hasher.update(&cover_bytes);
            let hash = hasher.finalize();
            let mut cover_path = std::env::temp_dir();
            cover_path.push("cover");
            fs::write(&cover_path, &cover_bytes).map_err(|e| {
                Error::RuntimeError(format!(
                    "failed to write cover data to {cover_path}",
                    cover_path = cover_path.display()
                ))
            })?;
        };
        tag.set_album(&self.album);
        tag.set_artist(&self.artist);
        if let Some(album_artist) = &self.album_artist {
            tag.set_album_artist(album_artist);
        }
        tag.set_title(&self.title);
        let description = format!("Front Cover");
        let mime_type = if let Ok(guessed) = image::guess_format(&cover_bytes) {
            guessed.to_mime_type()
        } else {
            eprintln!("could not guess mime type, falling back to image/jpeg");
            "image/jpeg"
        }
        .to_string();
        let picture = Picture {
            mime_type,
            picture_type: PictureType::CoverFront, // Front cover type
            description,
            data: cover_bytes.clone(),
        };

        // Add the picture frame to the tag
        tag.add_frame(Frame::with_content("APIC", Content::Picture(picture)));
        eprintln!("cover has {length} bytes", length = cover_bytes.len());
        tag.write_to_path(&path, id3::Version::Id3v24)
            .map_err(|e| Error::Id3Error(e.to_string()))?;
        Ok(())
    }
    pub fn load(path: &Path) -> Result<MP3Info> {
        let mut tag = Tag::read_from_path(&path).unwrap_or_else(|e| Tag::new());
        let artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
        let location = path.parent().map(|s|s.to_str().unwrap().to_string()).unwrap();
        let filename = path.file_name().map(|s| s.to_str().unwrap().to_string()).unwrap();
        let album = tag.album().map(|s| s.to_string()).unwrap_or_default();
        let album_artist = tag.album_artist().map(|s| s.to_string());
        let title = tag.title().map(|s| s.to_string()).unwrap_or_default();
        // Prefer the front cover, or fall back to the first embedded picture
        let picture = tag
            .pictures()
            .find(|pic| pic.picture_type == PictureType::CoverFront)
            .or_else(|| tag.pictures().next());
        let cover_bytes = if let Some(pic) = picture { pic.data.to_vec() } else { Vec::new() };
        let cover_path = if cover_bytes.len() > 0 {
            let mut hasher = Sha3_256::new();
            hasher.update(&cover_bytes);
            let hash = hasher.finalize();
            let mut cover_path = std::env::temp_dir();
            cover_path.push("cover");
            fs::write(&cover_path, &cover_bytes).map_err(|e| {
                Error::RuntimeError(format!(
                    "failed to write cover data to {cover_path}",
                    cover_path = cover_path.display()
                ))
            })?;
            Some(cover_path)
        } else {
            None
        };
        let cover_mime_type = if let Some(cover_path) = cover_path.clone() {
            let mime_type = image::guess_format(&cover_bytes)?;
            Some(mime_type.to_mime_type().to_string())
        } else {
            None
        };
        Ok(MP3Info {
            path: path.display().to_string(),
            location,
            filename,
            artist,
            album,
            album_artist,
            title,
            cover: cover_bytes,
            cover_mime_type,
            cover_description: None,
        })
    }
    pub fn set_tags(&self, path: &Path) -> Result<PathBuf> {
        let mut tag = Tag::read_from_path(&path).unwrap_or_else(|e| Tag::new());
        tag.set_album(&self.album);
        tag.set_title(&self.title);
        tag.set_artist(&self.artist);
        if let Some(album_artist) = self.album_artist.clone() {
            tag.set_album_artist(&album_artist);
        }
        tag.write_to_path(&path, Version::Id3v24).map_err(|e| Error::Id3Error(e.to_string()))?;
        if self.cover.len() > 0 {
            let description =
                self.cover_description.clone().unwrap_or_else(|| format!("Front Cover"));
            let mime_type = if let Ok(guessed) = image::guess_format(&self.cover) {
                guessed.to_mime_type()
            } else {
                return Err(Error::RuntimeError(
                    "could not guess mime type of cover picture".to_string(),
                ));
            }
            .to_string();
            let picture = Picture {
                mime_type,
                picture_type: PictureType::CoverFront, // Front cover type
                description,
                data: self.cover.to_vec(),
            };
            // Add the picture frame to the tag
            tag.add_frame(Frame::with_content("APIC", Content::Picture(picture)));
            eprintln!("added cover to {path}", path = path.display());
        }
        // Save the changes back to the MP3 file
        tag.write_to_path(&path, id3::Version::Id3v24)
            .map_err(|e| Error::Id3Error(e.to_string()))?;
        Ok(path.to_path_buf())
    }
}

pub fn set_cover(mp3_path: &Path, cover_path: &Path, description: Option<String>) -> Result<()> {
    // Read an existing tag or create a new one
    let mut tag = Tag::read_from_path(&mp3_path).unwrap_or_else(|_| Tag::new());
    let data = fs::read(cover_path).map_err(|e|Error::IOError(e.to_string()))?;
    let description = description.unwrap_or_else(|| "Cover".to_string());
    let mime_type = if let Ok(guessed) = image::guess_format(&data) {
        guessed.to_mime_type()
    } else {
        eprintln!("could not guess mime type, falling back to image/jpeg");
        "image/jpeg"
    }
    .to_string();
    let picture = Picture {
        mime_type,
        picture_type: PictureType::CoverFront, // Front cover type
        description,
        data,
    };
    // Add the picture frame to the tag
    tag.add_frame(Frame::with_content("APIC", Content::Picture(picture)));
    // Save the changes back to the MP3 file
    tag.write_to_path(&mp3_path, id3::Version::Id3v24)
        .map_err(|e| Error::Id3Error(e.to_string()))?;
    Ok(())
}
