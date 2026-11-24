#![allow(unused)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release
#![expect(rustdoc::missing_crate_level_docs)] // it's an example
use base64::{engine::general_purpose::STANDARD, Engine as _};
use icns::{IconFamily, Image};
use std::fs::File;
use std::{fs, io::Cursor};

use std::io::{BufReader, BufWriter};

use image::imageops::FilterType;
use image::{DynamicImage, GenericImageView, ImageFormat, ImageReader};
use iocore::Path;

use crate::{set_cover, Error, Result};
use id3::{
    frame::{Content, Picture, PictureType},
    Frame, Tag, TagLike, Version,
};
use image::ImageFormat;
use image::{imageops::FilterType, DynamicImage, GenericImageView, ImageFormat, ImageReader};
use iocore::Path;
use iocore::Path;
use sha3::{Digest, Sha3_256};

use crate::{Error, Result};

use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct BasicTags {
    pub artist: String,
    pub album: String,
    pub album_artist: Option<String>,
    pub title: String,
    pub cover: Option<String>,
    pub cover_description: Option<String>,
}
impl BasicTags {
    pub fn load(path: Path) -> Result<BasicTags> {
        let mut tag = Tag::read_from_path(&path).unwrap_or_else(|e| Tag::new());
        let artist = tag.artist().map(|s| s.to_string()).unwrap_or_default();
        let album = tag.album().map(|s| s.to_string()).unwrap_or_default();
        let album_artist = tag.album_artist().map(|s| s.to_string());
        let title = tag.title().map(|s| s.to_string()).unwrap_or_default();
        // Prefer the front cover, or fall back to the first embedded picture
        let picture = tag
            .pictures()
            .find(|pic| pic.picture_type == PictureType::CoverFront)
            .or_else(|| tag.pictures().next());

        let cover_bytes = if let Some(pic) = picture {
            pic.data.to_vec()
        } else {
            Vec::new()
        };

        let cover_path = if cover_bytes.len() > 0 {
            let mut hasher = Sha3_256::new();
            hasher.update(cover_bytes);
            let hash = hasher.finalize();
            let cover_path = Path::tmp().join(&hash);
            cover_path.write(&cover_bytes)?;
            Some(cover_path)
        } else {
            None
        };
        let cover = if let Some(cover_path) = cover_path.clone() {
            let reader = ImageReader::open(&cover_pth.to_path_buf())?.with_guessed_format()?;
            let mime_type = match reader.format() {
                Some(mime) => mime.to_mime_type(),
                None => {
                    return Err(Error::RuntimeError(format!(
                        "cannot detect image format of image at {path}",
                    )));
                }
            };
            let b64 = STANDARD.encode(&cover_bytes);
            Some(format!("data:{mime_type};base64,{}", b64))
        } else {
            None
        };
        Ok(BasicTags {
            artist,
            album,
            album_artist,
            title,
            cover,
            cover_description: None,
        })
    }
    pub fn set_tags(&self, path: Path) -> Result<Path> {
        let mut tag = Tag::read_from_path(&path).unwrap_or_else(|e| Tag::new());
        tag.set_album(&self.album);
        tag.set_title(&self.title);
        tag.set_artist(&self.artist);
        if let Some(album_artist) = self.album_artist.clone() {
            tag.set_album_artist(&album_artist);
        }
        tag.write_to_path(&path, Version::Id3v24)?;
        let data = self.cover.to_vec();
        if data.len() > 0 {
            let description = self
                .cover_description
                .clone()
                .unwrap_or_else(|| format!("Front Cover"));
            let mime_type = if let Ok(guessed) = image::guess_format(&data) {
                guessed.to_mime_type()
            } else {
                return Err(Error::RuntimeError(
                    "could not guess mime type of cover picture",
                ));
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
        }
        // Save the changes back to the MP3 file
        tag.write_to_path(&path, id3::Version::Id3v24)?;
        Ok(path)
    }
}
pub fn transform_image_to_base64_blob(path: &Path) -> Result<String> {
    let reader = ImageReader::open(&path.to_path_buf())?.with_guessed_format()?;
    let mime_type = match reader.format() {
        Some(mime) => mime.to_mime_type(),
        None => {
            return Err(Error::RuntimeError(format!(
                "cannot detect image format of {path}",
            )));
        }
    };
    let bytes = self.path.read_bytes()?;
    let b64 = STANDARD.encode(&bytes);
    Ok(format!("data:{mime_type};base64,{}", b64))
}

pub fn set_cover(mp3_path: Path, cover_path: Path, description: Option<String>) -> Result<()> {
    // Read an existing tag or create a new one
    let mut tag = Tag::read_from_path(&mp3_path).unwrap_or_else(|_| Tag::new());

    let data = cover_path.read_bytes()?;
    let description = description.unwrap_or_else(|| "Cover".to_string());
    let mime_type = if let Ok(guessed) = image::guess_format(&data) {
        guessed.to_mime_type()
    } else {
        log::warn!("could not guess mime type, falling back to image/jpeg");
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
    tag.write_to_path(&mp3_path, id3::Version::Id3v24)?;

    Ok(())
}
