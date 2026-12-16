use std::{fmt::Display, net::AddrParseError};

use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;
#[derive(Debug, Clone, ThisError, Serialize, Deserialize)]
pub enum Error {
    #[error("I/O Error {0}")]
    IOError(String),
    #[error("I/O Error {0}")]
    IOCoreError(String),
    #[error("Runtime Error {0}")]
    RuntimeError(String),
    #[error("Tauri Error {0}")]
    TauriError(String),
    #[error("Id3 Error {0}")]
    Id3Error(String),
    #[error("Parse Error {0}")]
    ParseError(String),
    #[error("Base64 Error {0}")]
    Base64Error(String),
    #[error("Image Error {0}")]
    ImageError(String),
}

pub type Result<T> = std::result::Result<T, Error>;
impl From<image::ImageError> for Error {
    fn from(e: image::ImageError) -> Error {
        Error::ImageError(e.to_string())
    }
}
